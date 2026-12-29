//! Copies what Everpane needs from Gmail, one bounded page at a time.
//! A stopped sync continues where it was. Later syncs only ask for changes.

use super::{parse_message, percent, Gmail, Message};
use crate::{dates, db::{new_id, now_ms}, email::signals, Error, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

const PAGE: usize = 100;
const WORKERS: usize = 6;

#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Debug)]
#[serde(default)]
pub struct Scope {
    pub since: Option<String>,
    pub labels: Vec<String>,
    pub include_spam_trash: bool,
    pub keep_text: bool,
}

#[derive(Serialize, Clone, Default, Debug)]
pub struct Progress {
    pub phase: &'static str,
    pub seen: i64,
    pub added: i64,
    pub failed: i64,
    /// Gmail's own estimate. It can be off, so it is always shown as "about".
    pub estimate: Option<i64>,
    pub resumed: bool,
}

pub struct Job<'a> {
    pub gmail: &'a Gmail,
    pub account: &'a str,
    pub me: &'a str,
    pub scope: &'a Scope,
    pub cancel: &'a AtomicBool,
    pub report: &'a mut dyn FnMut(&Progress),
}

pub fn labels(g: &Gmail) -> Result<Vec<Value>> {
    let v = g.get("/labels", &AtomicBool::new(false))?;
    Ok(v["labels"].as_array().cloned().unwrap_or_default().into_iter().map(|l| json!({"id": l["id"], "name": l["name"], "type": l["type"]})).collect())
}

/// Reads message text straight from Gmail, for conversations whose text is not kept.
pub fn thread_text(g: &Gmail, thread: &str) -> Result<HashMap<String, String>> {
    let v = g.get(&format!("/threads/{}?format=full", percent(thread)), &AtomicBool::new(false))?;
    Ok(v["messages"].as_array().into_iter().flatten().filter_map(|m| parse_message(m).ok()).map(|m| (m.id, m.text)).collect())
}

/// Syncs new mail, then analyses it. Starts or continues the first full sync if needed.
pub fn run(conn: &mut Connection, job: &mut Job) -> Result<Progress> {
    let cursor: Option<String> = conn.query_row("SELECT history_id FROM sync_cursor WHERE account_id=? AND full_sync_done=1", [job.account], |r| r.get(0)).optional()?;
    let scope_now = serde_json::to_string(job.scope)?;
    let last_scope: Option<String> = conn.query_row("SELECT scope_json FROM sync_run WHERE account_id=? AND kind='full' AND status='succeeded' ORDER BY started_at DESC LIMIT 1", [job.account], |r| r.get(0)).optional()?;
    let result = match cursor {
        Some(h) if last_scope.as_deref() == Some(&scope_now) => match incremental(conn, job, &h) {
            Err(e) if e.code == "not_found" => full(conn, job), // Gmail keeps changes for a limited time
            r => r,
        },
        _ => full(conn, job),
    };
    // Whatever arrived is analysed, also after an interruption.
    let mut p = result.as_ref().map(Clone::clone).unwrap_or_default();
    p.phase = "analyzing";
    (job.report)(&p);
    crate::email::analyze_pending(conn, dates::today(), |_| true)?;
    let mut p = result?;
    p.phase = "done";
    (job.report)(&p);
    Ok(p)
}

fn full(conn: &mut Connection, job: &mut Job) -> Result<Progress> {
    let scope = serde_json::to_string(job.scope)?;
    let old = conn.query_row("SELECT id,label_index,page_token,start_history_id,estimate_total,seen,added,failed FROM sync_run WHERE account_id=? AND kind='full' AND status IN ('running','interrupted') AND scope_json=? ORDER BY started_at DESC LIMIT 1",
        params![job.account, scope], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, String>(3)?, Progress { phase: "messages", estimate: r.get(4)?, seen: r.get(5)?, added: r.get(6)?, failed: r.get(7)?, resumed: true }))).optional()?;
    let (run, mut label_index, mut page, start_history, mut p) = match old {
        Some(o) => o,
        None => {
            let prof = job.gmail.get("/profile", job.cancel)?;
            let h = prof["historyId"].as_str().map(String::from).or(prof["historyId"].as_i64().map(|n| n.to_string())).ok_or_else(|| Error::new("gmail", "Gmail did not say where to start."))?;
            let whole = job.scope.since.is_none() && job.scope.labels.is_empty();
            let p = Progress { phase: "messages", estimate: whole.then(|| prof["messagesTotal"].as_i64()).flatten(), ..Default::default() };
            let id = new_id();
            conn.execute("UPDATE sync_run SET status='cancelled', finished_at=? WHERE account_id=? AND status IN ('running','interrupted')", params![now_ms(), job.account])?;
            conn.execute("INSERT INTO sync_run(id,account_id,kind,scope_json,status,start_history_id,estimate_total,started_at,updated_at) VALUES(?,?,'full',?,'running',?,?,?,?)", params![id, job.account, scope, h, p.estimate, now_ms(), now_ms()])?;
            (id, 0, None, h, p)
        }
    };
    (job.report)(&p);
    let query = job.scope.since.as_ref().map(|d| format!("&q={}", percent(&format!("after:{}", d.replace('-', "/"))))).unwrap_or_default();
    let targets: Vec<Option<&String>> = if job.scope.labels.is_empty() { vec![None] } else { job.scope.labels.iter().map(Some).collect() };
    let outcome = (|| -> Result<()> {
        while let Some(label) = targets.get(label_index as usize) {
            let list = |page: &Option<String>| job.gmail.get(&format!("/messages?maxResults={PAGE}&includeSpamTrash={}{query}{}{}", job.scope.include_spam_trash,
                label.map(|l| format!("&labelIds={}", percent(l))).unwrap_or_default(), page.as_ref().map(|t| format!("&pageToken={}", percent(t))).unwrap_or_default()), job.cancel);
            let v = match list(&page) {
                // A saved page marker can expire. Start this label again; stored mail is skipped.
                Err(e) if e.code == "gmail" && page.is_some() => { page = None; p.seen = 0; list(&None)? }
                r => r?,
            };
            if p.estimate.is_none() { p.estimate = v["resultSizeEstimate"].as_i64(); }
            let ids: Vec<String> = v["messages"].as_array().into_iter().flatten().filter_map(|m| m["id"].as_str().map(String::from)).collect();
            page = v["nextPageToken"].as_str().map(String::from);
            fetch_and_store(conn, job, &ids, &mut p)?;
            if page.is_none() { label_index += 1; }
            conn.execute("UPDATE sync_run SET label_index=?,page_token=?,seen=?,added=?,failed=?,updated_at=? WHERE id=?", params![label_index, page, p.seen, p.added, p.failed, now_ms(), run])?;
            (job.report)(&p);
        }
        Ok(())
    })();
    finish(conn, &run, &p, &outcome)?;
    outcome?;
    save_cursor(conn, job.account, &start_history)?;
    // Catch what arrived while the long first sync was running.
    match incremental(conn, job, &start_history) { Ok(n) => { p.added += n.added; Ok(p) } Err(e) if e.code == "not_found" => Ok(p), Err(e) => Err(e) }
}

fn finish(conn: &Connection, run: &str, p: &Progress, r: &Result<()>) -> Result<()> {
    let (status, err) = match r { Ok(()) => ("succeeded", None), Err(e) if matches!(e.code, "scope" | "client") => ("failed", Some(e.message.clone())), Err(e) => ("interrupted", Some(e.message.clone())) };
    conn.execute("UPDATE sync_run SET status=?,last_error=?,finished_at=?,updated_at=?,added=?,failed=?,seen=? WHERE id=?", params![status, err, now_ms(), now_ms(), p.added, p.failed, p.seen, run])?;
    Ok(())
}
fn save_cursor(conn: &Connection, account: &str, history: &str) -> Result<()> {
    conn.execute("INSERT INTO sync_cursor(account_id,history_id,full_sync_done,last_success_at) VALUES(?,?,1,?) ON CONFLICT(account_id) DO UPDATE SET history_id=excluded.history_id, full_sync_done=1, last_success_at=excluded.last_success_at", params![account, history, now_ms()])?;
    Ok(())
}

fn incremental(conn: &mut Connection, job: &mut Job, start: &str) -> Result<Progress> {
    let mut p = Progress { phase: "messages", ..Default::default() };
    let run = new_id();
    conn.execute("INSERT INTO sync_run(id,account_id,kind,scope_json,status,start_history_id,started_at,updated_at) VALUES(?,?,'incremental','{}','running',?,?,?)", params![run, job.account, start, now_ms(), now_ms()])?;
    let mut newest = start.to_string();
    let outcome = (|| -> Result<()> {
        let mut page: Option<String> = None;
        loop {
            let v = job.gmail.get(&format!("/history?startHistoryId={}&maxResults=500{}", percent(start), page.as_ref().map(|t| format!("&pageToken={}", percent(t))).unwrap_or_default()), job.cancel)?;
            if let Some(h) = v["historyId"].as_str().map(String::from).or(v["historyId"].as_i64().map(|n| n.to_string())) { newest = h; }
            let (mut add, mut gone, mut seen) = (vec![], vec![], HashSet::new());
            for h in v["history"].as_array().into_iter().flatten() {
                for (kind, list) in [("add", "messagesAdded"), ("gone", "messagesDeleted"), ("label", "labelsAdded"), ("label", "labelsRemoved")] {
                    for x in h[list].as_array().into_iter().flatten() {
                        let Some(id) = x["message"]["id"].as_str() else { continue };
                        let labels: Vec<String> = x["message"]["labelIds"].as_array().into_iter().flatten().filter_map(|l| l.as_str().map(String::from)).collect();
                        let wanted = in_scope(job.scope, &labels);
                        match kind {
                            "gone" => gone.push(id.to_string()),
                            _ if !wanted => { if hidden(job.scope, &labels) { gone.push(id.to_string()); } }
                            _ => if seen.insert(id.to_string()) { add.push(id.to_string()); }
                        }
                    }
                }
            }
            for chunk in add.chunks(PAGE) { fetch_and_store(conn, job, chunk, &mut p)?; }
            remove(conn, &gone)?;
            page = v["nextPageToken"].as_str().map(String::from);
            (job.report)(&p);
            if page.is_none() { return Ok(()); }
        }
    })();
    finish(conn, &run, &p, &outcome)?;
    outcome?;
    save_cursor(conn, job.account, &newest)?;
    // Keep the log short.
    conn.execute("DELETE FROM sync_run WHERE account_id=?1 AND kind='incremental' AND id NOT IN (SELECT id FROM sync_run WHERE account_id=?1 ORDER BY started_at DESC LIMIT 50)", [job.account])?;
    Ok(p)
}

fn hidden(s: &Scope, labels: &[String]) -> bool { !s.include_spam_trash && labels.iter().any(|l| l == "SPAM" || l == "TRASH") }
fn in_scope(s: &Scope, labels: &[String]) -> bool {
    !hidden(s, labels) && !labels.iter().any(|l| l == "DRAFT" || l == "CHAT") && (s.labels.is_empty() || labels.iter().any(|l| s.labels.contains(l)))
}

fn remove(conn: &mut Connection, ids: &[String]) -> Result<()> {
    let tx = conn.transaction()?;
    for id in ids {
        let t: Option<String> = tx.query_row("SELECT thread_id FROM email_message WHERE id=?", [id], |r| r.get(0)).optional()?;
        let Some(t) = t else { continue };
        tx.execute("DELETE FROM email_message WHERE id=?", [id])?;
        tx.execute("UPDATE email_thread SET needs_analysis=1 WHERE id=?", [&t])?;
        let left: i64 = tx.query_row("SELECT count(*) FROM email_message WHERE thread_id=?", [&t], |r| r.get(0))?;
        if left == 0 {
            tx.execute("DELETE FROM search_doc WHERE entity_kind='email_thread' AND entity_id=?", [&t])?;
            tx.execute("DELETE FROM email_thread WHERE id=?", [&t])?;
        }
    }
    tx.commit()?;
    Ok(())
}

/// Downloads one page in parallel, then writes it in a single transaction.
fn fetch_and_store(conn: &mut Connection, job: &mut Job, ids: &[String], p: &mut Progress) -> Result<()> {
    let mut missing = vec![];
    for id in ids {
        if !conn.query_row("SELECT EXISTS(SELECT 1 FROM email_message WHERE id=?)", [id], |r| r.get::<_, bool>(0))? { missing.push(id); }
    }
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Message>> = Mutex::new(vec![]);
    let failed = AtomicUsize::new(0);
    let fatal: Mutex<Option<Error>> = Mutex::new(None);
    let (gmail, cancel) = (job.gmail, job.cancel);
    std::thread::scope(|s| {
        for _ in 0..WORKERS.min(missing.len()) {
            s.spawn(|| while let Some(id) = missing.get(next.fetch_add(1, Ordering::Relaxed)) {
                if fatal.lock().unwrap().is_some() { return; }
                match gmail.get(&format!("/messages/{}?format=full", percent(id)), cancel).and_then(|v| parse_message(&v)) {
                    Ok(m) => done.lock().unwrap().push(m),
                    // One odd message must not stop the rest; it is counted and shown.
                    Err(e) if matches!(e.code, "not_found" | "gmail") => { failed.fetch_add(1, Ordering::Relaxed); }
                    Err(e) => { fatal.lock().unwrap().get_or_insert(e); return; }
                }
            });
        }
    });
    let tx = conn.transaction()?;
    let mut added = 0;
    for m in done.into_inner().unwrap() {
        if in_scope(job.scope, &m.labels) && store(&tx, job, &m)? { added += 1; }
    }
    tx.commit()?;
    p.added += added;
    p.failed += failed.into_inner() as i64;
    if let Some(e) = fatal.into_inner().unwrap() { return Err(e); }
    p.seen += ids.len() as i64;
    Ok(())
}

fn store(conn: &Connection, job: &Job, m: &Message) -> Result<bool> {
    let from_me = m.from_email == job.me || m.labels.iter().any(|l| l == "SENT");
    let bulk = !from_me && (m.is_bulk || m.labels.iter().any(|l| matches!(l.as_str(), "CATEGORY_PROMOTIONS" | "CATEGORY_SOCIAL" | "CATEGORY_FORUMS")));
    let s = signals::extract(&m.subject, &m.text, dates::ms_to_local_date(m.sent_at));
    conn.execute("INSERT INTO email_thread(id,account_id,subject,last_message_at) VALUES(?,?,?,?) ON CONFLICT(id) DO UPDATE SET last_message_at=max(last_message_at,excluded.last_message_at), needs_analysis=1", params![m.thread_id, job.account, m.subject, m.sent_at])?;
    let n = conn.execute("INSERT OR IGNORE INTO email_message(id,thread_id,from_name,from_email,to_json,sent_at,labels_json,from_me,is_bulk,attachments_json,signals_json,body_text) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)",
        params![m.id, m.thread_id, m.from_name, m.from_email, serde_json::to_string(&m.to)?, m.sent_at, serde_json::to_string(&m.labels)?, from_me, bulk, serde_json::to_string(&m.attachments)?, serde_json::to_string(&s)?, job.scope.keep_text.then_some(&m.text)])?;
    Ok(n > 0)
}

#[cfg(test)]
mod tests {
    use super::super::{fake::Fake, Client, Tokens};
    use super::*;

    struct Rig { _dir: tempfile::TempDir, conn: Connection, fake: Fake, gmail: Gmail }
    fn rig() -> Rig {
        let dir = tempfile::tempdir().unwrap();
        let conn = crate::db::open(&dir.path().join("t.db")).unwrap();
        conn.execute("INSERT INTO integration_account(id,provider,account_label,status) VALUES('a','google','me@example.com','connected')", []).unwrap();
        let fake = Fake::start();
        let gmail = Gmail::new(fake.endpoints(), Client { id: "x.apps.googleusercontent.com".into(), secret: "s".into() }, Tokens { access: String::new(), refresh: "r".into() });
        Rig { _dir: dir, conn, fake, gmail }
    }
    fn sync(r: &mut Rig, scope: &Scope, cancel_after: Option<i64>) -> (Result<Progress>, Vec<Progress>) {
        let cancel = AtomicBool::new(false);
        let mut log = vec![];
        let mut report = |p: &Progress| { log.push(p.clone()); if cancel_after.is_some_and(|n| p.seen >= n) { cancel.store(true, Ordering::Relaxed); } };
        let out = run(&mut r.conn, &mut Job { gmail: &r.gmail, account: "a", me: "me@example.com", scope, cancel: &cancel, report: &mut report });
        (out, log)
    }
    fn count(r: &Rig, sql: &str) -> i64 { r.conn.query_row(sql, [], |x| x.get(0)).unwrap() }

    #[test]
    fn whole_mailbox_stops_resumes_and_then_updates() {
        let mut r = rig();
        r.fake.fill(450);
        let total = r.fake.visible() as i64;
        let (out, _) = sync(&mut r, &Scope::default(), Some(200));
        assert_eq!(out.unwrap_err().code, "cancelled");
        let part = count(&r, "SELECT count(*) FROM email_message");
        assert!(part >= 180 && part < total, "{part}"); // drafts are listed but not kept
        assert_eq!(crate::email::overview(&r.conn).unwrap()["totals"]["not_analyzed"], 0);

        r.fake.slow_down(5);
        let (out, log) = sync(&mut r, &Scope::default(), None);
        assert!(out.unwrap().resumed && log.last().unwrap().phase == "done");
        assert_eq!(count(&r, "SELECT count(*) FROM email_message"), total);
        assert_eq!(count(&r, "SELECT count(*) FROM email_message WHERE labels_json LIKE '%SPAM%' OR labels_json LIKE '%TRASH%' OR labels_json LIKE '%DRAFT%'"), 0);
        assert_eq!(count(&r, "SELECT count(*) FROM email_message WHERE body_text IS NOT NULL"), 0, "text is not kept unless chosen");

        // Only changes are requested from now on.
        let before = r.fake.requests();
        assert_eq!(sync(&mut r, &Scope::default(), None).0.unwrap().added, 0);
        assert!(r.fake.requests() - before <= 2);
        let id = r.fake.receive("Prof. Kim <kim@univ.example.edu>", "Your documents", "Could you please send your transcript by 20 January 2027?", 0, &[]);
        r.fake.expire_token();
        assert_eq!(sync(&mut r, &Scope::default(), None).0.unwrap().added, 1);
        assert_eq!(count(&r, "SELECT count(*) FROM email_suggestion WHERE kind='document' AND title='Send transcript to Prof. Kim' AND status='pending'"), 1);
        r.fake.trash(&id);
        sync(&mut r, &Scope::default(), None).0.unwrap();
        assert_eq!(count(&r, "SELECT count(*) FROM email_suggestion WHERE title='Send transcript to Prof. Kim'"), 0);

        // Gmail forgot the old marker: Everpane lists again without downloading again.
        r.fake.forget_history();
        r.fake.receive("Bo <bo@example.com>", "Hi", "Hello there.", 0, &[]);
        assert_eq!(sync(&mut r, &Scope::default(), None).0.unwrap().added, 1);
    }

    #[test]
    fn scope_limits_what_is_read() {
        let mut r = rig();
        r.fake.receive("A <a@example.com>", "Old", "Old mail", 400, &[]);
        r.fake.receive("A <a@example.com>", "New", "New mail", 2, &["Label_1"]);
        r.fake.receive("A <a@example.com>", "Plain", "New mail", 3, &[]);
        let since = Scope { since: Some(dates::ms_to_local_date(now_ms() - 30 * 86_400_000).to_string()), ..Default::default() };
        assert_eq!(sync(&mut r, &since, None).0.unwrap().added, 2);
        let mut r2 = rig();
        r2.fake.receive("A <a@example.com>", "New", "New mail", 2, &["Label_1"]);
        r2.fake.receive("A <a@example.com>", "Plain", "New mail", 3, &[]);
        let only = Scope { labels: vec!["Label_1".into()], keep_text: true, ..Default::default() };
        assert_eq!(sync(&mut r2, &only, None).0.unwrap().added, 1);
        assert_eq!(count(&r2, "SELECT count(*) FROM email_message WHERE body_text IS NOT NULL"), 1);
        r2.fake.receive("A <a@example.com>", "Outside", "x", 0, &[]);
        assert_eq!(sync(&mut r2, &only, None).0.unwrap().added, 0);
        assert_eq!(labels(&r2.gmail).unwrap().len(), 4);
        crate::email::drop_message_text(&r2.conn).unwrap();
        assert_eq!(count(&r2, "SELECT count(*) FROM email_message WHERE body_text IS NOT NULL"), 0);
    }

    #[test]
    fn a_revoked_sign_in_is_reported() {
        let mut r = rig();
        r.fake.fill(3);
        r.fake.revoke_all();
        assert_eq!(sync(&mut r, &Scope::default(), None).0.unwrap_err().code, "expired");
    }
}
