//! The one entry point the interface uses. The desktop window and the test
//! server both call `App::call`, so tests exercise the real application.

use crate::{ai, backup, dates, db, docs, email, entity, files, shrink, gmail::{self, sync, Client, Endpoints, Gmail, SignIn, Tokens}, image, secrets, services, Error, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::de::DeserializeOwned;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

type Emit = Box<dyn Fn(&str, Value) + Send + Sync>;
type Open = Box<dyn Fn(&str, OpenAs) -> Result<()> + Send + Sync>;

/// What Everpane asks Windows to open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OpenAs {
    /// A web address, in the browser.
    Web,
    /// A file or folder, shown in Explorer.
    Reveal,
    /// A document, in the program Windows has for it.
    File,
}

pub struct App {
    pub dir: PathBuf,
    db: Mutex<Connection>,
    emit: Emit,
    pub(crate) open: Open,
    endpoints: Endpoints,
    /// Separates test sign-ins from real ones in Credential Manager.
    vault: String,
    jobs: Mutex<HashMap<&'static str, Arc<AtomicBool>>>,
    paused: AtomicBool,
    result: Mutex<Option<(PathBuf, Vec<u8>, &'static str)>>,
    wake: (Mutex<bool>, Condvar),
    pub ai: Arc<ai::Engine>,
}

fn arg<T: DeserializeOwned>(a: &Value, k: &str) -> Result<T> {
    serde_json::from_value(a.get(k).cloned().unwrap_or(Value::Null)).map_err(|_| Error::invalid(format!("Missing or wrong value: {k}.")))
}
fn fields(a: &Value) -> Map<String, Value> { a["fields"].as_object().cloned().unwrap_or_default() }

/// A fault inside a library ends this one step with a message. Without this, the
/// job's thread would stop silently and the screen would show "running" for ever.
pub(crate) fn guarded<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| Err(Error::new("internal", "This could not be processed because of an internal error.")))
}

pub(crate) struct JobGuard<'a>(&'a App, &'static str);
impl Drop for JobGuard<'_> {
    fn drop(&mut self) { self.0.jobs.lock().unwrap_or_else(|p| p.into_inner()).remove(self.1); }
}

impl App {
    pub fn open(dir: PathBuf, vault: &str, endpoints: Endpoints, emit: Emit, open: Open) -> Result<App> {
        let conn = db::open(&dir.join(db::FILE))?;
        // Trouble here must not keep Everpane from starting. It is tried again next time.
        let _ = backup::recover(&conn, &dir);
        Ok(App { dir, db: Mutex::new(conn), emit, open, endpoints, vault: vault.into(), jobs: Default::default(), paused: AtomicBool::new(false), result: Mutex::new(None), wake: Default::default(), ai: Default::default() })
    }
    pub(crate) fn tell(&self, name: &str, v: Value) { (self.emit)(name, v); }
    pub(crate) fn conn(&self) -> MutexGuard<'_, Connection> { self.db.lock().unwrap_or_else(|p| p.into_inner()) }
    pub fn setting(&self, key: &str) -> Value { services::setting(&self.conn(), key).unwrap_or(Value::Null) }
    pub fn has_reminders(&self) -> bool { services::next_due(&self.conn(), db::now_ms()).ok().flatten().is_some() }

    pub(crate) fn start_job(&self, name: &'static str) -> Result<(Arc<AtomicBool>, JobGuard<'_>)> {
        let mut j = self.jobs.lock().unwrap_or_else(|p| p.into_inner());
        if j.contains_key(name) { return Err(Error::new("busy", "This is already running.")); }
        let flag = Arc::new(AtomicBool::new(false));
        j.insert(name, flag.clone());
        Ok((flag, JobGuard(self, name)))
    }
    pub(crate) fn job_count(&self) -> usize { self.jobs.lock().unwrap_or_else(|p| p.into_inner()).len() }
    pub(crate) fn running(&self, name: &str) -> bool { self.jobs.lock().unwrap_or_else(|p| p.into_inner()).contains_key(name) }
    pub(crate) fn cancel(&self, name: &str) { if let Some(f) = self.jobs.lock().unwrap_or_else(|p| p.into_inner()).get(name) { f.store(true, Ordering::Relaxed); } }
    pub fn stop_all(&self) { for f in self.jobs.lock().unwrap_or_else(|p| p.into_inner()).values() { f.store(true, Ordering::Relaxed); } self.ai.stop(); }

    // ---- reminders: sleeps until something is due ------------------------

    pub fn run_scheduler(&self) {
        loop {
            let (fired, next) = {
                let mut c = self.conn();
                (services::fire_due(&mut c, db::now_ms()).unwrap_or_default(), services::next_due(&c, db::now_ms()).ok().flatten())
            };
            for f in services::together(fired) { (self.emit)("reminder", f); }
            // Sleep and clock changes are not visible to a timer, so look again
            // every ten minutes at most, and only while something is planned.
            let wait = next.map(|n| Duration::from_millis((n - db::now_ms()).clamp(200, 600_000) as u64));
            let mut woken = self.wake.0.lock().unwrap_or_else(|p| p.into_inner());
            while !*woken {
                match wait {
                    Some(d) => { let (g, _) = self.wake.1.wait_timeout(woken, d).unwrap_or_else(|p| p.into_inner()); woken = g; break; }
                    None => woken = self.wake.1.wait(woken).unwrap_or_else(|p| p.into_inner()),
                }
            }
            *woken = false;
        }
    }
    fn reschedule(&self) { *self.wake.0.lock().unwrap_or_else(|p| p.into_inner()) = true; self.wake.1.notify_all(); }

    /// Once a day: a weekly silence or a passed meeting changes suggestions.
    pub fn daily(&self) -> Result<()> {
        let today = dates::today().to_string();
        if self.setting("email.reviewed_on") == json!(today) { return Ok(()); }
        let mut c = db::open_existing(&self.dir.join(db::FILE))?;
        email::mark_recent_for_review(&c)?;
        email::analyze_pending(&mut c, dates::today(), |_| true)?;
        services::set_setting(&c, "email.reviewed_on", &json!(today))
    }

    // ---- Gmail -----------------------------------------------------------

    pub(crate) fn key(&self, k: &str) -> String { format!("{}{k}", self.vault) }
    pub(crate) fn client(&self) -> Result<Option<Client>> { Ok(secrets::get(&self.key("google-client"))?.and_then(|s| serde_json::from_str(&s).ok())) }
    pub(crate) fn account(&self) -> Result<Option<Value>> { Ok(entity::rows(&self.conn(), "SELECT id, account_label, status, settings_json, connected_at FROM integration_account WHERE provider='google' ORDER BY connected_at DESC LIMIT 1", [])?.pop()) }
    /// After the data was exchanged: the sign-in of another account must not be used for
    /// it, and an account without a sign-in is not connected.
    pub(crate) fn settle_sign_in(&self, before: Option<Value>) -> Result<()> {
        let label = |a: Option<Value>| a.map(|a| a["account_label"].clone());
        if label(self.account()?) != label(before) { secrets::delete(&self.key("google-refresh"))?; }
        if secrets::get(&self.key("google-refresh"))?.is_none() { self.conn().execute("UPDATE integration_account SET status='expired' WHERE status='connected'", [])?; }
        Ok(())
    }
    fn gmail(&self) -> Result<(Value, Gmail)> {
        let a = self.account()?.filter(|a| a["status"] == "connected" || a["status"] == "expired").ok_or_else(|| Error::new("not_connected", "Gmail is not connected."))?;
        let client = self.client()?.ok_or_else(|| Error::new("client", "The Google client ID is missing. Add it under Integrations."))?;
        let refresh = secrets::get(&self.key("google-refresh"))?.ok_or_else(|| Error::new("expired", "The saved sign-in is missing. Reconnect Gmail."))?;
        Ok((a, Gmail::new(self.endpoints.clone(), client, Tokens { access: String::new(), refresh })))
    }

    pub fn mail_status(&self) -> Result<Value> {
        let client = self.client()?;
        let a = self.account()?;
        let running = self.jobs.lock().unwrap_or_else(|p| p.into_inner()).contains_key("mail");
        let c = self.conn();
        let id = a.as_ref().and_then(|a| a["id"].as_str()).unwrap_or_default().to_string();
        let last = entity::rows(&c, "SELECT kind, status, seen, added, failed, estimate_total, started_at, finished_at, last_error FROM sync_run WHERE account_id=? ORDER BY started_at DESC LIMIT 1", [&id])?.pop();
        let cursor = entity::rows(&c, "SELECT last_success_at, full_sync_done FROM sync_cursor WHERE account_id=?", [&id])?.pop();
        // The client ID is not secret; only its beginning is shown to recognise it.
        Ok(json!({
            "has_client": client.is_some(), "client_hint": client.map(|c| email::signals::clip(&c.id, 16)),
            "account": a.as_ref().map(|a| json!({"email": a["account_label"], "status": a["status"], "connected_at": a["connected_at"], "scope": serde_json::from_str::<Value>(a["settings_json"].as_str().unwrap_or("{}")).unwrap_or_default()})),
            "running": running, "last_run": last, "last_success_at": cursor.as_ref().map(|c| c["last_success_at"].clone()), "full_sync_done": cursor.is_some_and(|c| c["full_sync_done"] == 1),
            "overview": email::overview(&c)?,
        }))
    }

    fn mail_connect(&self) -> Result<Value> {
        let client = self.client()?.ok_or_else(|| Error::new("client", "Add your Google client ID and secret first."))?;
        let (cancel, _g) = self.start_job("signin")?;
        let s = SignIn::start(&self.endpoints, &client)?;
        (self.open)(&s.url, OpenAs::Web)?;
        let t = s.finish(&self.endpoints, &client, &cancel, Duration::from_secs(300))?;
        let g = Gmail::new(self.endpoints.clone(), client, Tokens { access: t.access, refresh: t.refresh.clone() });
        let me = g.get("/profile", &cancel)?["emailAddress"].as_str().ok_or_else(|| Error::new("gmail", "Gmail did not tell the address."))?.to_lowercase();
        if let Some(old) = self.account()?.filter(|a| a["account_label"] != me.as_str()) {
            let has_mail: bool = self.conn().query_row("SELECT EXISTS(SELECT 1 FROM email_thread WHERE account_id=?)", [old["id"].as_str()], |r| r.get(0))?;
            if has_mail { return Err(Error::new("other_account", format!("Everpane still holds mail from {}. Clear that mail before connecting another account.", old["account_label"].as_str().unwrap_or("another account")))); }
            self.conn().execute("DELETE FROM integration_account WHERE id=?", [old["id"].as_str()])?;
        }
        secrets::set(&self.key("google-refresh"), &t.refresh)?;
        self.conn().execute("INSERT INTO integration_account(id,provider,account_label,scopes_json,status,credential_ref,connected_at) VALUES(?,'google',?,?,'connected','google-refresh',?)
            ON CONFLICT(provider,account_label) DO UPDATE SET status='connected', scopes_json=excluded.scopes_json, connected_at=excluded.connected_at", params![db::new_id(), me, json!([gmail::SCOPE]).to_string(), db::now_ms()])?;
        self.mail_status()
    }

    fn mail_disconnect(&self, clear: bool) -> Result<Value> {
        self.cancel("mail");
        for _ in 0..100 { if !self.jobs.lock().unwrap_or_else(|p| p.into_inner()).contains_key("mail") { break; } std::thread::sleep(Duration::from_millis(50)); }
        let mut revoked = true;
        if let Some(r) = secrets::get(&self.key("google-refresh"))? { revoked = gmail::revoke(&self.endpoints, &r).is_ok(); }
        // The local sign-in goes in every case, also when Google is unreachable.
        secrets::delete(&self.key("google-refresh"))?;
        if let Some(a) = self.account()? {
            let id = a["id"].as_str().unwrap_or_default();
            let mut c = self.conn();
            if clear { email::clear_all(&mut c, id)?; }
            c.execute("UPDATE integration_account SET status='disconnected' WHERE id=?", [id])?;
        }
        Ok(json!({"revoked": revoked}))
    }

    fn mail_sync(self: &Arc<Self>, scope: Option<sync::Scope>) -> Result<Value> {
        let (a, g) = self.gmail()?;
        let id = a["id"].as_str().unwrap_or_default().to_string();
        let me = a["account_label"].as_str().unwrap_or_default().to_string();
        let scope = match scope {
            Some(s) => {
                if let Some(d) = &s.since { dates::parse_date(d)?; }
                self.conn().execute("UPDATE integration_account SET settings_json=? WHERE id=?", params![serde_json::to_string(&s)?, id])?;
                s
            }
            None => serde_json::from_str(a["settings_json"].as_str().unwrap_or("{}")).unwrap_or_default(),
        };
        let app = self.clone();
        let (ready, started) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (cancel, _g) = match app.start_job("mail") { Ok(j) => { let _ = ready.send(Ok(())); j } Err(e) => { let _ = ready.send(Err(e)); return; } };
            let out = guarded(|| db::open_existing(&app.dir.join(db::FILE)).and_then(|mut c| {
                let mut last = std::time::Instant::now() - Duration::from_secs(1);
                let mut report = |p: &sync::Progress| if p.phase != "done" && (last.elapsed() > Duration::from_millis(250) || p.phase != "messages") { last = std::time::Instant::now(); (app.emit)("mail", json!(p)); };
                sync::run(&mut c, &mut sync::Job { gmail: &g, account: &id, me: &me, scope: &scope, cancel: &cancel, report: &mut report })
            }));
            let status = match &out { Ok(_) => Some("connected"), Err(e) if e.code == "expired" || e.code == "scope" => Some("expired"), _ => None };
            if let Some(s) = status { let _ = app.conn().execute("UPDATE integration_account SET status=? WHERE id=?", [s, &id]); }
            drop(_g);
            (app.emit)("mail", match out { Ok(p) => json!({"phase": "done", "seen": p.seen, "added": p.added, "failed": p.failed}), Err(e) => json!({"phase": if e.code == "cancelled" { "cancelled" } else { "error" }, "error": e}) });
        });
        started.recv().map_err(|_| Error::new("mail", "The sync could not start."))??;
        Ok(json!({}))
    }

    pub(crate) fn mail_thread(&self, id: &str) -> Result<Value> {
        let mut t = email::thread(&self.conn(), id)?;
        let missing = t["messages"].as_array().is_some_and(|m| m.iter().any(|m| m["body_text"].is_null()));
        if missing {
            // Text that is not kept on this PC is read from Gmail when asked for.
            match self.gmail().and_then(|(_, g)| sync::thread_text(&g, id)) {
                Ok(text) => for m in t["messages"].as_array_mut().into_iter().flatten() {
                    if let Some(b) = m["id"].as_str().and_then(|i| text.get(i)) { m["body_text"] = json!(b); }
                },
                Err(e) => t["text_error"] = json!(e.message),
            }
        }
        Ok(t)
    }

    // ---- pictures --------------------------------------------------------

    fn image_batch(self: &Arc<Self>, a: &Value) -> Result<Value> {
        let items: Vec<(String, String)> = arg(a, "items")?;
        let recipe: image::Recipe = arg(a, "recipe")?;
        let dir: Option<PathBuf> = arg(a, "dir")?;
        let suffix: String = arg(a, "suffix")?;
        self.paused.store(false, Ordering::Relaxed);
        let app = self.clone();
        let (ready, started) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (cancel, _g) = match app.start_job("images") { Ok(j) => { let _ = ready.send(Ok(())); j } Err(e) => { let _ = ready.send(Err(e)); return; } };
            // One picture at a time keeps memory low; encoders use several cores.
            for (id, path) in items {
                while app.paused.load(Ordering::Relaxed) && !cancel.load(Ordering::Relaxed) { std::thread::sleep(Duration::from_millis(100)); }
                if cancel.load(Ordering::Relaxed) { (app.emit)("image", json!({"id": id, "status": "cancelled"})); continue; }
                (app.emit)("image", json!({"id": id, "status": "working"}));
                let p = Path::new(&path);
                (app.emit)("image", match guarded(|| image::render(p, &recipe, &cancel).and_then(|(b, o)| Ok((image::save(p, &b, o.format, dir.as_deref(), &suffix)?, o)))) {
                    Ok((saved, o)) => json!({"id": id, "status": "done", "output": saved.to_string_lossy(), "outcome": o}),
                    Err(e) => json!({"id": id, "status": if e.code == "cancelled" { "cancelled" } else { "failed" }, "error": e.message}),
                });
            }
            drop(_g);
            (app.emit)("image", json!({"finished": true}));
        });
        started.recv().map_err(|_| Error::new("image", "The batch could not start."))??;
        Ok(json!({}))
    }

    /// Raw picture bytes for the canvas: the source, or the last result.
    /// "document:<id>" is no possible file name, so it can stand for a stored document.
    pub fn picture(&self, path: Option<&Path>, max: u32) -> Result<Vec<u8>> {
        if let Some(id) = path.and_then(|p| p.to_str()).and_then(|p| p.strip_prefix("document:")) { return self.docs_picture(id, max); }
        match path {
            Some(p) => image::preview(p, max.clamp(64, 4096)),
            None => { let r = self.result.lock().unwrap_or_else(|p| p.into_inner()); let (_, b, f) = r.as_ref().ok_or_else(|| Error::invalid("There is no result yet."))?; image::displayable(b.clone(), f) }
        }
    }

    // ---- dispatch --------------------------------------------------------

    pub fn call(self: &Arc<Self>, name: &str, a: &Value) -> Result<Value> {
        let s = |k: &str| arg::<String>(a, k);
        let opt = |k: &str| arg::<Option<String>>(a, k);
        let path = |k: &str| arg::<PathBuf>(a, k);
        let no = Value::Null;
        Ok(match name {
            "boot" => { let c = self.conn(); json!({"settings": services::settings(&c)?, "options": services::options(&c)?, "study": services::study_current(&c)?, "unread": c.query_row("SELECT count(*) FROM notification WHERE read_at IS NULL AND dismissed_at IS NULL", [], |r| r.get::<_, i64>(0))?, "data_dir": self.dir.to_string_lossy(), "version": env!("CARGO_PKG_VERSION"), "simulated": cfg!(feature = "simulator")}) }
            "options" => services::options(&self.conn())?,
            "setting.set" => { let k = s("key")?; services::set_setting(&self.conn(), &k, &a["value"])?; if k == services::QUIET { self.reschedule(); } no }
            "home" => services::home(&self.conn())?,
            "attention" => services::attention(&self.conn())?,
            "calendar" => json!(services::calendar(&self.conn(), &s("from")?, &s("to")?)?),
            "search" => json!(entity::search(&self.conn(), &s("text")?, 30)?),

            "list" => entity::list(&self.conn(), &serde_json::from_value(a.clone())?)?,
            "get" => {
                let id = s("id")?;
                let mut d = { let c = self.conn(); let mut d = entity::detail(&c, &id)?; if d["record"]["record_kind"] == "task" { d["repeat"] = json!(services::repeat_of(&c, &id)?); d["subtasks"] = json!(services::subtasks(&c, &id)?); } d };
                if d["record"]["record_kind"] == "file" { self.docs_detail(&mut d)?; }
                d
            }
            "create" if a["kind"] == "file" => return Err(Error::invalid("Add documents as files.")),
            "create" => self.tx(|c| {
                let id = entity::create(c, &s("kind")?, &s("title")?, fields(a))?;
                if let Some(to) = opt("link_to")? { entity::link(c, &id, &to, "related")?; }
                if let Some(e) = arg::<Option<Vec<String>>>(a, "emails")? { entity::set_contact_emails(c, &id, &e)?; }
                Ok(json!({"id": id}))
            })?,
            "update" => {
                let (id, title) = (s("id")?, opt("title")?);
                let kind: String = self.conn().query_row("SELECT kind FROM record WHERE id=?", [&id], |r| r.get(0))?;
                match kind.as_str() {
                    "task" => { let t = self.tx(|c| services::update_task(c, &id, title.as_deref(), fields(a)))?; self.reschedule(); t["record"].clone() }
                    "file" => self.docs_update(&id, title.as_deref(), fields(a))?,
                    _ => self.tx(|c| entity::update(c, &id, title.as_deref(), fields(a)))?,
                }
            }
            "subtasks.order" => { self.tx(|c| services::order_subtasks(c, &s("id")?, &arg::<Vec<String>>(a, "ids")?))?; no }
            "state" => { self.tx(|c| { for id in arg::<Vec<String>>(a, "ids")? { entity::set_state(c, &id, &s("action")?)?; } Ok(no.clone()) })?; self.reschedule(); no }
            "purge" => { let ids: Vec<String> = arg(a, "ids")?; self.tx(|c| docs::purge(c, &self.dir, &ids))?; no }

            "docs.list" => self.docs_list(a)?,
            "docs.folders" => { let o = docs::overview(&self.conn())?; if o["unread"] != 0 { self.read_documents(); } o }
            "docs.folder" => self.tx(|c| docs::folder(c, a))?,
            "docs.add" => self.docs_add(&arg::<Vec<String>>(a, "paths")?, opt("folder")?.as_deref())?,
            "docs.move" => { self.docs_move(&arg::<Vec<String>>(a, "ids")?, opt("folder")?.as_deref())?; no }
            "docs.star" => { let (ids, on): (Vec<String>, bool) = (arg(a, "ids")?, arg(a, "on")?); for id in ids { self.docs_update(&id, None, fields(&json!({"fields": {"starred_at": if on { json!(db::now_ms()) } else { Value::Null }}})))?; } no }
            "docs.open" => self.docs_open(&s("id")?)?,
            "docs.copy" => self.docs_copy(&arg::<Vec<String>>(a, "ids")?)?,
            "docs.save" => self.docs_save(arg::<Option<Vec<String>>>(a, "ids")?.as_deref(), &path("dir")?)?,
            "link" => { entity::link(&self.conn(), &s("from")?, &s("to")?, "related")?; no }
            "unlink" => { entity::unlink(&self.conn(), &s("from")?, &s("to")?)?; no }
            "tags" => self.tx(|c| { entity::set_tags(c, &s("id")?, &arg::<Vec<String>>(a, "names")?)?; Ok(no.clone()) })?,
            "emails" => self.tx(|c| { entity::set_contact_emails(c, &s("id")?, &arg::<Vec<String>>(a, "emails")?)?; Ok(no.clone()) })?,
            "complete" => { let t = self.tx(|c| {
                let (id, done, next) = (s("id")?, arg(a, "done")?, opt("next")?);
                if let (false, Some(next)) = (done, next) { entity::take_back(c, &id, &next)?; }
                services::complete_task(c, &id, done)
            })?; self.reschedule(); json!({"next": t["next"], "closed": t["closed"]}) }
            "repeat" => self.tx(|c| { services::set_repeat(c, &s("id")?, opt("rule")?.as_deref())?; Ok(no.clone()) })?,
            "progress" => services::progress(&self.conn(), &s("id")?)?,
            "requirements" => json!(services::requirements(&self.conn(), &s("id")?)?),
            "stages" => json!(services::stages(&self.conn(), &s("applies_to")?)?),
            "stages.save" => { self.tx(|c| services::save_stages(c, &s("applies_to")?, &arg::<Vec<services::Stage>>(a, "stages")?, &arg::<Option<HashMap<String, usize>>>(a, "moves")?.unwrap_or_default()))?; no }
            "requirement.set" => { services::set_requirement(&self.conn(), &s("id")?, &s("name")?, opt("status")?.as_deref())?; no }

            "reminders" => json!(services::reminders(&self.conn(), &opt("scope")?.unwrap_or_default())?),
            "reminder.add" => {
                let (d, t) = (s("date")?, s("time")?);
                if dates::to_utc_ms(&d, &t, &dates::local_tz())? < db::now_ms() { return Err(Error::invalid("This time has already passed. Choose a later time.")); }
                let id = services::add_reminder(&self.conn(), opt("record_id")?.as_deref(), opt("title")?.as_deref(), &d, &t, None)?; self.reschedule(); json!({"id": id})
            }
            "reminder.action" => { self.tx(|c| services::reminder_action(c, &s("id")?, &s("action")?, a["minutes"].as_i64().unwrap_or(10)))?; self.reschedule(); no }
            "notifications" => json!(services::notifications(&self.conn())?),
            "notification.action" => { services::notification_action(&self.conn(), opt("id")?.as_deref(), &s("action")?)?; no }
            "capture.parse" => services::parse_capture(&s("text")?, jiff::ZonedDateTime::now().datetime()),
            "capture.save" => { let r = self.tx(|c| services::save_capture(c, a))?; self.reschedule(); r }

            "study" => services::study_stats(&self.conn())?,
            "study.current" => services::study_current(&self.conn())?,
            "study.action" => self.tx(|c| services::study_action(c, &s("action")?, opt("record_id")?.as_deref(), opt("notes")?.as_deref()))?,
            "spending" => services::spending(&self.conn(), &s("month")?)?,
            "budget.set" => { services::set_budget(&self.conn(), opt("category")?.as_deref(), &s("currency")?, arg(a, "limit")?, &s("month")?)?; no }

            "trash" => json!(services::trash(&self.conn())?),
            "activity" => json!(services::activity(&self.conn())?),
            "backup" => self.backup(&path("dir")?)?,
            "backups" => json!(services::backups(&self.conn())?),
            "backup.inspect" => backup::inspect(&path("path")?, &self.dir)?,
            "backup.restore" => { let r = self.restore(&path("path")?)?; self.reschedule(); r }
            "earlier.look" => self.earlier(),
            "earlier.bring" => { let r = self.bring()?; self.reschedule(); r }
            "earlier.uninstall" => { (self.open)("ms-settings:appsfeatures", OpenAs::Web)?; no }
            "export" => json!(services::export_json(&self.conn(), &path("dir")?)?.to_string_lossy()),

            "mail.status" => self.mail_status()?,
            "mail.client" => { let c = Client { id: s("id")?.trim().into(), secret: s("secret")?.trim().into() }; c.check()?; secrets::set(&self.key("google-client"), &serde_json::to_string(&c)?)?; no }
            "mail.client.remove" => { secrets::delete(&self.key("google-client"))?; no }
            "mail.connect" => self.mail_connect()?,
            "mail.disconnect" => self.mail_disconnect(arg(a, "clear")?)?,
            "mail.labels" => { let (_, g) = self.gmail()?; json!(sync::labels(&g)?) }
            "mail.sync" => self.mail_sync(arg(a, "scope")?)?,
            "mail.clear" => {
                if self.jobs.lock().unwrap_or_else(|p| p.into_inner()).contains_key("mail") { return Err(Error::new("busy", "Stop the running sync first.")); }
                if let Some(x) = self.account()? { email::clear_all(&mut self.conn(), x["id"].as_str().unwrap_or_default())?; } no
            }
            "mail.forget_text" => {
                email::drop_message_text(&self.conn())?;
                if let Some(x) = self.account()? { self.conn().execute("UPDATE integration_account SET settings_json=json_set(settings_json,'$.keep_text',json('false')) WHERE id=?1", [x["id"].as_str()])?; self.conn().execute("UPDATE sync_run SET scope_json=json_set(scope_json,'$.keep_text',json('false')) WHERE account_id=?1 AND kind='full'", [x["id"].as_str()])?; }
                no
            }
            "mail.suggestions" => json!(email::suggestions(&self.conn(), &s("section")?, a["offset"].as_i64().unwrap_or(0))?),
            "mail.threads" => json!(email::threads(&self.conn(), &s("text")?, opt("category")?.as_deref(), a["offset"].as_i64().unwrap_or(0))?),
            "mail.thread" => self.mail_thread(&s("id")?)?,
            "mail.act" => { let r = email::act(&mut self.conn(), &s("id")?, &s("action")?, &a["edit"])?; self.reschedule(); r }
            "mail.tasks" => { let list: Vec<Value> = arg(a, "tasks")?; let id = s("id")?; json!(self.tx(|c| email::add_tasks(c, &id, &list))?) }
            "mail.draft" => { email::save_draft(&self.conn(), &s("id")?, &s("body")?)?; no }
            "mail.starter" => json!(email::starter_reply(&self.conn(), &s("id")?)?),
            "mail.open" => {
                let id = s("id")?;
                if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') { return Err(Error::invalid("Unknown conversation.")); }
                let me: Option<String> = self.conn().query_row("SELECT a.account_label FROM email_thread t JOIN integration_account a ON a.id=t.account_id WHERE t.id=?", [&id], |r| r.get(0)).optional()?;
                (self.open)(&format!("https://mail.google.com/mail/u/?authuser={}#all/{id}", gmail::percent(&me.unwrap_or_default())), OpenAs::Web)?; no
            }

            "ai.models" => self.ai_models()?,
            "ai.choose" => self.ai_choose(opt("model")?.as_deref())?,
            "ai.run" => self.ai_run(a)?,

            "image.info" => serde_json::to_value(image::info(&path("path")?)?)?,
            "image.render" => {
                self.cancel("render");
                let mut job = self.start_job("render");
                for _ in 0..200 { if job.is_ok() { break; } std::thread::sleep(Duration::from_millis(15)); job = self.start_job("render"); }
                let (cancel, _g) = job?;
                let p = path("path")?;
                let (b, o) = image::render(&p, &arg(a, "recipe")?, &cancel)?;
                *self.result.lock().unwrap_or_else(|p| p.into_inner()) = Some((p, b, o.format));
                serde_json::to_value(o)?
            }
            "image.save" => {
                let r = self.result.lock().unwrap_or_else(|p| p.into_inner());
                let (p, b, f) = r.as_ref().ok_or_else(|| Error::invalid("There is no result to save yet."))?;
                json!(image::save(p, b, f, opt("dir")?.as_deref().map(Path::new), &s("suffix")?)?.to_string_lossy())
            }
            "image.release" => { *self.result.lock().unwrap_or_else(|p| p.into_inner()) = None; no }
            "image.batch" => self.image_batch(a)?,
            "image.pause" => { self.paused.store(arg(a, "on")?, Ordering::Relaxed); no }
            "cancel" => { self.cancel(&s("job")?); no }

            "files.duplicates" => { let (c, _g) = self.start_job("files")?; files::duplicates(&path("dir")?, &c)? }
            "files.recycle" => { files::recycle(&arg::<Vec<String>>(a, "paths")?)?; no }
            "files.rename_plan" => json!(files::rename_plan(&arg::<Vec<String>>(a, "paths")?, &arg(a, "rule")?)?),
            "files.rename" => { files::rename_apply(&arg::<Vec<(String, String)>>(a, "pairs")?)?; no }
            "files.zip" => { let (c, _g) = self.start_job("files")?; json!(files::zip_create(&arg::<Vec<String>>(a, "paths")?, &path("dest")?, &c)?.to_string_lossy()) }
            "files.unzip" => { let (c, _g) = self.start_job("files")?; files::zip_extract(&path("path")?, &path("dir")?, &c)? }
            "files.hash" => json!(db::file_hash(&path("path")?)?),
            "pdf.info" => files::pdf_info(&path("path")?)?,
            "pdf.build" => { let (c, _g) = self.start_job("files")?; json!(files::pdf_build(&arg::<Vec<(PathBuf, Option<String>, i64)>>(a, "parts")?, &path("dest")?, &c)?.to_string_lossy()) }
            "pdf.images" => { let (c, _g) = self.start_job("files")?; json!(files::images_to_pdf(&arg::<Vec<String>>(a, "paths")?, arg(a, "a4")?, &path("dest")?, &c)?.to_string_lossy()) }
            "pdf.look" => shrink::look(&path("path")?)?,
            "pdf.shrink" => { let (c, _g) = self.start_job("files")?; shrink::shrink(&path("path")?, arg::<Option<usize>>(a, "level")?.unwrap_or(1), arg::<Option<u64>>(a, "target")?, arg::<Option<PathBuf>>(a, "dir")?.as_deref(), &c, &|done, of| self.tell("pdf", json!({"done": done, "of": of})))? }
            "pdf.lock" => shrink::lock(&path("path")?, &s("password")?, arg::<Option<PathBuf>>(a, "dir")?.as_deref())?,
            "pdf.unlock" => shrink::unlock(&path("path")?, &s("password")?, arg::<Option<PathBuf>>(a, "dir")?.as_deref())?,
            "convert.tools" => self.convert_tools(),
            "convert.run" => json!(self.convert(&arg::<Vec<PathBuf>>(a, "paths")?, &s("to")?, arg::<Option<bool>>(a, "words_only")?.unwrap_or(false), arg::<Option<PathBuf>>(a, "dir")?.as_deref())?),
            "convert.document" => self.convert_document(&s("id")?, &s("to")?, arg::<Option<bool>>(a, "words_only")?.unwrap_or(false))?,
            "md.read" => { let p = path("path")?; let (text, note) = self.markdown_of(&p)?; json!({"text": text, "note": note, "html": matches!(p.extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref(), Some("html" | "htm"))}) }
            "md.save" => self.markdown_save(&s("text")?, arg::<Option<PathBuf>>(a, "dest")?.as_deref(), &s("name")?, opt("folder")?.as_deref())?,
            "reveal" => { let p = path("path")?; if !p.exists() { return Err(Error::new("file", "This file is no longer there.")); } (self.open)(&p.to_string_lossy(), OpenAs::Reveal)?; no }
            "open_url" => { let u = s("url")?; if !(u.starts_with("https://") || u.starts_with("http://")) { return Err(Error::invalid("Only web addresses can be opened.")); } (self.open)(&u, OpenAs::Web)?; no }
            _ => return Err(Error::invalid(format!("Unknown request \"{name}\"."))),
        })
    }

    /// All or nothing: a failed step leaves the data as it was.
    pub(crate) fn tx<T>(&self, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        let mut c = self.conn();
        let tx = c.transaction()?;
        let r = f(&tx)?;
        tx.commit()?;
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gmail::fake::Fake;

    #[test]
    fn attention_counts_what_is_late_due_and_on_hold_in_every_module() {
        let t = tempfile::tempdir().unwrap();
        let app = Arc::new(App::open(t.path().join("data"), "test-", Endpoints::default(), Box::new(|_, _| {}), Box::new(|_, _| Ok(()))).unwrap());
        let day = |n: i64| crate::dates::today().checked_add(jiff::Span::new().days(n)).unwrap().to_string();
        let new = |kind: &str, title: &str, f: Value| app.call("create", &json!({"kind": kind, "title": title, "fields": f})).unwrap()["id"].as_str().unwrap().to_string();
        new("task", "late", json!({"due_date": day(-3)}));
        new("task", "now", json!({"due_date": day(0)}));
        new("task", "soon", json!({"due_date": day(6)}));
        new("task", "far", json!({"due_date": day(20)}));
        new("task", "held", json!({"due_date": day(-9), "status": "waiting"}));
        new("task", "done", json!({"due_date": day(-9), "status": "completed"}));
        new("application", "PhD", json!({"app_type": "phd", "deadline_date": day(2)}));
        new("application", "sent", json!({"app_type": "phd", "deadline_date": day(2), "applied_date": day(-1)}));
        new("waiting_item", "answer", json!({"requested_date": day(-5), "follow_up_date": day(4)}));
        new("waiting_item", "ask again", json!({"requested_date": day(-5), "follow_up_date": day(-1)}));
        let gone = new("task", "deleted", json!({"due_date": day(-1)}));
        app.call("state", &json!({"ids": [gone], "action": "trash"})).unwrap();
        let a = app.call("attention", &json!({})).unwrap();
        assert_eq!((a["late"].as_i64(), a["today"].as_i64(), a["soon"].as_i64(), a["hold"].as_i64()), (Some(2), Some(1), Some(2), Some(2)), "{a:#}");
        let names: Vec<&str> = a["items"].as_array().unwrap().iter().map(|x| x["title"].as_str().unwrap()).collect();
        assert_eq!(names, ["held", "late", "ask again", "now", "PhD", "answer", "soon"]);
    }

    #[test]
    fn a_fault_in_a_library_becomes_an_ordinary_error() {
        let e = guarded(|| -> Result<()> { let v: Vec<u8> = vec![]; let i = v.len(); let _ = v[i]; Ok(()) }).unwrap_err();
        assert_eq!(e.code, "internal");
        assert_eq!(guarded(|| Ok(1)).unwrap(), 1);
    }
    #[test]
    fn gmail_from_sign_in_to_disconnect() {
        let d = tempfile::tempdir().unwrap();
        let fake = Fake::start();
        fake.sample_mailbox();
        let vault = format!("test-{}-", db::new_id());
        let (tx, rx) = std::sync::mpsc::channel();
        // The "browser" here simply follows the redirect back to Everpane.
        let browser: Open = Box::new(|url, _| { let u = url.to_string(); std::thread::spawn(move || { let _ = ureq::get(&u).call(); }); Ok(()) });
        let model = ai::fake::Fake::start();
        let mut app = App::open(d.path().into(), &vault, fake.endpoints(), Box::new(move |n, v| { let _ = tx.send((n.to_string(), v)); }), browser).unwrap();
        app.ai = Arc::new(ai::Engine::at(model.port));
        let app = Arc::new(app);
        let call = |n: &str, a: Value| app.call(n, &a);
        assert_eq!(call("mail.connect", json!({})).unwrap_err().code, "client");
        call("mail.client", json!({"id": "abc.apps.googleusercontent.com", "secret": "shh-secret"})).unwrap();
        assert_eq!(call("mail.connect", json!({})).unwrap()["account"]["email"], "me@example.com");
        call("mail.sync", json!({"scope": {}})).unwrap();
        let last = loop { let (_, v) = rx.recv_timeout(Duration::from_secs(60)).unwrap(); if v["phase"] == "error" { panic!("{v}"); } if v["phase"] == "done" && v["resumed"].is_null() { break v; } };
        assert!(last["added"].as_i64().unwrap() > 250);
        let st = call("mail.status", json!({})).unwrap();
        assert_eq!((st["full_sync_done"].as_bool(), st["overview"]["totals"]["not_analyzed"].as_i64()), (Some(true), Some(0)));
        let titles: Vec<String> = call("mail.suggestions", json!({"section": "all"})).unwrap().as_array().unwrap().iter().map(|x| x["title"].as_str().unwrap().to_string()).collect();
        for t in ["Send CV to Prof. Mina Kim", "Interview with Jonas Weber", "Waiting for Dr. Leila Haddad", "Meeting with Omar Silva", "Application declined: Careers"] { assert!(titles.iter().any(|x| x == t), "{t} not in {titles:?}"); }
        assert!(!titles.iter().any(|t| t.contains("slides")), "answered requests are closed");
        let t = call("mail.thread", json!({"id": "phd"})).unwrap();
        assert!(t["messages"][1]["body_text"].as_str().unwrap().contains("still open"), "text is read on demand");

        // A model finds a task. One that nobody wrote is left out, and nothing is created alone.
        call("ai.choose", json!({"model": "qwen3.5:4b"})).unwrap();
        let find = || call("ai.run", json!({"action": "mail.tasks", "id": "phd"})).unwrap();
        let r = find();
        assert_eq!((r["left_out"].as_i64(), r["tasks"].as_array().unwrap().len()), (Some(1), 1), "{r}");
        let mut one = r["tasks"][0].clone();
        assert_eq!((one["from"].as_str(), one["quote"].as_str(), one["known"].is_null()), (Some("Prof. Mina Kim"), Some("Could you please send me your CV and transcript"), true), "{one}");
        let count = || call("list", json!({"kind": "task"})).unwrap()["rows"].as_array().map_or(0, Vec::len);
        let before = count();
        one["title"] = json!("Send CV and transcript"); one["date"] = json!("2027-01-20");
        let mut bad = one.clone(); bad["title"] = json!(" "); bad["quote"] = json!("another sentence here");
        assert!(call("mail.tasks", json!({"id": "phd", "tasks": [one, bad]})).is_err());
        assert_eq!(count(), before, "all or none");
        assert_eq!(call("mail.tasks", json!({"id": "phd", "tasks": [one]})).unwrap(), 1);
        assert_eq!((count(), find()["tasks"][0]["known"].as_str()), (before + 1, Some("task")));
        assert_eq!(call("mail.tasks", json!({"id": "phd", "tasks": [one]})).unwrap_err().code, "duplicate");
        // One sentence can ask for two things, and each becomes a task of its own.
        let mut two = one.clone(); two["part"] = json!(1); two["title"] = json!("Send the transcript");
        assert_eq!(call("mail.tasks", json!({"id": "phd", "tasks": [two]})).unwrap(), 1);
        assert!(call("mail.thread", json!({"id": "phd"})).unwrap()["links"].as_array().unwrap().iter().any(|l| l["title"] == "Send CV and transcript"));

        // No secret may be found in any file Everpane writes.
        assert!(call("setting.set", json!({"key": "x", "value": 1})).is_ok());
        for f in std::fs::read_dir(d.path()).unwrap().flatten() {
            let b = std::fs::read(f.path()).unwrap_or_default();
            for w in [&b"shh-secret"[..], b"simulated"] { assert!(!b.windows(w.len()).any(|x| x == w), "{:?}", f.path()); }
        }
        // A backup from before the connection takes the sign-in away with the account.
        let out = tempfile::tempdir().unwrap();
        let with = call("backup", json!({"dir": out.path()})).unwrap()["path"].clone();
        let without = { let o = Arc::new(App::open(out.path().join("o"), "t-", Endpoints::default(), Box::new(|_, _| {}), Box::new(|_, _| Ok(()))).unwrap()); o.call("backup", &json!({"dir": out.path()})).unwrap()["path"].clone() };
        call("backup.restore", json!({"path": with})).unwrap();
        assert_eq!(call("mail.status", json!({})).unwrap()["account"]["status"], "connected", "the same account stays connected");
        call("backup.restore", json!({"path": without})).unwrap();
        assert!(secrets::get(&format!("{vault}google-refresh")).unwrap().is_none());
        call("backup.restore", json!({"path": with})).unwrap();
        assert_eq!(call("mail.status", json!({})).unwrap()["account"]["status"], "expired");
        assert_eq!(call("mail.connect", json!({})).unwrap()["account"]["status"], "connected");
        call("mail.disconnect", json!({"clear": true})).unwrap();
        assert_eq!(call("mail.sync", json!({})).unwrap_err().code, "not_connected");
        assert_eq!(call("mail.status", json!({})).unwrap()["overview"]["totals"]["messages"], 0);
        assert!(secrets::get(&format!("{vault}google-refresh")).unwrap().is_none());
        call("mail.client.remove", json!({})).unwrap();
    }

    #[test]
    fn a_failed_step_changes_nothing_and_the_scheduler_wakes() {
        let d = tempfile::tempdir().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let app = Arc::new(App::open(d.path().into(), "t-", Endpoints::default(), Box::new(move |n, v| { let _ = tx.send((n.to_string(), v)); }), Box::new(|_, _| Ok(()))).unwrap());
        assert!(app.call("create", &json!({"kind": "contact", "title": "A", "emails": ["not an address"]})).is_err());
        assert_eq!(app.call("list", &json!({"kind": "contact"})).unwrap()["total"], 0);
        assert!(app.call("open_url", &json!({"url": "file:///C:/Windows/System32/calc.exe"})).is_err());
        assert!(app.call("nope", &json!({})).is_err());
        let b = app.clone();
        std::thread::spawn(move || b.run_scheduler());
        std::thread::sleep(Duration::from_millis(100));
        services::add_reminder(&app.conn(), None, Some("Now"), "2026-01-01", "09:00", None).unwrap();
        app.reschedule();
        let (n, v) = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!((n.as_str(), v["title"].as_str()), ("reminder", Some("Now")));

        // Quiet hours around the present moment hold a reminder. Switching them off wakes the scheduler.
        let (_, now) = dates::ms_to_local(db::now_ms());
        let (h, m) = dates::parse_time(&now).unwrap();
        let quiet = |on: bool| json!({"key": "quiet_hours", "value": {"on": on, "from": format!("{:02}:{m:02}", (h + 23) % 24), "to": format!("{:02}:{m:02}", (h + 2) % 24)}});
        app.call("setting.set", &quiet(true)).unwrap();
        services::add_reminder(&app.conn(), None, Some("Held"), "2026-01-01", "09:00", None).unwrap();
        app.reschedule();
        assert!(rx.recv_timeout(Duration::from_millis(700)).is_err(), "nothing comes during quiet hours");
        assert!(app.has_reminders(), "Everpane stays ready for the held reminder");
        app.call("setting.set", &quiet(false)).unwrap();
        let v = rx.recv_timeout(Duration::from_secs(5)).unwrap().1;
        assert_eq!((v["title"].as_str(), v["body"].as_str()), (Some("Held"), Some("Planned for 09:00 on 2026-01-01, during your quiet hours.")));
    }

    #[test]
    fn the_interface_reads_and_changes_subtasks() {
        let d = tempfile::tempdir().unwrap();
        let app = Arc::new(App::open(d.path().into(), "t-", Endpoints::default(), Box::new(|_, _| {}), Box::new(|_, _| Ok(()))).unwrap());
        let call = |n: &str, a: Value| app.call(n, &a);
        let new = |t: &str, f: Value| call("create", json!({"kind": "task", "title": t, "fields": f})).unwrap()["id"].as_str().unwrap().to_string();
        let main = new("Main", json!({}));
        let (a, b) = (new("A", json!({"parent_id": main})), new("B", json!({"parent_id": main})));
        call("subtasks.order", json!({"id": main, "ids": [b, a]})).unwrap();
        let names = || call("get", json!({"id": main})).unwrap()["subtasks"].as_array().unwrap().iter().map(|s| s["title"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!(names(), ["B", "A"]);
        // Choosing "Completed" in the form does the same as ticking the box.
        assert_eq!(call("update", json!({"id": main, "fields": {"status": "completed"}})).unwrap()["status"], "completed");
        assert_eq!(call("get", json!({"id": a})).unwrap()["record"]["status"], "completed");
        assert_eq!(call("complete", json!({"id": main, "done": false})).unwrap()["closed"], 0);
        assert_eq!(call("get", json!({"id": a})).unwrap()["record"]["status"], "not_started");
        assert_eq!(call("complete", json!({"id": main, "done": true})).unwrap()["closed"], 2);
        call("state", json!({"ids": [main], "action": "trash"})).unwrap();
        assert_eq!(call("trash", json!({})).unwrap().as_array().unwrap().len(), 1);
        call("purge", json!({"ids": [main]})).unwrap();
        assert_eq!(call("list", json!({"kind": "task"})).unwrap()["total"], 0);
        assert!(call("update", json!({"id": main, "title": "Gone"})).is_err());
    }
}
