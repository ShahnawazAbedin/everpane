//! Backups with My Documents. Without documents a backup is one database file, as in
//! earlier versions. With documents it is a ZIP archive: the database, every stored
//! copy, and a list with the size and checksum of each. Both kinds can be restored.

use crate::{api::App, db::{self, new_id, now_ms, unique_path, FILE as DB}, docs, earlier, entity::rows, perf, services, Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

const LIST: &str = "manifest.json";
/// Set while folders are exchanged, and gone as soon as the restored data is in place.
const PENDING: &str = "restore.pending";
/// Compressing these again costs time and saves nothing.
const PACKED: &[&str] = &["jpg", "jpeg", "png", "webp", "zip", "7z", "rar", "docx", "xlsx", "pptx", "odt", "ods", "odp", "mp4", "mp3", "m4a", "mov", "heic", "epub", "gz"];

#[derive(Serialize, Deserialize)]
struct Entry { path: String, size: u64, hash: String, modified: i64 }
#[derive(Serialize, Deserialize)]
struct Manifest { app_version: String, created_at: i64, files: Vec<Entry>, missing: Vec<String> }

/// Backups of LifeOS, the earlier name of this app, can be restored as well.
fn is_db(name: &str) -> bool { name == DB || name == earlier::DB }

fn damaged() -> Error { Error::new("corrupt", "This backup is damaged or incomplete.") }
fn zip_error(e: zip::result::ZipError) -> Error { match e { zip::result::ZipError::Io(e) => e.into(), _ => damaged() } }
fn go_on(cancel: &AtomicBool) -> Result<()> { if cancel.load(Ordering::Relaxed) { Err(Error::new("cancelled", "Cancelled. Nothing was changed.")) } else { Ok(()) } }

/// Copies and returns size and checksum of what went through.
pub(crate) fn pour(from: &mut dyn Read, to: &mut dyn Write, cancel: &AtomicBool) -> Result<(u64, String)> {
    let (mut h, mut buf, mut size) = (blake3::Hasher::new(), vec![0u8; 1 << 18], 0);
    loop {
        go_on(cancel)?;
        // An error without a Windows number comes from the archive: its contents are wrong.
        let n = from.read(&mut buf).map_err(|e| if e.raw_os_error().is_none() { damaged() } else { e.into() })?;
        if n == 0 { return Ok((size, h.finalize().to_hex().to_string())); }
        h.update(&buf[..n]);
        to.write_all(&buf[..n])?;
        size += n as u64;
    }
}

fn is_archive(file: &Path) -> Result<bool> {
    let mut b = [0u8; 4];
    Ok(std::fs::File::open(file)?.read(&mut b)? == 4 && b == *b"PK\x03\x04")
}
fn open_archive(file: &Path) -> Result<(ZipArchive<std::fs::File>, Manifest)> {
    let mut z = ZipArchive::new(std::fs::File::open(file)?).map_err(zip_error)?;
    let mut b = vec![];
    z.by_name(LIST).map_err(zip_error)?.take(64 << 20).read_to_end(&mut b)?;
    let m = serde_json::from_slice(&b).map_err(|_| damaged())?;
    Ok((z, m))
}
/// Reads one entry and accepts it only if it is exactly what the list says.
fn take_out<R: Read + Seek>(z: &mut ZipArchive<R>, e: &Entry, to: &mut dyn Write, cancel: &AtomicBool) -> Result<()> {
    let mut from = z.by_name(&e.path).map_err(zip_error)?.take(e.size + 1);
    if pour(&mut from, to, cancel)? != (e.size, e.hash.clone()) { return Err(damaged()); }
    Ok(())
}

/// Says what a backup contains, without changing anything.
pub fn inspect(file: &Path, work: &Path) -> Result<Value> {
    if !is_archive(file)? {
        let mut v = serde_json::to_value(db::inspect_backup(file)?)?;
        v["documents"] = json!(0);
        return Ok(v);
    }
    let (mut z, m) = open_archive(file)?;
    let db_entry = m.files.iter().find(|e| is_db(&e.path)).ok_or_else(damaged)?;
    let tmp = work.join(format!("snapshot-{}.db", new_id()));
    let look = |z: &mut ZipArchive<_>| { let mut f = std::fs::File::create(&tmp)?; take_out(z, db_entry, &mut f, &AtomicBool::new(false))?; drop(f); db::inspect_backup(&tmp) };
    let info = look(&mut z);
    let _ = std::fs::remove_file(&tmp);
    let mut v = serde_json::to_value(info?)?;
    v["documents"] = json!(m.files.len() - 1);
    v["documents_size"] = json!(m.files.iter().filter(|e| !is_db(&e.path)).map(|e| e.size).sum::<u64>());
    v["missing"] = json!(m.missing);
    Ok(v)
}

/// Finishes or takes back a restore that was cut off, for example by a power failure.
pub fn recover(conn: &rusqlite::Connection, dir: &Path) -> Result<()> {
    let (now, old, new) = (dir.join(docs::DIR), dir.join("documents.old"), dir.join("documents.new"));
    let pending = services::setting(conn, PENDING)? == json!(true);
    if old.exists() {
        if pending {
            // The data was not replaced yet, so the previous documents belong to it.
            if now.exists() { std::fs::rename(&now, &new)?; }
            std::fs::rename(&old, &now)?;
        } else { std::fs::remove_dir_all(&old)?; }
    }
    if pending { conn.execute("DELETE FROM app_setting WHERE key=?", [PENDING])?; }
    if new.exists() { std::fs::remove_dir_all(&new)?; }
    for f in std::fs::read_dir(dir)?.flatten() {
        let n = f.file_name().to_string_lossy().to_string();
        if n.starts_with("snapshot-") && [".db", ".part", ".db-wal", ".db-shm", ".db-journal"].iter().any(|e| n.ends_with(e)) { let _ = std::fs::remove_file(f.path()); }
    }
    Ok(())
}

impl App {
    pub(crate) fn backup(self: &Arc<Self>, dest: &Path) -> Result<Value> {
        let (cancel, _g) = self.start_job("backup")?;
        let r = self.write_backup(dest, false, &cancel);
        self.tell("backup", json!({"phase": "done"}));
        r
    }

    fn write_backup(&self, dest: &Path, before_restore: bool, cancel: &AtomicBool) -> Result<Value> {
        let kind = |k: &'static str| if before_restore { "pre_restore" } else { k };
        {
            let c = self.conn();
            if !c.query_row("SELECT EXISTS(SELECT 1 FROM file WHERE storage_mode='managed')", [], |r| r.get::<_, bool>(0))? { return services::backup(&c, dest, kind("database")); }
        }
        std::fs::create_dir_all(dest)?;
        // A copy of the database is made first, so Everpane stays usable while files are packed.
        let snap = self.dir.join(format!("snapshot-{}.db", new_id()));
        db::backup_to(&self.conn(), &snap)?;
        let stamp = jiff::ZonedDateTime::now().strftime("%Y-%m-%d %H-%M-%S").to_string();
        let path = unique_path(&dest.join(format!("Everpane {stamp}.everpanebackup")));
        let part = path.with_extension("part");
        let made = self.pack(&snap, &part, cancel).and_then(|m| { std::fs::rename(&part, &path)?; Ok(m) });
        let _ = std::fs::remove_file(&snap);
        let m = match made { Ok(m) => m, Err(e) => { let _ = std::fs::remove_file(&part); return Err(e); } };
        let (size, sum) = (std::fs::metadata(&path)?.len(), services::sha256(&path)?);
        services::note_backup(&self.conn(), &path, kind("full"), size, &sum)?;
        Ok(json!({"path": path.to_string_lossy(), "size": size, "documents": m.files.len() - 1, "missing": m.missing}))
    }

    fn pack(&self, snap: &Path, part: &Path, cancel: &AtomicBool) -> Result<Manifest> {
        let c = rusqlite::Connection::open_with_flags(snap, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let list = rows(&c, "SELECT f.id, f.size_bytes, r.title FROM file f JOIN record r ON r.id=f.id WHERE f.storage_mode='managed' ORDER BY f.id", [])?;
        let need = std::fs::metadata(snap)?.len() + list.iter().filter_map(|r| r["size_bytes"].as_u64()).sum::<u64>();
        if part.parent().and_then(perf::free_space).is_some_and(|f| f < need + (50 << 20)) { return Err(Error::new("full", "There is not enough free space in this folder for the backup.")); }
        let mut m = Manifest { app_version: env!("CARGO_PKG_VERSION").into(), created_at: now_ms(), files: vec![], missing: vec![] };
        let mut z = ZipWriter::new(std::io::BufWriter::new(std::fs::File::create(part)?));
        let mut add = |z: &mut ZipWriter<_>, file: &Path, name: String, squeeze: bool| -> Result<()> {
            let mut f = std::fs::File::open(file)?;
            let meta = f.metadata()?;
            let o = SimpleFileOptions::default().compression_method(if squeeze { CompressionMethod::Deflated } else { CompressionMethod::Stored }).compression_level(squeeze.then_some(3)).large_file(meta.len() > 0xf000_0000);
            z.start_file(name.clone(), o).map_err(zip_error)?;
            let (size, hash) = pour(&mut f, z, cancel)?;
            m.files.push(Entry { path: name, size, hash, modified: docs::modified(&meta) });
            Ok(())
        };
        add(&mut z, snap, DB.into(), true)?;
        let (total, mut told) = (list.len(), std::time::Instant::now());
        let mut missing = vec![];
        for (n, r) in list.iter().enumerate() {
            if n == 0 || told.elapsed().as_millis() > 200 { told = std::time::Instant::now(); self.tell("backup", json!({"phase": "packing", "done": n, "total": total, "name": r["title"]})); }
            let d = docs::find(&c, &self.dir, r["id"].as_str().unwrap_or_default())?;
            if !d.path.is_file() { missing.push(d.title); continue; }
            let name = format!("{}/{}/{}", docs::DIR, d.id, d.path.file_name().unwrap_or_default().to_string_lossy());
            add(&mut z, &d.path, name, !PACKED.contains(&d.ext.as_str()))?;
        }
        m.missing = missing;
        z.start_file(LIST, SimpleFileOptions::default()).map_err(zip_error)?;
        z.write_all(&serde_json::to_vec(&m)?)?;
        let mut out = z.finish().map_err(zip_error)?;
        out.flush()?;
        out.get_ref().sync_all()?;
        drop(out);
        // Only a backup that can be read back completely counts as one.
        self.tell("backup", json!({"phase": "checking"}));
        let (mut z, again) = open_archive(part)?;
        for e in &again.files { take_out(&mut z, e, &mut std::io::sink(), cancel)?; }
        Ok(again)
    }

    /// Replaces the present data and documents. Everything is checked first, the present
    /// state is saved as a backup, and any failure puts it back as it was.
    pub(crate) fn restore(self: &Arc<Self>, file: &Path) -> Result<Value> {
        let before = self.account()?;
        let kept = self.exchange(true, |new, work, cancel| if is_archive(file)? { self.unpack(file, new, work, cancel)?; Ok(work.to_path_buf()) } else { Ok(file.to_path_buf()) })?;
        self.settle_sign_in(before)?;
        Ok(kept)
    }

    /// `fetch` puts the documents into the first folder and says where the new database is.
    /// The second path is free for a working copy of it. `keep` saves the present state.
    pub(crate) fn exchange(self: &Arc<Self>, keep: bool, fetch: impl FnOnce(&Path, &Path, &AtomicBool) -> Result<PathBuf>) -> Result<Value> {
        self.cancel("reading");
        for _ in 0..200 { if !self.running("reading") { break; } std::thread::sleep(Duration::from_millis(50)); }
        let (cancel, guard) = self.start_job("backup")?;
        if self.job_count() > 1 { return Err(Error::new("busy", "Wait until the running work is finished.")); }
        let (new, work, undo) = (self.dir.join("documents.new"), self.dir.join(format!("snapshot-{}.db", new_id())), self.dir.join(format!("snapshot-{}.db", new_id())));
        let r = self.replace_all(keep, fetch, &new, &work, &undo, &cancel);
        for f in [&work, &undo, &earlier::beside(&work, "-wal"), &earlier::beside(&work, "-shm")] { let _ = std::fs::remove_file(f); }
        let _ = std::fs::remove_dir_all(&new);
        drop(guard);
        self.tell("backup", json!({"phase": "done"}));
        self.read_documents();
        r
    }

    fn replace_all(&self, keep: bool, fetch: impl FnOnce(&Path, &Path, &AtomicBool) -> Result<PathBuf>, new: &Path, work: &Path, undo: &Path, cancel: &AtomicBool) -> Result<Value> {
        if new.exists() { std::fs::remove_dir_all(new)?; }
        std::fs::create_dir_all(new)?;
        let data = fetch(new, work, cancel)?;
        db::inspect_backup(&data)?;
        let kept = if keep { self.write_backup(&self.dir.join("backups"), true, cancel)? } else { Value::Null };
        go_on(cancel)?;

        let (now, old) = (self.dir.join(docs::DIR), self.dir.join("documents.old"));
        std::fs::create_dir_all(&now)?;
        let mut c = self.conn();
        db::backup_to(&c, undo)?;
        services::set_setting(&c, PENDING, &json!(true))?;
        let settle = |c: &rusqlite::Connection| c.execute("DELETE FROM app_setting WHERE key=?", [PENDING]);
        if std::fs::rename(&now, &old).is_err() {
            settle(&c)?;
            return Err(Error::new("in_use", "A stored document is open in another program. Close it and try again."));
        }
        let run = |c: &mut rusqlite::Connection| -> Result<()> { std::fs::rename(new, &now)?; services::restore(c, &data) };
        if let Err(e) = run(&mut c) {
            if now.exists() { std::fs::rename(&now, new)?; }
            std::fs::rename(&old, &now)?;
            db::restore_from(&mut c, undo)?;
            settle(&c)?;
            return Err(e);
        }
        settle(&c)?;
        // These documents are in the backup that was made and checked a moment ago.
        let _ = std::fs::remove_dir_all(&old);
        docs::forget_thumbs(&self.dir);
        Ok(kept)
    }

    fn unpack(&self, file: &Path, new: &Path, work: &Path, cancel: &AtomicBool) -> Result<()> {
        let (mut z, m) = open_archive(file)?;
        let need: u64 = m.files.iter().map(|e| e.size).sum();
        if perf::free_space(&self.dir).is_some_and(|f| f < need + (300 << 20)) { return Err(Error::new("full", "There is not enough free space on the drive of Everpane for this backup.")); }
        let (total, mut told) = (m.files.len(), std::time::Instant::now());
        for (n, e) in m.files.iter().enumerate() {
            if n == 0 || told.elapsed().as_millis() > 200 { told = std::time::Instant::now(); self.tell("backup", json!({"phase": "unpacking", "done": n, "total": total})); }
            let to = if is_db(&e.path) { work.to_path_buf() } else {
                // Names come from a file, so they may only lead to their own place.
                let mut p = e.path.split('/');
                let (Some(docs::DIR), Some(id), Some(name), None) = (p.next(), p.next(), p.next(), p.next()) else { return Err(damaged()) };
                docs::inside(new, id, name)?
            };
            if let Some(d) = to.parent() { std::fs::create_dir_all(d)?; }
            let mut f = std::fs::File::create(&to)?;
            take_out(&mut z, e, &mut f, cancel)?;
            let _ = f.set_modified(UNIX_EPOCH + Duration::from_millis(e.modified.max(0) as u64));
        }
        if !work.exists() { return Err(damaged()); }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gmail::Endpoints;

    fn app(dir: &Path) -> Arc<App> { Arc::new(App::open(dir.join("data"), "t-", Endpoints::default(), Box::new(|_, _| {}), Box::new(|_, _| Ok(()))).unwrap()) }
    fn add(a: &Arc<App>, dir: &Path, name: &str, text: &str) -> String {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        a.call("docs.add", &json!({"paths": [p]})).unwrap()["added"][0]["id"].as_str().unwrap().into()
    }
    fn titles(a: &Arc<App>) -> Vec<String> { a.call("docs.list", &json!({"folder": "all"})).unwrap()["rows"].as_array().unwrap().iter().map(|r| { assert_ne!(r["missing"], true, "{r}"); r["title"].as_str().unwrap().into() }).collect() }
    fn read(a: &Arc<App>) { for _ in 0..500 { if a.call("docs.folders", &json!({})).unwrap()["unread"] == 0 && !a.running("reading") { return; } std::thread::sleep(Duration::from_millis(20)); } panic!("reading takes too long"); }

    #[test]
    fn documents_are_part_of_backup_and_restore() {
        let t = tempfile::tempdir().unwrap();
        let (a, out) = (app(t.path()), t.path().join("out"));
        // Without documents the backup is the plain database, as before.
        let plain = a.call("backup", &json!({"dir": out})).unwrap();
        assert!(!is_archive(Path::new(plain["path"].as_str().unwrap())).unwrap());
        assert_eq!(a.call("backup.inspect", &json!({"path": plain["path"]})).unwrap()["documents"], 0);

        let one = add(&a, t.path(), "Marksheet.txt", "Physics 91");
        add(&a, t.path(), "CV.txt", "Curriculum vitae");
        read(&a);
        let full = a.call("backup", &json!({"dir": out})).unwrap();
        assert_eq!((full["documents"].as_i64(), full["missing"].as_array().unwrap().len()), (Some(2), 0));
        let look = a.call("backup.inspect", &json!({"path": full["path"]})).unwrap();
        assert_eq!((look["documents"].as_i64(), look["counts"][0][1].as_i64()), (Some(2), Some(2)));

        // Later changes are undone by restoring, in the data and in the files.
        a.call("update", &json!({"id": one, "title": "Renamed"})).unwrap();
        add(&a, t.path(), "Later.txt", "Added later");
        read(&a);
        let kept = a.call("backup.restore", &json!({"path": full["path"]})).unwrap();
        assert_eq!(titles(&a), ["CV", "Marksheet"]);
        assert_eq!(a.call("docs.folders", &json!({})).unwrap()["unread"], 0, "restored files are not taken for changed ones");
        assert_eq!(a.call("search", &json!({"text": "physics"})).unwrap().as_array().unwrap().len(), 1);
        a.call("backup.restore", &json!({"path": kept["path"]})).unwrap();
        assert_eq!(titles(&a), ["CV", "Later", "Renamed"]);
        a.call("backup.restore", &json!({"path": plain["path"]})).unwrap();
        assert!(titles(&a).is_empty() && std::fs::read_dir(a.dir.join(docs::DIR)).unwrap().count() == 0);
        assert_eq!(a.call("backups", &json!({})).unwrap().as_array().unwrap().len(), 5);
        for n in ["documents.old", "documents.new"] { assert!(!a.dir.join(n).exists()); }
        assert!(!std::fs::read_dir(&a.dir).unwrap().flatten().any(|f| f.file_name().to_string_lossy().starts_with("snapshot-")));
    }

    #[test]
    fn a_damaged_backup_changes_nothing_and_missing_files_are_named() {
        let t = tempfile::tempdir().unwrap();
        let (a, out) = (app(t.path()), t.path().join("out"));
        let id = add(&a, t.path(), "Photo.jpg", &"not really a photo ".repeat(4000));
        add(&a, t.path(), "Keep.txt", "keep me");
        read(&a);
        let full = a.call("backup", &json!({"dir": out})).unwrap()["path"].as_str().unwrap().to_string();
        let mut b = std::fs::read(&full).unwrap();
        // The photo is stored without compression, so its bytes can be found and changed.
        let at = b.windows(14).rposition(|w| w == b"not really a p").unwrap();
        b[at] ^= 1;
        let bad = out.join("bad.everpanebackup");
        std::fs::write(&bad, &b).unwrap();
        assert_eq!(a.call("backup.restore", &json!({"path": bad})).unwrap_err().code, "corrupt");
        std::fs::write(&bad, &b[..b.len() / 2]).unwrap();
        assert_eq!(a.call("backup.inspect", &json!({"path": bad})).unwrap_err().code, "corrupt");
        assert!(a.call("backup.restore", &json!({"path": bad})).is_err());
        assert_eq!(titles(&a), ["Keep", "Photo"]);

        // A document that is open elsewhere stops the exchange before anything is replaced.
        let file = docs::find(&a.conn(), &a.dir, &id).unwrap().path;
        let open = { use std::os::windows::fs::OpenOptionsExt; std::fs::OpenOptions::new().read(true).share_mode(1).open(&file).unwrap() };
        assert_eq!(a.call("backup.restore", &json!({"path": full})).unwrap_err().code, "in_use");
        drop(open);
        assert_eq!(titles(&a), ["Keep", "Photo"]);

        std::fs::remove_file(&file).unwrap();
        assert_eq!(a.call("backup", &json!({"dir": out})).unwrap()["missing"], json!(["Photo"]));
    }

    #[test]
    fn an_interrupted_restore_is_settled_at_the_next_start() {
        let t = tempfile::tempdir().unwrap();
        let a = app(t.path());
        add(&a, t.path(), "Mine.txt", "mine");
        read(&a);
        // As if the power failed after the folders were exchanged, before the data was.
        services::set_setting(&a.conn(), PENDING, &json!(true)).unwrap();
        let d = a.dir.clone();
        drop(a);
        std::fs::rename(d.join("documents"), d.join("documents.old")).unwrap();
        std::fs::create_dir(d.join("documents")).unwrap();
        std::fs::write(d.join("snapshot-x.db"), "left over").unwrap();
        let a = app(t.path());
        assert_eq!(titles(&a), ["Mine"]);
        assert!(!d.join("documents.old").exists() && !d.join("documents.new").exists() && !d.join("snapshot-x.db").exists());
        // As if it failed right after the data was replaced: only the old folder is left to remove.
        drop(a);
        std::fs::create_dir(d.join("documents.old")).unwrap();
        assert_eq!(titles(&app(t.path())), ["Mine"]);
        assert!(!d.join("documents.old").exists());
    }

    #[test]
    fn names_in_a_backup_cannot_lead_outside() {
        let t = tempfile::tempdir().unwrap();
        let a = app(t.path());
        let snap = t.path().join("s.db");
        db::backup_to(&a.conn(), &snap).unwrap();
        // The same archive as LifeOS wrote it is accepted.
        let p = t.path().join("old.lifeosbackup");
        let mut z = ZipWriter::new(std::fs::File::create(&p).unwrap());
        let b = std::fs::read(&snap).unwrap();
        z.start_file("lifeos.db", SimpleFileOptions::default()).unwrap();
        z.write_all(&b).unwrap();
        z.start_file(LIST, SimpleFileOptions::default()).unwrap();
        z.write_all(json!({"app_version": "0.4.0", "created_at": 0, "files": [{"path": "lifeos.db", "size": b.len(), "hash": blake3::hash(&b).to_hex().to_string(), "modified": 0}], "missing": []}).to_string().as_bytes()).unwrap();
        z.finish().unwrap();
        assert_eq!(a.call("backup.inspect", &json!({"path": p})).unwrap()["documents"], 0);
        a.call("backup.restore", &json!({"path": p})).unwrap();
        for name in ["documents/../../evil.txt", "documents/a/..", "other/a/b.txt", "documents/a/b/c.txt", "documents/a/C:x"] {
            let p = t.path().join("evil.everpanebackup");
            let mut z = ZipWriter::new(std::fs::File::create(&p).unwrap());
            let mut files = vec![];
            for (n, b) in [(DB, std::fs::read(&snap).unwrap()), (name, b"x".to_vec())] {
                z.start_file(n, SimpleFileOptions::default()).unwrap();
                z.write_all(&b).unwrap();
                files.push(json!({"path": n, "size": b.len(), "hash": blake3::hash(&b).to_hex().to_string(), "modified": 0}));
            }
            z.start_file(LIST, SimpleFileOptions::default()).unwrap();
            z.write_all(json!({"app_version": "x", "created_at": 0, "files": files, "missing": []}).to_string().as_bytes()).unwrap();
            z.finish().unwrap();
            assert!(a.call("backup.restore", &json!({"path": p})).is_err(), "{name}");
        }
        assert!(!t.path().join("evil.txt").exists() && !a.dir.join("evil.txt").exists());
    }
}
