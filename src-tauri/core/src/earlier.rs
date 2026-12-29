//! Up to version 0.4.0 this app was called LifeOS and kept its data under that name.
//! When the user asks for it, Everpane copies the records, documents, settings and the
//! Gmail sign-in from there. The LifeOS folder is only read and stays as it is.

use crate::{api::App, backup, db, docs, entity::rows, perf, secrets, Error, Result};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::fs::{File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

/// The database of LifeOS, and its name inside LifeOS backups.
pub const DB: &str = "lifeos.db";
const WAL: &str = "lifeos.db-wal";

/// `app.lifeos.desktop\data` for `app.everpane.desktop\data`. Test builds have names of
/// their own, so they never see the data of the installed app.
fn place(dir: &Path) -> Option<PathBuf> {
    let own = dir.parent()?;
    let name = own.file_name()?.to_str().filter(|n| n.contains("everpane"))?;
    let there = own.with_file_name(name.replace("everpane", "lifeos")).join(dir.file_name()?);
    there.join(DB).is_file().then_some(there)
}

/// Opens a file for this program alone. Windows refuses that while LifeOS runs, and
/// LifeOS cannot start and change something while the file is held.
fn alone(file: &Path) -> Result<File> {
    let mut tries = 0;
    loop {
        match OpenOptions::new().read(true).share_mode(0).open(file) {
            // A virus scanner may hold it for a moment.
            Err(e) if e.raw_os_error() == Some(32) && tries < 10 => { tries += 1; std::thread::sleep(Duration::from_millis(100)); }
            Err(e) if e.raw_os_error() == Some(32) => return Err(Error::new("running", "LifeOS is still running. Close it, and if its icon is in the notification area, right-click it and choose Quit. Then try again.")),
            r => return Ok(r?),
        }
    }
}

impl App {
    /// Says whether LifeOS left data on this PC. `null` if not.
    pub(crate) fn earlier(&self) -> Value {
        let Some(at) = place(&self.dir) else { return Value::Null };
        let changed = [DB, WAL].iter().filter_map(|f| at.join(f).metadata().ok()).map(|m| docs::modified(&m)).max();
        json!({"changed_at": changed})
    }

    pub(crate) fn bring(self: &Arc<Self>) -> Result<Value> {
        let from = place(&self.dir).ok_or_else(|| Error::new("not_found", "There is no LifeOS data on this PC."))?;
        let before = self.account()?;
        let used: bool = self.conn().query_row("SELECT EXISTS(SELECT 1 FROM record)", [], |r| r.get(0))?;
        let mut missing = vec![];
        self.exchange(used, |new, work, cancel| self.copy_all(&from, new, work, cancel, &mut missing))?;

        let found = |k: &str| secrets::earlier(&self.key(k)).ok().flatten();
        let (client, refresh) = (found("google-client"), found("google-refresh"));
        let mut moved = false;
        if let (Some(c), Some(r)) = (&client, &refresh) {
            moved = secrets::set(&self.key("google-client"), c).and_then(|_| secrets::set(&self.key("google-refresh"), r)).is_ok();
        } else if let (Some(c), Ok(None)) = (&client, self.client()) { let _ = secrets::set(&self.key("google-client"), c); }
        if !moved { self.settle_sign_in(before)?; }

        let account = self.account()?;
        let c = self.conn();
        let count = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0));
        Ok(json!({
            "records": count("SELECT count(*) FROM record WHERE deleted_at IS NULL AND kind<>'file'")?,
            "documents": count("SELECT count(*) FROM file f JOIN record r ON r.id=f.id WHERE f.storage_mode='managed' AND r.deleted_at IS NULL")?,
            "missing": missing,
            // The account and its state, to say whether Gmail works at once.
            "gmail": account.map(|a| json!({"email": a["account_label"], "status": a["status"]})),
        }))
    }

    fn copy_all(&self, from: &Path, new: &Path, work: &Path, cancel: &AtomicBool, missing: &mut Vec<String>) -> Result<PathBuf> {
        // Both files stay held until the last document is copied.
        let mut main = alone(&from.join(DB))?;
        // Changes that are not in the main file yet, for example after a power failure.
        let mut wal = if from.join(WAL).exists() { Some(alone(&from.join(WAL))?) } else { None };
        backup::pour(&mut main, &mut File::create(work)?, cancel)?;
        if let Some(w) = &mut wal { backup::pour(w, &mut File::create(beside(work, "-wal"))?, cancel)?; }
        let c = Connection::open(work)?;
        c.pragma_update(None, "journal_mode", "DELETE")?;

        let list = rows(&c, "SELECT id, size_bytes FROM file WHERE storage_mode='managed' ORDER BY id", [])?;
        let need = list.iter().filter_map(|r| r["size_bytes"].as_u64()).sum::<u64>();
        if perf::free_space(&self.dir).is_some_and(|f| f < need + (300 << 20)) { return Err(Error::new("full", "There is not enough free space on the drive of Everpane for a copy of your documents.")); }
        let mut told = std::time::Instant::now();
        for (n, r) in list.iter().enumerate() {
            if n == 0 || told.elapsed().as_millis() > 200 { told = std::time::Instant::now(); self.tell("backup", json!({"phase": "copying", "done": n, "total": list.len()})); }
            let d = docs::find(&c, from, r["id"].as_str().unwrap_or_default())?;
            if !d.path.is_file() { missing.push(d.title); continue; }
            let to = docs::inside(new, &d.id, &d.path.file_name().unwrap_or_default().to_string_lossy())?;
            if let Some(p) = to.parent() { std::fs::create_dir_all(p)?; }
            let mut source = File::open(&d.path)?;
            let mut copy = File::create(&to)?;
            let (_, hash) = backup::pour(&mut source, &mut copy, cancel)?;
            let _ = copy.set_modified(UNIX_EPOCH + Duration::from_millis(docs::modified(&source.metadata()?).max(0) as u64));
            drop(copy);
            if db::file_hash(&to)? != hash { return Err(Error::new("copy", format!("\"{}\" could not be copied exactly. Nothing was changed.", d.title))); }
        }
        Ok(work.into())
    }
}

/// `x.db-wal` for `x.db`.
pub(crate) fn beside(file: &Path, end: &str) -> PathBuf { let mut s = file.as_os_str().to_owned(); s.push(end); s.into() }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{gmail::Endpoints, services};

    fn app(dir: PathBuf, vault: &str) -> Arc<App> { Arc::new(App::open(dir, vault, Endpoints::default(), Box::new(|_, _| {}), Box::new(|_, _| Ok(()))).unwrap()) }
    fn every_file(dir: &Path) -> Vec<(PathBuf, String)> {
        let mut all = vec![];
        for e in std::fs::read_dir(dir).unwrap().flatten() { let p = e.path(); if p.is_dir() { all.extend(every_file(&p)); } else { all.push((p.clone(), db::file_hash(&p).unwrap())); } }
        all.sort();
        all
    }
    fn quiet(a: &Arc<App>) { for _ in 0..500 { if !a.running("reading") { return; } std::thread::sleep(Duration::from_millis(20)); } panic!("reading takes too long"); }

    /// A LifeOS folder as a power failure leaves it: the last changes are only in the journal.
    fn lifeos(root: &Path, vault: &str) -> PathBuf {
        let (made, there) = (root.join("made"), root.join("app.lifeos.test").join("data"));
        let a = app(made.clone(), vault);
        for (n, t) in [("Marksheet.txt", "marks"), ("CV.txt", "curriculum"), ("Lost.txt", "lost")] { let p = root.join(n); std::fs::write(&p, t).unwrap(); a.call("docs.add", &json!({"paths": [p]})).unwrap(); }
        quiet(&a);
        a.call("create", &json!({"kind": "task", "title": "From LifeOS"})).unwrap();
        services::set_setting(&a.conn(), "theme", &json!("light")).unwrap();
        a.conn().execute_batch("UPDATE calendar SET name='LifeOS'; INSERT INTO integration_account(id,provider,account_label,scopes_json,status,credential_ref,connected_at) VALUES('acc','google','me@example.com','[]','connected','google-refresh',1);").unwrap();
        std::fs::create_dir_all(&there).unwrap();
        for (f, t) in [(db::FILE, DB), ("everpane.db-wal", WAL)] { std::fs::copy(made.join(f), there.join(t)).unwrap(); }
        assert!(there.join(WAL).metadata().unwrap().len() > 0);
        for d in std::fs::read_dir(made.join(docs::DIR)).unwrap().flatten() {
            let to = there.join(docs::DIR).join(d.file_name());
            std::fs::create_dir_all(&to).unwrap();
            for f in std::fs::read_dir(d.path()).unwrap().flatten() { if f.file_name() != "Lost.txt" { std::fs::copy(f.path(), to.join(f.file_name())).unwrap(); } }
        }
        there
    }

    #[test]
    fn everything_comes_over_and_the_old_folder_stays_as_it_is() {
        let (t, vault) = (tempfile::tempdir().unwrap(), format!("test-{}-", db::new_id()));
        let old = lifeos(t.path(), &vault);
        let before = every_file(&old);
        secrets::set_earlier(&format!("{vault}google-client"), "{\"id\":\"a\",\"secret\":\"b\"}").unwrap();
        secrets::set_earlier(&format!("{vault}google-refresh"), "token").unwrap();
        let a = app(t.path().join("app.everpane.test").join("data"), &vault);
        assert!(a.call("earlier.look", &json!({})).unwrap()["changed_at"].as_i64().unwrap() > 0);
        assert_eq!(a.call("list", &json!({"kind": "task"})).unwrap()["total"], 0, "nothing comes over without being asked for");
        let r = a.call("earlier.bring", &json!({})).unwrap();
        quiet(&a);
        assert_eq!((&r["records"], &r["documents"], &r["missing"]), (&json!(1), &json!(3), &json!(["Lost"])), "{r}");
        assert_eq!(r["gmail"], json!({"email": "me@example.com", "status": "connected"}));
        assert_eq!(secrets::get(&format!("{vault}google-refresh")).unwrap().as_deref(), Some("token"));
        assert_eq!(a.call("list", &json!({"kind": "task"})).unwrap()["rows"][0]["title"], "From LifeOS");
        assert_eq!(a.setting("theme"), json!("light"));
        assert_eq!(a.conn().query_row("SELECT name FROM calendar", [], |r| r.get::<_, String>(0)).unwrap(), "Everpane");
        let docs: Vec<_> = every_file(&a.dir.join(docs::DIR)).iter().map(|f| std::fs::read_to_string(&f.0).unwrap()).collect();
        assert_eq!(docs.len(), 2);
        assert!(docs.contains(&"marks".to_string()) && docs.contains(&"curriculum".to_string()));
        // An empty Everpane needs no safety copy, and nothing temporary is left.
        assert_eq!(a.call("backups", &json!({})).unwrap(), json!([]));
        assert!(std::fs::read_dir(&a.dir).unwrap().flatten().all(|f| { let n = f.file_name().to_string_lossy().to_string(); !n.starts_with("snapshot-") && n != "documents.new" && n != "documents.old" }));
        assert_eq!(every_file(&old), before, "LifeOS keeps its data");
        assert_eq!(secrets::earlier(&format!("{vault}google-refresh")).unwrap().as_deref(), Some("token"));
        for k in ["google-client", "google-refresh"] { secrets::delete(&format!("{vault}{k}")).unwrap(); secrets::delete_earlier(&format!("{vault}{k}")).unwrap(); }
    }

    #[test]
    fn present_data_is_saved_first_and_gmail_asks_again_without_a_sign_in() {
        let (t, vault) = (tempfile::tempdir().unwrap(), format!("test-{}-", db::new_id()));
        lifeos(t.path(), &vault);
        let a = app(t.path().join("app.everpane.test").join("data"), &vault);
        a.call("create", &json!({"kind": "task", "title": "Made in Everpane"})).unwrap();
        // A sign-in for another account must not be used for the mail that comes over.
        secrets::set(&format!("{vault}google-refresh"), "of somebody else").unwrap();
        let r = a.call("earlier.bring", &json!({})).unwrap();
        quiet(&a);
        assert_eq!(r["gmail"]["status"], "expired");
        assert_eq!(secrets::get(&format!("{vault}google-refresh")).unwrap(), None);
        let saved = a.call("backups", &json!({})).unwrap()[0]["path"].as_str().unwrap().to_string();
        a.call("backup.restore", &json!({"path": saved})).unwrap();
        quiet(&a);
        assert_eq!(a.call("list", &json!({"kind": "task"})).unwrap()["rows"][0]["title"], "Made in Everpane");
    }

    #[test]
    fn a_running_lifeos_stops_the_copy_and_nothing_changes() {
        let t = tempfile::tempdir().unwrap();
        let old = lifeos(t.path(), "t-");
        let a = app(t.path().join("app.everpane.test").join("data"), "t-");
        a.call("create", &json!({"kind": "task", "title": "Stays"})).unwrap();
        let open = Connection::open(old.join(DB)).unwrap();
        open.query_row("SELECT count(*) FROM record", [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(a.call("earlier.bring", &json!({})).unwrap_err().code, "running");
        assert_eq!(a.call("list", &json!({"kind": "task"})).unwrap()["rows"][0]["title"], "Stays");
        drop(open);
        // Damaged data is refused as well.
        std::fs::write(old.join(DB), vec![7u8; 9000]).unwrap();
        let _ = std::fs::remove_file(old.join(WAL));
        assert!(a.call("earlier.bring", &json!({})).is_err());
        assert_eq!(a.call("list", &json!({"kind": "task"})).unwrap()["total"], 1);
        assert!(!a.running("backup"));
    }

    #[test]
    fn nothing_is_offered_where_lifeos_never_was() {
        let t = tempfile::tempdir().unwrap();
        let a = app(t.path().join("app.everpane.test").join("data"), "t-");
        assert_eq!(a.call("earlier.look", &json!({})).unwrap(), Value::Null);
        assert_eq!(a.call("earlier.bring", &json!({})).unwrap_err().code, "not_found");
        // A test folder with any other name leads nowhere.
        std::fs::create_dir_all(t.path().join("app.lifeos.other/data")).unwrap();
        std::fs::write(t.path().join("app.lifeos.other/data").join(DB), "x").unwrap();
        assert_eq!(a.call("earlier.look", &json!({})).unwrap(), Value::Null);
    }
}
