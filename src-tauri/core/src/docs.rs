//! My Documents. Everpane keeps its own copy of every added file in
//! `documents/<id>/<name>` inside its data folder. The original is only read.

use crate::{api::{guarded, App, OpenAs}, clip, dates, db::{file_hash, new_id, now_ms, unique_path}, entity::{self, rows}, pages, perf, Error, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// What the interface may change itself. The place of a file is not among it.
pub const OPEN_FIELDS: &[&str] = &["folder_id", "starred_at", "notes_md"];
pub const DIR: &str = "documents";
const THUMBS: &str = "thumbs";
/// My Documents is for chosen papers, not for a whole drive.
const MOST_FILES: usize = 5_000;
const DEEPEST: usize = 12;
/// Files that Windows would run. Everpane keeps them, but never starts them.
const PROGRAMS: &[&str] = &["exe", "msi", "msix", "appx", "bat", "cmd", "com", "scr", "pif", "cpl", "msc", "dll", "ps1", "psm1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "hta", "jar", "py", "pyw",
    "lnk", "url", "reg", "inf", "scf", "chm", "hlp", "gadget", "application", "appref-ms", "settingcontent-ms", "library-ms", "search-ms", "iso", "img", "vhd", "vhdx", "xll", "ws", "sct", "diagcab"];
const LEFT_OUT: &[&str] = &["desktop.ini", "thumbs.db", ".ds_store"];

// ---- names and places ------------------------------------------------------

/// A file name Windows accepts, made from what the user calls the document.
pub fn clean_name(title: &str, ext: &str) -> String {
    let s: String = title.chars().filter(|c| !turns_text(*c)).map(|c| if r#"\/:*?"<>|"#.contains(c) || c.is_control() { '-' } else { c }).take(110).collect();
    let s = s.trim().trim_end_matches(['.', ' ']);
    let first = s.split('.').next().unwrap_or_default().trim().to_lowercase();
    let device = ["con", "prn", "aux", "nul"].contains(&first.as_str()) || (first.len() == 4 && (first.starts_with("com") || first.starts_with("lpt")));
    let s = if s.is_empty() { "Document".to_string() } else if device { format!("_{s}") } else { s.to_string() };
    if ext.is_empty() { s } else { format!("{s}.{ext}") }
}
/// Signs that reverse the reading direction can make "fdp.exe" look like "exe.pdf".
fn turns_text(c: char) -> bool { matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') }

/// "Marksheet.v2.PDF" becomes the title "Marksheet.v2" and the type "pdf".
fn split_name(p: &Path) -> (String, String) {
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).filter(|e| e.len() <= 20 && e.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_'));
    let title = if ext.is_some() { p.file_stem() } else { p.file_name() }.unwrap_or_default().to_string_lossy();
    let title: String = title.chars().filter(|c| !turns_text(*c)).collect();
    (if title.trim().is_empty() { "Document".into() } else { title.trim().to_string() }, ext.unwrap_or_default())
}

/// Where a stored copy lies. Never a place outside its own folder.
fn place(dir: &Path, id: &str, name: &str) -> Result<PathBuf> { inside(&dir.join(DIR), id, name) }
pub fn inside(all: &Path, id: &str, name: &str) -> Result<PathBuf> {
    let one = |s: &str| !s.is_empty() && !s.contains(['/', '\\', ':']) && s != "." && s != "..";
    if !one(id) || !one(name) { return Err(Error::new("unsafe", "This document has a name Everpane cannot use.")); }
    Ok(all.join(id).join(name))
}

pub struct Doc { pub id: String, pub title: String, pub ext: String, pub path: PathBuf, pub managed: bool }

pub fn find(conn: &Connection, dir: &Path, id: &str) -> Result<Doc> {
    let (title, ext, path, mode): (String, Option<String>, String, String) = conn.query_row("SELECT r.title, f.extension, f.path, f.storage_mode FROM file f JOIN record r ON r.id=f.id WHERE f.id=?", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .optional()?.ok_or_else(|| Error::new("not_found", "This document no longer exists."))?;
    let managed = mode == "managed";
    Ok(Doc { id: id.into(), title, ext: ext.unwrap_or_default(), path: if managed { place(dir, id, &path)? } else { path.into() }, managed })
}
pub fn folder_of(conn: &Connection, id: &str) -> Result<Option<String>> { Ok(conn.query_row("SELECT folder_id FROM file WHERE id=?", [id], |r| r.get(0)).optional()?.flatten()) }
fn present(d: Doc) -> Result<Doc> {
    if d.path.is_file() { Ok(d) } else { Err(Error::new("missing", format!("The stored file of \"{}\" is no longer there. A backup may still have it.", d.title))) }
}
pub fn modified(m: &std::fs::Metadata) -> i64 { m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as i64) }

// ---- folders ---------------------------------------------------------------

/// The names from the top down to this folder.
pub fn folder_names(conn: &Connection, id: &str) -> Result<Vec<String>> {
    Ok(rows(conn, "WITH RECURSIVE up(id,parent_id,name,n) AS (SELECT id,parent_id,name,0 FROM file_folder WHERE id=?1 UNION ALL SELECT f.id,f.parent_id,f.name,n+1 FROM file_folder f JOIN up ON f.id=up.parent_id WHERE n<50) SELECT name FROM up ORDER BY n DESC", [id])?
        .iter().filter_map(|r| r["name"].as_str().map(String::from)).collect())
}
/// This folder and every folder below it.
fn below(conn: &Connection, id: &str) -> Result<Vec<String>> {
    Ok(rows(conn, "WITH RECURSIVE down(id,n) AS (SELECT id,0 FROM file_folder WHERE id=?1 UNION ALL SELECT f.id,n+1 FROM file_folder f JOIN down ON f.parent_id=down.id WHERE n<50) SELECT id FROM down", [id])?
        .iter().filter_map(|r| r["id"].as_str().map(String::from)).collect())
}
fn folder_name(s: &str) -> Result<String> {
    let s: String = s.trim().chars().filter(|c| !turns_text(*c) && !c.is_control()).take(80).collect();
    if s.is_empty() { return Err(Error::invalid("Give the folder a name.")); }
    Ok(s)
}
fn taken(e: rusqlite::Error, name: &str) -> Error {
    if e.to_string().contains("UNIQUE") { Error::new("duplicate", format!("There is already a folder \"{name}\" here.")) } else { e.into() }
}
fn new_folder(conn: &Connection, parent: Option<&str>, name: &str) -> Result<String> {
    let name = folder_name(name)?;
    if let Some(p) = parent { if folder_names(conn, p)?.len() >= DEEPEST { return Err(Error::invalid(format!("Folders can be {DEEPEST} levels deep at most."))); } }
    let id = new_id();
    conn.execute("INSERT INTO file_folder(id,parent_id,name,created_at) VALUES(?,?,?,?)", params![id, parent, name, now_ms()]).map_err(|e| taken(e, &name))?;
    Ok(id)
}
fn free_name(conn: &Connection, parent: Option<&str>, name: &str, not: &str) -> Result<String> {
    for n in 1.. {
        let one = if n == 1 { name.to_string() } else { format!("{name} ({n})") };
        if !conn.query_row("SELECT EXISTS(SELECT 1 FROM file_folder WHERE parent_id IS ? AND name=? AND id<>?)", params![parent, one, not], |r| r.get::<_, bool>(0))? { return Ok(one); }
    }
    unreachable!()
}
/// The names of the folders above are part of what search finds.
fn reindex(conn: &Connection, folder: &str) -> Result<()> {
    for f in below(conn, folder)? { for r in rows(conn, "SELECT id FROM file WHERE folder_id=?", [&f])? { entity::index(conn, r["id"].as_str().unwrap_or_default())?; } }
    Ok(())
}

pub fn folder(conn: &Connection, a: &Value) -> Result<Value> {
    let s = |k: &str| a[k].as_str().filter(|s| !s.is_empty());
    let id = || s("id").ok_or_else(|| Error::invalid("Choose a folder first."));
    match a["action"].as_str().unwrap_or_default() {
        "create" => {
            let name = s("name").unwrap_or_default();
            let new = new_folder(conn, s("parent_id"), name)?;
            entity::log(conn, None, "created", &format!("Added the folder \"{}\"", name.trim()))?;
            return Ok(json!({"id": new}));
        }
        "rename" => {
            let name = folder_name(s("name").unwrap_or_default())?;
            if conn.execute("UPDATE file_folder SET name=? WHERE id=?", params![name, id()?]).map_err(|e| taken(e, &name))? == 0 { return Err(Error::new("not_found", "This folder no longer exists.")); }
            reindex(conn, id()?)?;
        }
        "move" => {
            let (id, to) = (id()?, s("parent_id"));
            let own = below(conn, id)?;
            if to.is_some_and(|t| own.iter().any(|o| o == t)) { return Err(Error::invalid("A folder cannot be moved into itself.")); }
            if let Some(t) = to { if folder_names(conn, t)?.len() + own.len().min(DEEPEST) > DEEPEST && own.len() > 1 || folder_names(conn, t)?.len() >= DEEPEST { return Err(Error::invalid(format!("Folders can be {DEEPEST} levels deep at most."))); } }
            let name: String = conn.query_row("SELECT name FROM file_folder WHERE id=?", [id], |r| r.get(0))?;
            conn.execute("UPDATE file_folder SET parent_id=? WHERE id=?", params![to, id]).map_err(|e| taken(e, &name))?;
            reindex(conn, id)?;
        }
        // Nothing is deleted: what was inside moves one level up.
        "remove" => {
            let id = id()?;
            let (name, parent): (String, Option<String>) = conn.query_row("SELECT name, parent_id FROM file_folder WHERE id=?", [id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            let inside = rows(conn, "SELECT id FROM file WHERE folder_id=?", [id])?;
            conn.execute("UPDATE file SET folder_id=? WHERE folder_id=?", params![parent, id])?;
            for f in rows(conn, "SELECT id, name FROM file_folder WHERE parent_id=?", [id])? {
                let (fid, fname) = (f["id"].as_str().unwrap_or_default(), f["name"].as_str().unwrap_or_default());
                conn.execute("UPDATE file_folder SET parent_id=?, name=? WHERE id=?", params![parent, free_name(conn, parent.as_deref(), fname, id)?, fid])?;
                reindex(conn, fid)?;
            }
            conn.execute("DELETE FROM file_folder WHERE id=?", [id])?;
            for r in &inside { entity::index(conn, r["id"].as_str().unwrap_or_default())?; }
            entity::log(conn, None, "changed", &format!("Removed the folder \"{name}\". Its contents moved up."))?;
        }
        _ => return Err(Error::invalid("Unknown action.")),
    }
    Ok(Value::Null)
}

pub fn overview(conn: &Connection) -> Result<Value> {
    let live = "FROM file f JOIN record r ON r.id=f.id WHERE f.storage_mode='managed' AND r.deleted_at IS NULL AND r.archived_at IS NULL";
    let mut o = rows(conn, &format!("SELECT count(*) AS total, coalesce(sum(f.size_bytes),0) AS size, count(f.starred_at) AS starred, count(*) FILTER (WHERE f.folder_id IS NULL) AS loose, count(*) FILTER (WHERE f.content_text IS NULL) AS unread {live}"), [])?.remove(0);
    o["folders"] = json!(rows(conn, &format!("SELECT d.id, d.parent_id, d.name, (SELECT count(*) {live} AND f.folder_id=d.id) AS count FROM file_folder d ORDER BY d.name COLLATE NOCASE"), [])?);
    Ok(o)
}
pub fn starred(conn: &Connection) -> Result<Vec<Value>> {
    rows(conn, "SELECT r.id, r.title, f.extension FROM file f JOIN record r ON r.id=f.id WHERE f.starred_at IS NOT NULL AND r.deleted_at IS NULL AND r.archived_at IS NULL ORDER BY r.title COLLATE NOCASE LIMIT 8", [])
}

// ---- changes that touch the stored copy ------------------------------------

/// Gives the stored file its new name first. Returns the way back.
pub fn rename(conn: &Connection, dir: &Path, id: &str, title: &str, fields: &mut Map<String, Value>) -> Result<Option<(PathBuf, PathBuf)>> {
    let d = find(conn, dir, id)?;
    if !d.managed || title.trim().is_empty() || title.trim() == d.title { return Ok(None); }
    let name = clean_name(title, &d.ext);
    let to = place(dir, id, &name)?;
    fields.insert("path".into(), json!(name));
    fields.insert("path_key".into(), json!(format!("{id}/{}", name.to_lowercase())));
    if to == d.path || !d.path.exists() { return Ok(None); }
    std::fs::rename(&d.path, &to)?;
    Ok(Some((to, d.path)))
}

/// Removes documents for good inside the caller's transaction. Their stored copies
/// go to the Recycle Bin of Windows. If that fails, nothing is removed.
pub fn purge(conn: &Connection, dir: &Path, ids: &[String]) -> Result<()> {
    let mut stored = vec![];
    for id in ids { if let Ok(d) = find(conn, dir, id) { if d.managed { stored.push(d); } } }
    for id in ids { entity::purge(conn, id)?; }
    let there: Vec<String> = stored.iter().filter(|d| d.path.exists()).map(|d| d.path.to_string_lossy().into()).collect();
    if !there.is_empty() { crate::files::recycle(&there)?; }
    for d in &stored {
        let _ = std::fs::remove_file(thumb_path(dir, &d.id));
        // Only empty folders go, so anything unexpected inside stays.
        if let Some(own) = d.path.parent() { let _ = std::fs::remove_dir(own); }
    }
    Ok(())
}

fn thumb_path(dir: &Path, id: &str) -> PathBuf { dir.join(THUMBS).join(format!("{id}.img")) }
pub fn forget_thumbs(dir: &Path) { let _ = std::fs::remove_dir_all(dir.join(THUMBS)); }

struct Item { file: PathBuf, size: u64, folders: Vec<String> }
enum Outcome { New(String, String), Known(Value) }

/// Looks at what was chosen or dropped. Folders keep their structure.
fn gather(p: &Path, folders: &[String], out: &mut Vec<Item>, failed: &mut Vec<Value>, cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Relaxed) { return Ok(()); }
    let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
    let mut fail = |m: &str| failed.push(json!({"name": if name.is_empty() { p.to_string_lossy().to_string() } else { name.clone() }, "message": m}));
    let m = match std::fs::symlink_metadata(p) { Ok(m) => m, Err(e) => { fail(&Error::from(e).message); return Ok(()); } };
    // Links are not followed: they can lead anywhere, or in circles.
    if m.file_type().is_symlink() { fail("This is a link. Add the file or folder it leads to."); return Ok(()); }
    if m.is_dir() {
        if name.is_empty() { fail("A whole drive cannot be added. Choose a folder."); return Ok(()); }
        if folders.len() + 1 >= DEEPEST { fail("This folder lies too deep."); return Ok(()); }
        let below: Vec<String> = folders.iter().cloned().chain([name.clone()]).collect();
        let entries = match std::fs::read_dir(p) { Ok(e) => e, Err(e) => { fail(&Error::from(e).message); return Ok(()); } };
        for e in entries.flatten() { gather(&e.path(), &below, out, failed, cancel)?; }
        return Ok(());
    }
    let low = name.to_lowercase();
    if LEFT_OUT.contains(&low.as_str()) || low.starts_with("~$") { return Ok(()); }
    if low.ends_with(".lnk") { fail("This is only a shortcut. Add the file it leads to."); return Ok(()); }
    if out.len() >= MOST_FILES { return Err(Error::invalid(format!("These are more than {MOST_FILES} files. Add a smaller folder."))); }
    out.push(Item { file: p.into(), size: m.len(), folders: folders.to_vec() });
    Ok(())
}

/// The same contents, already stored and not in the trash.
fn known(conn: &Connection, dir: &Path, hash: &str) -> Result<Option<Value>> {
    for r in rows(conn, "SELECT f.id, r.title, f.folder_id FROM file f JOIN record r ON r.id=f.id WHERE f.hash_blake3=? AND f.storage_mode='managed' AND r.deleted_at IS NULL", [hash])? {
        if find(conn, dir, r["id"].as_str().unwrap_or_default())?.path.is_file() {
            let folder = match r["folder_id"].as_str() { Some(f) => folder_names(conn, f)?.join(" / "), None => String::new() };
            return Ok(Some(json!({"id": r["id"], "title": r["title"], "folder": folder})));
        }
    }
    Ok(None)
}

impl App {
    fn check_folder(&self, id: Option<&str>) -> Result<()> {
        if let Some(f) = id { if folder_names(&self.conn(), f)?.is_empty() { return Err(Error::new("not_found", "This folder no longer exists.")); } }
        Ok(())
    }

    /// Copies files into Everpane. Copies are compared with their originals before
    /// anything is recorded, and contents that are already stored are not stored twice.
    pub(crate) fn docs_add(self: &Arc<Self>, paths: &[String], folder: Option<&str>) -> Result<Value> {
        let (cancel, guard) = self.start_job("docs")?;
        self.check_folder(folder)?;
        let (mut items, mut failed, mut added, mut same) = (vec![], vec![], vec![], vec![]);
        for p in paths { gather(Path::new(p), &[], &mut items, &mut failed, &cancel)?; }
        let need: u64 = items.iter().map(|i| i.size).sum();
        std::fs::create_dir_all(self.dir.join(DIR))?;
        if perf::free_space(&self.dir).is_some_and(|f| f < need + (300 << 20)) { return Err(Error::new("full", "There is not enough free space on the drive of Everpane for these files.")); }
        let (total, mut told) = (items.len(), std::time::Instant::now());
        for (n, i) in items.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) { break; }
            let name = i.file.file_name().unwrap_or_default().to_string_lossy().to_string();
            if n == 0 || told.elapsed().as_millis() > 150 { told = std::time::Instant::now(); self.tell("docs", json!({"phase": "adding", "done": n, "total": total, "name": name})); }
            match guarded(|| self.store(i, folder)) {
                Ok(Outcome::New(id, title)) => added.push(json!({"id": id, "title": title})),
                Ok(Outcome::Known(k)) => same.push(json!({"name": name, "id": k["id"], "title": k["title"], "folder": k["folder"]})),
                Err(e) if e.code == "full" => return Err(e),
                Err(e) => failed.push(json!({"name": name, "message": e.message})),
            }
        }
        let cancelled = cancel.load(Ordering::Relaxed);
        drop(guard);
        self.tell("docs", json!({"phase": "added"}));
        self.read_documents();
        Ok(json!({"added": added, "known": same, "failed": failed, "cancelled": cancelled}))
    }

    fn store(&self, i: &Item, base: Option<&str>) -> Result<Outcome> {
        let hash = file_hash(&i.file)?;
        // Every empty file has the same contents, so that says nothing.
        if i.size > 0 { if let Some(k) = known(&self.conn(), &self.dir, &hash)? { return Ok(Outcome::Known(k)); } }
        let ((title, ext), id) = (split_name(&i.file), new_id());
        let name = clean_name(&title, &ext);
        let to = place(&self.dir, &id, &name)?;
        let own = to.parent().expect("a stored file lies in a folder").to_path_buf();
        std::fs::create_dir_all(&own)?;
        let run = || -> Result<Outcome> {
            // Windows also copies the mark "from the internet", so Office still protects.
            std::fs::copy(&i.file, &to)?;
            let mut rights = std::fs::metadata(&to)?.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            if rights.readonly() { rights.set_readonly(false); std::fs::set_permissions(&to, rights)?; }
            if file_hash(&to)? != hash { return Err(Error::new("changed", "The file changed while it was copied. Add it again.")); }
            let m = std::fs::metadata(&to)?;
            self.tx(|c| {
                let mut at = base.map(String::from);
                for f in &i.folders {
                    let f = folder_name(f)?;
                    let found: Option<String> = c.query_row("SELECT id FROM file_folder WHERE parent_id IS ? AND name=?", params![at, f], |r| r.get(0)).optional()?;
                    at = Some(match found { Some(id) => id, None => new_folder(c, at.as_deref(), &f)? });
                }
                let fields = json!({"storage_mode": "managed", "path": name, "path_key": format!("{id}/{}", name.to_lowercase()), "extension": ext, "size_bytes": m.len(), "hash_blake3": hash, "fs_modified_at": modified(&m), "origin": "picked", "folder_id": at});
                entity::create_as(c, &id, "file", &title, fields.as_object().cloned().unwrap_or_default())
            })?;
            Ok(Outcome::New(id.clone(), title.clone()))
        };
        let r = run();
        if r.is_err() { let _ = std::fs::remove_dir_all(&own); } // only the folder made above
        r
    }

    /// Looks for text in documents that were not read yet, one after the other and
    /// with low priority. Runs after adding or changing something, never on its own.
    pub(crate) fn read_documents(self: &Arc<Self>) {
        let app = self.clone();
        std::thread::spawn(move || {
            let next = || { let c = app.conn(); c.query_row("SELECT f.id FROM file f JOIN record r ON r.id=f.id WHERE f.content_text IS NULL AND f.storage_mode='managed' AND r.deleted_at IS NULL ORDER BY f.id LIMIT 1", [], |r| r.get::<_, String>(0)).optional().ok().flatten().and_then(|id| find(&c, &app.dir, &id).ok()) };
            perf::background_thread();
            let mut done = 0;
            // Asked again after the job has ended, so that nothing added meanwhile is left out.
            while next().is_some() {
                let Ok((cancel, _guard)) = app.start_job("reading") else { break };
                while let Some(d) = next() {
                    let text = guarded(|| pages::text_of(&d.path, &d.ext, &|| cancel.load(Ordering::Relaxed))).unwrap_or_default();
                    if cancel.load(Ordering::Relaxed) || app.tx(|c| { c.execute("UPDATE file SET content_text=? WHERE id=?", params![text, d.id])?; entity::index(c, &d.id) }).is_err() { return; }
                    done += 1;
                }
            }
            if done > 0 { app.tell("docs", json!({"phase": "read", "count": done})); }
        });
    }

    /// Notices documents that were edited in another program since the last look.
    fn refreshed(self: &Arc<Self>, all: &mut [Value]) -> Result<()> {
        let mut changed = false;
        for r in all.iter_mut() {
            let (id, name) = (r["id"].as_str().unwrap_or_default().to_string(), r["path"].as_str().unwrap_or_default().to_string());
            let path = if r["storage_mode"] == "managed" { place(&self.dir, &id, &name)? } else { PathBuf::from(name) };
            r["file"] = json!(path.to_string_lossy());
            r["program"] = json!(PROGRAMS.contains(&r["extension"].as_str().unwrap_or_default()));
            match std::fs::metadata(&path) {
                Err(_) => r["missing"] = json!(true),
                Ok(m) if r["size_bytes"] != json!(m.len()) || r["fs_modified_at"] != json!(modified(&m)) => {
                    // A program may still hold the file; then the next look finds it.
                    let Ok(hash) = file_hash(&path) else { continue };
                    let _ = std::fs::remove_file(thumb_path(&self.dir, &id));
                    self.conn().execute("UPDATE file SET size_bytes=?, fs_modified_at=?, hash_blake3=?, content_text=NULL WHERE id=?", params![m.len() as i64, modified(&m), hash, id])?;
                    r["size_bytes"] = json!(m.len());
                    r["fs_modified_at"] = json!(modified(&m));
                    changed = true;
                }
                Ok(_) => {}
            }
        }
        if changed { self.read_documents(); }
        Ok(())
    }

    pub(crate) fn docs_list(self: &Arc<Self>, a: &Value) -> Result<Value> {
        let text = a["text"].as_str().map(str::trim).filter(|t| !t.is_empty());
        let mut filters = vec![("storage_mode".to_string(), "=".to_string(), json!("managed"))];
        // A search looks everywhere, because the folder is often what one forgot.
        match (text, a["folder"].as_str()) {
            (None, Some("starred")) => filters.push(("starred_at".into(), "!=".into(), Value::Null)),
            (None, Some("none")) => filters.push(("folder_id".into(), "=".into(), Value::Null)),
            (None, Some(id)) if id != "all" => filters.push(("folder_id".into(), "=".into(), json!(id))),
            _ => {}
        }
        let q = entity::Query { kind: "file".into(), filters, text: text.map(String::from), sort: Some(a["sort"].as_str().unwrap_or("title").into()), desc: a["desc"] == true, limit: a["limit"].as_i64(), offset: a["offset"].as_i64().unwrap_or(0), ..Default::default() };
        let mut out = entity::list(&self.conn(), &q)?;
        if let Some(all) = out["rows"].as_array_mut() { self.refreshed(all)?; }
        Ok(out)
    }

    /// What the side panel shows besides the usual parts of a record.
    pub(crate) fn docs_detail(self: &Arc<Self>, d: &mut Value) -> Result<()> {
        self.refreshed(std::slice::from_mut(&mut d["record"]))?;
        let c = self.conn();
        let r = &d["record"];
        let (id, folder) = (r["id"].as_str().unwrap_or_default().to_string(), r["folder_id"].as_str().map(String::from));
        let text: Option<String> = c.query_row("SELECT content_text FROM file WHERE id=?", [&id], |r| r.get(0))?;
        d["unread"] = json!(text.is_none());
        d["text"] = json!(text.map(|t| crate::email::signals::clip(&t, 4000)));
        d["folder"] = json!(match folder { Some(f) => folder_names(&c, &f)?, None => vec![] });
        Ok(())
    }

    /// The picture of a document: small ones are kept, larger ones made when asked.
    pub fn docs_picture(&self, id: &str, max: u32) -> Result<Vec<u8>> {
        let d = present(find(&self.conn(), &self.dir, id)?)?;
        if max > 320 { return guarded(|| pages::small(&d.path, &d.ext, max.min(2000))); }
        let kept = thumb_path(&self.dir, id);
        if let Ok(b) = std::fs::read(&kept) { return Ok(b); }
        let b = guarded(|| pages::small(&d.path, &d.ext, 320))?;
        if std::fs::create_dir_all(self.dir.join(THUMBS)).is_ok() { let _ = std::fs::write(&kept, &b); }
        Ok(b)
    }

    /// Name, folder, star and notes. A new name also reaches the stored file.
    pub(crate) fn docs_update(&self, id: &str, title: Option<&str>, mut f: Map<String, Value>) -> Result<Value> {
        if f.keys().any(|k| !OPEN_FIELDS.contains(&k.as_str())) { return Err(Error::invalid("This cannot be changed here.")); }
        let mut back = None;
        let r = self.tx(|c| {
            if let Some(t) = title { back = rename(c, &self.dir, id, t, &mut f)?; }
            entity::update(c, id, title, f)
        });
        if let (Err(_), Some((now, was))) = (&r, &back) { let _ = std::fs::rename(now, was); }
        r
    }
    pub(crate) fn docs_move(&self, ids: &[String], folder: Option<&str>) -> Result<()> {
        self.check_folder(folder)?;
        for id in ids { self.docs_update(id, None, Map::from_iter([("folder_id".to_string(), json!(folder))]))?; }
        Ok(())
    }

    pub(crate) fn docs_open(&self, id: &str) -> Result<Value> {
        let d = present(find(&self.conn(), &self.dir, id)?)?;
        let program = PROGRAMS.contains(&d.ext.as_str());
        (self.open)(&d.path.to_string_lossy(), if program { OpenAs::Reveal } else { OpenAs::File })?;
        Ok(json!({"shown": program}))
    }

    fn several(&self, ids: &[String]) -> Result<Vec<Doc>> {
        let c = self.conn();
        ids.iter().map(|id| present(find(&c, &self.dir, id)?)).collect()
    }
    pub(crate) fn docs_copy(&self, ids: &[String]) -> Result<Value> {
        let all = self.several(ids)?;
        if all.is_empty() { return Err(Error::invalid("Choose a document first.")); }
        clip::copy_files(&all.iter().map(|d| d.path.clone()).collect::<Vec<_>>())?;
        Ok(json!({"count": all.len()}))
    }

    /// Writes copies to a folder outside Everpane. Existing files are never replaced.
    /// Without `ids`, everything is written with its folders.
    pub(crate) fn docs_save(&self, ids: Option<&[String]>, dest: &Path) -> Result<Value> {
        let (cancel, _g) = self.start_job("docs")?;
        if !dest.is_dir() { return Err(Error::new("file", "The folder was not found.")); }
        let mut work: Vec<(Doc, PathBuf)> = vec![];
        let (root, mut missing) = match ids {
            Some(ids) => { for d in self.several(ids)? { work.push((d, dest.into())); } (dest.to_path_buf(), 0) }
            None => {
                let (c, root, mut missing) = (self.conn(), unique_path(&dest.join(format!("Everpane documents {}", dates::today()))), 0);
                for r in rows(&c, "SELECT f.id, f.folder_id FROM file f JOIN record r ON r.id=f.id WHERE f.storage_mode='managed' AND r.deleted_at IS NULL ORDER BY f.id", [])? {
                    let d = find(&c, &self.dir, r["id"].as_str().unwrap_or_default())?;
                    if !d.path.is_file() { missing += 1; continue; }
                    let to = match r["folder_id"].as_str() { Some(f) => folder_names(&c, f)?.iter().fold(root.clone(), |p, n| p.join(clean_name(n, ""))), None => root.clone() };
                    work.push((d, to));
                }
                (root, missing)
            }
        };
        if work.is_empty() { return Err(Error::invalid("There are no documents to save.")); }
        let mut saved = vec![];
        for (n, (d, to)) in work.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) { return Err(Error::new("cancelled", format!("Stopped after {} of {} documents.", saved.len(), work.len()))); }
            if n % 20 == 0 && work.len() > 20 { self.tell("docs", json!({"phase": "saving", "done": n, "total": work.len(), "name": d.title})); }
            std::fs::create_dir_all(to)?;
            let name = d.path.file_name().unwrap_or_default();
            let file = unique_path(&to.join(name));
            match std::fs::copy(&d.path, &file) { Ok(_) => saved.push(file.to_string_lossy().to_string()), Err(e) if e.kind() == std::io::ErrorKind::NotFound => missing += 1, Err(e) => return Err(e.into()) }
        }
        if work.len() > 20 { self.tell("docs", json!({"phase": "added"})); }
        Ok(json!({"count": saved.len(), "missing": missing, "path": if ids.is_some() { saved.first().cloned().unwrap_or_default() } else { root.to_string_lossy().to_string() }}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gmail::Endpoints;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    type Opened = Arc<Mutex<Vec<(String, OpenAs)>>>;
    struct Place { dir: tempfile::TempDir, app: Arc<App>, opened: Opened }
    fn new_place() -> Place {
        let dir = tempfile::tempdir().unwrap();
        let opened: Opened = Default::default();
        let o = opened.clone();
        let app = Arc::new(App::open(dir.path().join("data"), "t-", Endpoints::default(), Box::new(|_, _| {}), Box::new(move |p, how| { o.lock().unwrap().push((p.into(), how)); Ok(()) })).unwrap());
        Place { dir, app, opened }
    }
    impl Place {
        fn call(&self, n: &str, a: Value) -> Result<Value> { self.app.call(n, &a) }
        fn file(&self, name: &str, text: &str) -> String {
            let p = self.dir.path().join("mine").join(name);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, text).unwrap();
            p.to_string_lossy().into()
        }
        fn add(&self, paths: &[&str], folder: Option<&str>) -> Value { self.call("docs.add", json!({"paths": paths, "folder": folder})).unwrap() }
        fn one(&self, path: &str) -> String { self.add(&[path], None)["added"][0]["id"].as_str().unwrap().into() }
        fn list(&self, folder: &str) -> Vec<Value> { self.call("docs.list", json!({"folder": folder})).unwrap()["rows"].as_array().unwrap().clone() }
        fn wait_read(&self) {
            let t = Instant::now();
            while self.call("docs.folders", json!({})).unwrap()["unread"] != 0 { assert!(t.elapsed() < Duration::from_secs(20), "reading takes too long"); std::thread::sleep(Duration::from_millis(20)); }
        }
    }
    fn names(v: &[Value]) -> Vec<&str> { v.iter().map(|r| r["title"].as_str().unwrap()).collect() }

    #[test]
    fn names_are_safe_for_windows() {
        for (t, e, want) in [("CV: 2026/27?", "pdf", "CV- 2026-27-.pdf"), ("con", "txt", "_con.txt"), ("COM1", "", "_COM1"), ("Zeugnis – Zoë.", "pdf", "Zeugnis – Zoë.pdf"), ("  ", "jpg", "Document.jpg"), ("bill\u{202e}fdp", "exe", "billfdp.exe"), ("common", "txt", "common.txt")] { assert_eq!(clean_name(t, e), want); }
        assert!(clean_name(&"ü".repeat(400), "pdf").chars().count() < 120);
        assert_eq!(split_name(Path::new("C:\\a\\Marks.v2.PDF")), ("Marks.v2".into(), "pdf".into()));
        assert_eq!(split_name(Path::new("C:\\a\\README")), ("README".into(), String::new()));
        for (id, n) in [("..", "a"), ("x", "..\\a"), ("x", "a/b"), ("", "a"), ("x", "C:a")] { assert!(place(Path::new("D"), id, n).is_err()); }
    }

    #[test]
    fn a_document_is_copied_found_opened_and_given_out() {
        let p = new_place();
        let src = p.file("Marksheet 12.txt", "Physics 91, Chemistry 88, roll number 4711");
        let folder = p.call("docs.folder", json!({"action": "create", "name": "Marksheets"})).unwrap()["id"].as_str().unwrap().to_string();
        let r = p.add(&[&src], Some(&folder));
        assert_eq!((r["added"].as_array().unwrap().len(), r["failed"].as_array().unwrap().len()), (1, 0));
        assert!(Path::new(&src).exists(), "the original stays");
        // The same contents under another name are not stored twice.
        let twin = p.file("Copy of it.txt", "Physics 91, Chemistry 88, roll number 4711");
        let r = p.add(&[&twin], None);
        assert_eq!((r["known"][0]["title"].as_str(), r["known"][0]["folder"].as_str()), (Some("Marksheet 12"), Some("Marksheets")));
        p.wait_read();
        for w in ["marksheet", "4711", "chemistry", "txt"] { let f = p.call("search", json!({"text": w})).unwrap(); assert_eq!((f.as_array().unwrap().len(), f[0]["kind"].as_str()), (1, Some("file")), "{w}"); }

        let row = p.list(&folder).remove(0);
        let (id, file) = (row["id"].as_str().unwrap(), row["file"].as_str().unwrap().to_string());
        assert!(file.ends_with("Marksheet 12.txt") && Path::new(&file).starts_with(p.app.dir.join(DIR)));
        assert_eq!(p.call("docs.open", json!({"id": id})).unwrap()["shown"], false);
        let run = p.one(&p.file("setup.exe", "MZ"));
        assert_eq!(p.call("docs.open", json!({"id": run})).unwrap()["shown"], true);
        assert_eq!(p.opened.lock().unwrap().iter().map(|o| o.1).collect::<Vec<_>>(), [OpenAs::File, OpenAs::Reveal], "programs are never started");

        // A new name reaches the file on the disk, and the panel shows the text.
        p.call("update", json!({"id": id, "title": "Marksheet: class 12"})).unwrap();
        let d = p.call("get", json!({"id": id})).unwrap();
        assert!(d["record"]["file"].as_str().unwrap().ends_with("Marksheet- class 12.txt") && Path::new(d["record"]["file"].as_str().unwrap()).exists() && !Path::new(&file).exists());
        assert_eq!((d["text"].as_str().unwrap().contains("4711"), d["folder"][0].as_str()), (true, Some("Marksheets")));

        // Copies outside never replace anything.
        let out = p.dir.path().join("out");
        std::fs::create_dir(&out).unwrap();
        for _ in 0..2 { p.call("docs.save", json!({"ids": [id], "dir": out})).unwrap(); }
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 2);
        p.call("docs.save", json!({"dir": out})).unwrap();
        assert!(out.join(format!("Everpane documents {}", dates::today())).join("Marksheets").join("Marksheet- class 12.txt").exists());
        assert!(p.call("create", json!({"kind": "file", "title": "x", "fields": {"path": "C:\\Windows"}})).is_err(), "records without a copy are refused");
        assert!(p.call("update", json!({"id": id, "fields": {"path": "..\\..\\x"}})).is_err(), "the place of a file cannot be set from outside");
    }

    #[test]
    fn whole_folders_keep_their_structure() {
        let p = new_place();
        for (n, t) in [("Papers\\a.txt", "one"), ("Papers\\School\\b.txt", "two"), ("Papers\\School\\desktop.ini", "x"), ("Papers\\~$b.docx", "lock"), ("Papers\\Shortcut.lnk", "L")] { p.file(n, t); }
        std::fs::create_dir_all(p.dir.path().join("mine\\Papers\\Empty")).unwrap();
        let top = p.dir.path().join("mine").join("Papers").to_string_lossy().to_string();
        let r = p.add(&[&top, "C:\\no\\such file.pdf"], None);
        assert_eq!((r["added"].as_array().unwrap().len(), r["failed"].as_array().unwrap().len()), (2, 2), "{r}");
        let o = p.call("docs.folders", json!({})).unwrap();
        let all = o["folders"].as_array().unwrap();
        assert_eq!(all.iter().map(|f| f["name"].as_str().unwrap()).collect::<Vec<_>>(), ["Papers", "School"]);
        assert_eq!(all[1]["parent_id"], all[0]["id"]);
        // Adding it again finds the same folders and stores nothing new.
        assert_eq!(p.add(&[&top], None)["known"].as_array().unwrap().len(), 2);
        assert_eq!(p.call("docs.folders", json!({})).unwrap()["total"], 2);
    }

    #[test]
    fn folders_can_be_renamed_moved_and_removed_without_losing_anything() {
        let p = new_place();
        let act = |v: Value| p.call("docs.folder", v);
        let new = |n: &str, up: Option<&str>| act(json!({"action": "create", "name": n, "parent_id": up})).unwrap()["id"].as_str().unwrap().to_string();
        let (school, exams) = (new("School", None), new("Exams", None));
        let marks = new("Marks", Some(&school));
        new("Exams", Some(&school));
        assert_eq!(act(json!({"action": "create", "name": "school"})).unwrap_err().code, "duplicate");
        assert!(act(json!({"action": "create", "name": "  "})).is_err());
        p.add(&[&p.file("ten.txt", "ten")], Some(&marks));
        assert_eq!(p.call("search", json!({"text": "school"})).unwrap().as_array().unwrap().len(), 1, "found by the name of a folder above");
        assert!(act(json!({"action": "move", "id": school, "parent_id": marks})).unwrap_err().message.contains("into itself"));
        act(json!({"action": "rename", "id": school, "name": "University"})).unwrap();
        assert_eq!((p.call("search", json!({"text": "school"})).unwrap().as_array().unwrap().len(), p.call("search", json!({"text": "university"})).unwrap().as_array().unwrap().len()), (0, 1));
        act(json!({"action": "move", "id": marks, "parent_id": exams})).unwrap();
        // A document in the trash is still in its folder, and follows as well.
        let id = p.list(&marks)[0]["id"].as_str().unwrap().to_string();
        p.call("state", json!({"ids": [id], "action": "trash"})).unwrap();
        act(json!({"action": "remove", "id": marks})).unwrap();
        p.call("state", json!({"ids": [id], "action": "restore"})).unwrap();
        assert_eq!(names(&p.list(&exams)), ["ten"]);
        // "University" holds a folder "Exams"; moving up, it gets a free name.
        act(json!({"action": "remove", "id": school})).unwrap();
        let o = p.call("docs.folders", json!({})).unwrap();
        assert_eq!(o["folders"].as_array().unwrap().iter().map(|f| f["name"].as_str().unwrap()).collect::<Vec<_>>(), ["Exams", "Exams (2)"]);
        act(json!({"action": "remove", "id": exams})).unwrap();
        assert_eq!((names(&p.list("none")), p.list("all").len()), (vec!["ten"], 1));
        assert_eq!(rows(&p.app.conn(), "PRAGMA foreign_key_check", []).unwrap().len(), 0);
    }

    #[test]
    fn edits_made_elsewhere_are_noticed_and_missing_files_are_told() {
        let p = new_place();
        let id = p.one(&p.file("cv.txt", "first version"));
        p.wait_read();
        p.call("update", json!({"id": id, "fields": {"starred_at": 1}})).unwrap();
        assert_eq!((p.list("starred").len(), p.call("home", json!({})).unwrap()["documents"][0]["title"].as_str()), (1, Some("cv")));
        let file = p.list("all")[0]["file"].as_str().unwrap().to_string();
        std::fs::write(&file, "second version, with Heidelberg").unwrap();
        assert_eq!(p.list("all")[0]["size_bytes"], 31);
        p.wait_read();
        assert_eq!(p.call("search", json!({"text": "heidelberg"})).unwrap().as_array().unwrap().len(), 1);
        std::fs::remove_file(&file).unwrap();
        assert_eq!(p.list("all")[0]["missing"], true);
        assert_eq!(p.call("docs.open", json!({"id": id})).unwrap_err().code, "missing");
        // Lost contents can be added again.
        assert_eq!(p.add(&[&p.file("cv2.txt", "second version, with Heidelberg")], None)["added"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn small_pictures_are_kept_and_made_again_after_a_change() {
        let p = new_place();
        let src = p.dir.path().join("Photo.png");
        image::RgbImage::from_pixel(900, 600, image::Rgb([200, 30, 30])).save(&src).unwrap();
        let id = p.one(&src.to_string_lossy());
        let first = image::load_from_memory(&p.app.docs_picture(&id, 320).unwrap()).unwrap().to_rgb8();
        assert_eq!(first.dimensions(), (320, 213));
        assert!(thumb_path(&p.app.dir, &id).exists());
        let file = p.list("all")[0]["file"].as_str().unwrap().to_string();
        image::RgbImage::from_pixel(400, 400, image::Rgb([20, 30, 200])).save(&file).unwrap();
        p.list("all");
        assert_eq!(image::load_from_memory(&p.app.docs_picture(&id, 320).unwrap()).unwrap().to_rgb8().dimensions(), (320, 320));
        let text = p.one(&p.file("a.txt", "a"));
        assert_eq!(p.app.docs_picture(&text, 320).unwrap_err().code, "no_preview");
    }

    #[test]
    fn removing_for_good_uses_the_recycle_bin() {
        let p = new_place();
        let word = format!("Everpane test {}", new_id());
        let id = p.one(&p.file(&format!("{word}.txt"), "bin"));
        assert!(p.call("purge", json!({"ids": [id]})).is_err(), "only from the trash");
        assert_eq!(p.list("all").len(), 1);
        p.call("state", json!({"ids": [id], "action": "trash"})).unwrap();
        assert!(p.list("all").is_empty());
        let own = p.app.dir.join(DIR).join(&id);
        assert!(own.exists(), "the copy stays while the document is in the trash");
        p.call("purge", json!({"ids": [id]})).unwrap();
        assert!(!own.exists() && p.call("get", json!({"id": id})).is_err());
        // It really is in the Recycle Bin. Only this one test file is taken out of it again.
        let mine: Vec<_> = trash::os_limited::list().unwrap().into_iter().filter(|i| i.name.to_string_lossy().contains(&word)).collect();
        assert_eq!(mine.len(), 1);
        trash::os_limited::purge_all(mine).unwrap();
    }
}
