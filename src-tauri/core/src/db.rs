//! Opening, migrating, seeding, backing up and restoring the database.

use crate::{Error, Result};
use rusqlite::{backup::Backup, params, Connection, OpenFlags};
use std::path::{Path, PathBuf};
use std::time::Duration;

const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_core.sql"),
    include_str!("../migrations/0002_email.sql"),
    include_str!("../migrations/0003_documents.sql"),
];

/// The name of the database in the data folder and in backups.
pub const FILE: &str = "everpane.db";

pub fn schema_version() -> i64 {
    MIGRATIONS.len() as i64
}

pub fn now_ms() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

pub fn new_id() -> String {
    uuid::Uuid::now_v7().to_string()
}

fn configure(conn: &Connection) -> Result<()> {
    conn.busy_timeout(Duration::from_secs(10))?;
    conn.execute_batch(
        "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA foreign_keys=ON;
         PRAGMA cache_size=-4000; PRAGMA temp_store=MEMORY; PRAGMA journal_size_limit=16777216;",
    )?;
    Ok(())
}

/// Opens the database, creating or upgrading it. Before an upgrade a verified
/// copy is written next to it, so a failed upgrade never costs data.
pub fn open(path: &Path) -> Result<Connection> {
    if rusqlite::version_number() < 3_051_003 {
        return Err(Error::new("database", "This SQLite version has a known data-loss bug."));
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut conn = Connection::open(path)?;
    configure(&conn)?;
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version > schema_version() {
        return Err(Error::new("newer_database", "This data was created by a newer version of Everpane."));
    }
    if version > 0 && version < schema_version() {
        let copy = path.with_extension(format!("before-v{}.db", schema_version()));
        backup_to(&conn, &unique_path(&copy))?;
    }
    migrate(&mut conn, version)?;
    if version == 0 {
        seed(&mut conn)?;
    }
    Ok(conn)
}

fn migrate(conn: &mut Connection, version: i64) -> Result<()> {
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", i as i64 + 1)?;
        tx.commit()?;
    }
    Ok(())
}

/// A second connection to an existing database, for background work.
pub fn open_existing(path: &Path) -> Result<Connection> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    configure(&conn)?;
    Ok(conn)
}

/// Workflow stages, categories and currencies. These are settings, not sample data.
fn seed(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction()?;
    let pipelines: &[(&str, &str, &[(&str, &str)])] = &[
        ("application_academic", "Academic applications", &[
            ("Interested", "lead"), ("Researching", "lead"), ("Supervisor Identified", "lead"),
            ("Contacted", "preparing"), ("Awaiting Reply", "preparing"), ("Follow-up Due", "preparing"),
            ("Preparing Application", "preparing"), ("Submitted", "submitted"), ("Under Review", "submitted"),
            ("Interview", "interview"), ("Offer", "offer"), ("Accepted", "accepted"),
            ("Rejected", "rejected"), ("Withdrawn", "withdrawn"),
        ]),
        ("application_job", "Job applications", &[
            ("Saved", "lead"), ("Researching", "lead"), ("Preparing", "preparing"), ("Applied", "submitted"),
            ("Follow-up Due", "submitted"), ("Assessment", "interview"), ("Interview", "interview"),
            ("Offer", "offer"), ("Accepted", "accepted"), ("Rejected", "rejected"), ("Withdrawn", "withdrawn"),
        ]),
        ("project", "Projects", &[
            ("Planned", "preparing"), ("Active", "active"), ("On Hold", "paused"), ("Completed", "done"),
        ]),
        ("research", "Research", &[
            ("Idea", "active"), ("Literature Review", "active"), ("Research Design", "active"),
            ("Implementation", "active"), ("Experiments", "active"), ("Analysis", "active"),
            ("Writing", "active"), ("Submission", "active"), ("Revision", "active"), ("Published", "done"),
        ]),
    ];
    for (applies, name, stages) in pipelines {
        let id = new_id();
        tx.execute("INSERT INTO pipeline(id,applies_to,name,is_default) VALUES(?,?,?,1)", params![id, applies, name])?;
        for (pos, (stage, category)) in stages.iter().enumerate() {
            tx.execute(
                "INSERT INTO pipeline_stage(id,pipeline_id,name,position,category) VALUES(?,?,?,?,?)",
                params![new_id(), id, stage, pos as i64, category],
            )?;
        }
    }
    for name in [
        "Food", "Transport", "Accommodation", "Shopping", "Education", "Software & Subscriptions", "Travel",
        "Bills", "Health", "Application Fees", "Conference & Research", "Other",
    ] {
        tx.execute("INSERT INTO expense_category(id,name) VALUES(?,?)", params![new_id(), name])?;
    }
    for (code, name, digits) in [
        ("USD", "US dollar", 2), ("EUR", "Euro", 2), ("GBP", "British pound", 2), ("JPY", "Japanese yen", 0),
        ("INR", "Indian rupee", 2), ("BDT", "Bangladeshi taka", 2), ("AUD", "Australian dollar", 2),
        ("CAD", "Canadian dollar", 2), ("CHF", "Swiss franc", 2), ("CNY", "Chinese yuan", 2),
        ("SGD", "Singapore dollar", 2), ("HKD", "Hong Kong dollar", 2), ("KRW", "South Korean won", 0),
        ("SEK", "Swedish krona", 2), ("NOK", "Norwegian krone", 2), ("DKK", "Danish krone", 2),
        ("PLN", "Polish zloty", 2), ("CZK", "Czech koruna", 2), ("AED", "UAE dirham", 2),
        ("SAR", "Saudi riyal", 2), ("KWD", "Kuwaiti dinar", 3), ("BHD", "Bahraini dinar", 3),
        ("PKR", "Pakistani rupee", 2), ("LKR", "Sri Lankan rupee", 2), ("NPR", "Nepalese rupee", 2),
        ("MYR", "Malaysian ringgit", 2), ("THB", "Thai baht", 2), ("IDR", "Indonesian rupiah", 2),
        ("NZD", "New Zealand dollar", 2), ("ZAR", "South African rand", 2), ("TRY", "Turkish lira", 2),
        ("BRL", "Brazilian real", 2),
    ] {
        tx.execute("INSERT INTO currency(code,name,minor_digits) VALUES(?,?,?)", params![code, name, digits])?;
    }
    tx.execute("INSERT INTO calendar(id,name,direction) VALUES(?,'Everpane','local')", params![new_id()])?;
    tx.commit()?;
    Ok(())
}

pub fn unique_path(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let stem = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (2..)
        .map(|n| path.with_file_name(format!("{stem} ({n}){ext}")))
        .find(|p| !p.exists())
        .expect("a free file name always exists")
}

/// Writes a consistent copy while the app is running, verifies it, then gives
/// it its final name. Returns size and checksum.
pub fn backup_to(conn: &Connection, dest: &Path) -> Result<(u64, String)> {
    if dest.exists() {
        return Err(Error::invalid("A backup with this name already exists."));
    }
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let part = dest.with_extension("part");
    let _ = std::fs::remove_file(&part);
    let run = || -> Result<()> {
        let mut copy = Connection::open(&part)?;
        Backup::new(conn, &mut copy)?.run_to_completion(500, Duration::ZERO, None)?;
        copy.pragma_update(None, "journal_mode", "DELETE")?;
        check(&copy)
    };
    if let Err(e) = run() {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    std::fs::rename(&part, dest)?;
    Ok((std::fs::metadata(dest)?.len(), file_hash(dest)?))
}

fn check(conn: &Connection) -> Result<()> {
    let state: String = conn.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    if state != "ok" {
        return Err(Error::new("corrupt", format!("The integrity check failed: {state}")));
    }
    Ok(())
}

pub fn file_hash(path: &Path) -> Result<String> {
    let mut hasher = blake3::Hasher::new();
    std::io::copy(&mut std::fs::File::open(path)?, &mut hasher)?;
    Ok(hasher.finalize().to_hex().to_string())
}

#[derive(serde::Serialize)]
pub struct BackupInfo {
    pub schema_version: i64,
    pub counts: Vec<(String, i64)>,
    pub newest_change: Option<i64>,
}

/// Checks a backup and says what it contains, without changing anything.
pub fn inspect_backup(path: &Path) -> Result<BackupInfo> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    check(&conn).map_err(|_| Error::new("corrupt", "This file is not a valid Everpane backup."))?;
    let schema_version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if schema_version == 0 || schema_version > self::schema_version() {
        return Err(Error::new("corrupt", "This backup was made by a different version of Everpane."));
    }
    let mut stmt = conn.prepare("SELECT kind, count(*) FROM record WHERE deleted_at IS NULL GROUP BY kind ORDER BY 2 DESC")?;
    let counts = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    let newest_change = conn.query_row("SELECT max(updated_at) FROM record", [], |r| r.get(0))?;
    Ok(BackupInfo { schema_version, counts, newest_change })
}

/// Replaces the live contents with a backup. The caller saves the current data first.
pub fn restore_from(conn: &mut Connection, backup: &Path) -> Result<()> {
    let info = inspect_backup(backup)?;
    let source = Connection::open_with_flags(backup, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    Backup::new(&source, conn)?.run_to_completion(500, Duration::ZERO, None)?;
    configure(conn)?;
    // A backup from an older version is brought up to date at once.
    migrate(conn, info.schema_version)?;
    check(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_reopens_and_seeds_once() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.db");
        drop(open(&p).unwrap());
        let c = open(&p).unwrap();
        let n: i64 = c.query_row("SELECT count(*) FROM pipeline", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 4);
        assert_eq!(c.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).unwrap(), schema_version());
    }

    #[test]
    fn upgrades_an_older_database_and_keeps_a_copy() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.db");
        {
            let c = Connection::open(&p).unwrap();
            c.execute_batch(MIGRATIONS[0]).unwrap();
            c.pragma_update(None, "user_version", 1).unwrap();
            c.execute("INSERT INTO record(id,kind,title,created_at,updated_at) VALUES('x','note','Keep me',1,1)", []).unwrap();
        }
        let old = dir.path().join("old.everpanebackup");
        std::fs::copy(&p, &old).unwrap();
        let mut other = open(&dir.path().join("b.db")).unwrap();
        restore_from(&mut other, &old).unwrap();
        assert_eq!(other.query_row("SELECT count(*) FROM email_thread", [], |r| r.get::<_, i64>(0)).unwrap(), 0, "an older backup works at once");
        let c = open(&p).unwrap();
        assert_eq!(c.query_row("SELECT title FROM record WHERE id='x'", [], |r| r.get::<_, String>(0)).unwrap(), "Keep me");
        c.execute("SELECT 1 FROM email_thread", []).ok();
        assert!(std::fs::read_dir(dir.path()).unwrap().any(|f| f.unwrap().file_name().to_string_lossy().contains("before-v3")));
    }

    #[test]
    fn backup_restores_exactly_and_rejects_damage() {
        let dir = tempfile::tempdir().unwrap();
        let mut c = open(&dir.path().join("a.db")).unwrap();
        c.execute("INSERT INTO record(id,kind,title,created_at,updated_at) VALUES('x','note','Before',1,1)", []).unwrap();
        let b = dir.path().join("copy.everpanebackup");
        backup_to(&c, &b).unwrap();
        assert!(backup_to(&c, &b).is_err(), "never overwrites a backup");
        c.execute("DELETE FROM record", []).unwrap();
        restore_from(&mut c, &b).unwrap();
        assert_eq!(c.query_row("SELECT title FROM record", [], |r| r.get::<_, String>(0)).unwrap(), "Before");
        let bad = dir.path().join("bad.everpanebackup");
        std::fs::write(&bad, b"not a database at all, just text").unwrap();
        assert!(restore_from(&mut c, &bad).is_err());
        assert_eq!(c.query_row("SELECT count(*) FROM record", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
    }
}
