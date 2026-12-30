//! Email intelligence: reads whole conversations and proposes next steps.
//! Suggestions stay suggestions until the user approves them.

pub mod signals;

use crate::{dates, db::{new_id, now_ms}, entity, Error, Result};
use jiff::{civil::Date, ToSpan};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Map, Value};
use signals::{clip, Found, Signals};

/// Old mail is kept for reading, but only recent mail asks for action.
const REPLY_DAYS: i64 = 60;
const PROMISE_DAYS: i64 = 90;
const UPDATE_DAYS: i64 = 180;
const FOLLOW_UP_AFTER: i64 = 7;

pub struct Msg {
    pub id: String,
    pub from_me: bool,
    pub is_bulk: bool,
    pub sent_at: i64,
    pub from_name: Option<String>,
    pub from_email: String,
    pub to: Vec<String>,
    pub attachments: usize,
    pub signals: Signals,
}

#[derive(Debug, Clone, Serialize)]
pub struct Draft {
    pub kind: &'static str,
    pub message_id: String,
    pub title: String,
    pub due_date: Option<String>,
    pub due_time: Option<String>,
    pub due_note: Option<String>,
    pub evidence: String,
    pub reason: String,
    pub confidence: &'static str,
    pub important: bool,
    pub source_at: i64,
}

#[derive(Debug, Default)]
pub struct Verdict {
    pub category: &'static str,
    pub reply_state: &'static str,
    pub person_name: Option<String>,
    pub person_email: Option<String>,
    pub drafts: Vec<Draft>,
}

fn academic_address(e: &str) -> bool {
    let d = e.split('@').nth(1).unwrap_or_default();
    d.ends_with(".edu") || d.contains(".edu.") || d.contains(".ac.") || d.starts_with("uni-") || d.contains(".uni-") || d.contains("university")
}

pub fn analyze(subject: &str, msgs: &[Msg], today: Date) -> Verdict { analyze_with(subject, msgs, today, |_| None) }

/// `name_of` finds the name of someone who has only been written to here.
fn analyze_with(subject: &str, msgs: &[Msg], today: Date, name_of: impl Fn(&str) -> Option<String>) -> Verdict {
    let Some(last) = msgs.last() else { return Verdict { category: "other", reply_state: "none", ..Default::default() } };
    let theirs = msgs.iter().rev().find(|m| !m.from_me);
    let person_email = theirs.map(|m| m.from_email.clone()).or_else(|| last.to.first().cloned());
    let person_name = theirs.and_then(|m| m.from_name.clone()).or_else(|| person_email.as_deref().and_then(&name_of));
    let who = person_name.clone().or(person_email.clone()).unwrap_or_else(|| "this person".into());
    let has = |t: &str| msgs.iter().any(|m| m.signals.topics.iter().any(|x| x == t));
    let updates = msgs.iter().any(|m| !m.signals.updates.is_empty());
    let bulk = msgs.iter().all(|m| m.is_bulk);
    let from_academia = person_email.as_deref().is_some_and(academic_address);
    let category = if bulk && !updates { "bulk" } else if from_academia || (has("academic") && !has("job")) { "academic" } else if has("job") || updates { "job" } else if has("research") { "research" } else if !bulk && msgs.iter().any(|m| m.from_me) { "personal" } else { "other" };
    let weighty = matches!(category, "academic" | "job");

    let age = |ms: i64| dates::ms_to_local_date(ms).until(today).map(|s| s.get_days() as i64).unwrap_or(0);
    let soon = |d: &Option<String>| d.as_ref().and_then(|d| d.parse::<Date>().ok()).is_some_and(|d| today.until(d).is_ok_and(|s| (0..=7).contains(&s.get_days())));
    let future = |d: &Option<String>| d.as_ref().and_then(|d| d.parse::<Date>().ok()).is_some_and(|d| d >= today);
    let subject_clean = clip(subject.trim_start_matches(|c: char| !c.is_alphanumeric()).trim_start_matches("Re: ").trim_start_matches("RE: ").trim_start_matches("Fwd: "), 90);
    let mut drafts: Vec<Draft> = vec![];
    let make = |kind, m: &Msg, f: &Found, title: String, reason: String, confidence, important| Draft {
        kind, message_id: m.id.clone(), title, due_date: f.date.clone(), due_time: f.time.clone(), due_note: f.note.clone(), evidence: f.sentence.clone(), reason, confidence, important, source_at: m.sent_at,
    };

    for (i, m) in msgs.iter().enumerate() {
        let later = &msgs[i + 1..];
        let days = age(m.sent_at);
        let s = &m.signals;
        if !m.from_me {
            // Documents they asked for, until one is really sent.
            if days <= REPLY_DAYS && (!m.is_bulk || weighty) {
                for a in s.asks.iter().filter(|a| a.item.is_some()) {
                    let item = a.item.as_deref().unwrap_or_default();
                    if later.iter().any(|l| l.from_me && (l.attachments > 0 || l.signals.hands_over)) { continue; }
                    let replied = later.iter().any(|l| l.from_me);
                    let title = if item == "recommendation letter" { format!("Recommendation letter: {who}") } else { format!("Send {item} to {who}") };
                    let reason = if replied { format!("They asked for this ({item}). You replied, but no attachment was found in your reply.") } else { format!("They asked for this ({item}) and you have not replied yet.") };
                    if !drafts.iter().any(|d| d.kind == "document" && d.title == title) {
                        drafts.push(make("document", m, a, title, reason, if replied || m.is_bulk { "medium" } else { "high" }, weighty || soon(&a.date)));
                    }
                }
            }
            if days <= PROMISE_DAYS && !m.is_bulk && !later.iter().any(|l| !l.from_me) {
                for p in s.promises.iter().take(2) {
                    drafts.push(make("waiting", m, p, format!("Waiting for {who}"), "They wrote that they will do this, and nothing newer from them has arrived.".into(), if p.date.is_some() { "high" } else { "medium" }, false));
                }
            }
            if days <= UPDATE_DAYS {
                for u in &s.updates {
                    let (title, reason) = match u.item.as_deref() {
                        Some("interview") => ("Interview invitation", "The message mentions an interview for your application."),
                        Some("offer") => ("Offer", "The wording matches an offer or acceptance."),
                        Some("rejection") => ("Application declined", "The wording matches a declined application."),
                        Some("test") => ("Test for your application", "The message mentions a test or an assessment."),
                        Some("review") => ("Application in review", "The message says that your application is being looked at."),
                        _ => ("Application received", "The message confirms that an application arrived."),
                    };
                    drafts.push(make("application", m, u, format!("{title}: {who}"), reason.into(), if matches!(u.item.as_deref(), Some("offer")) { "medium" } else { "high" }, !matches!(u.item.as_deref(), Some("received" | "review"))));
                }
            }
        } else if days <= PROMISE_DAYS && !later.iter().any(|l| l.from_me) {
            for p in s.promises.iter().take(2) {
                drafts.push(make("commitment", m, p, format!("Your promise to {who}"), "You wrote that you will do this, and no later message from you was found.".into(), "high", weighty || soon(&p.date)));
            }
        }
        for d in s.deadlines.iter().filter(|d| future(&d.date)) {
            if drafts.iter().any(|x| x.kind == "deadline" && x.due_date == d.date) { continue; }
            let confidence = if m.is_bulk { "low" } else if d.strong && d.note.is_none() { "high" } else { "medium" };
            drafts.push(make("deadline", m, d, format!("Deadline: {subject_clean}"), if d.strong { "A deadline with this date is written in the message." } else { "The message asks for something by this date." }.into(), confidence, !m.is_bulk && (weighty || soon(&d.date))));
        }
        // A later message that cancels or moves a meeting makes the earlier day worthless.
        for e in s.meetings.iter().filter(|e| future(&e.date) && !m.is_bulk && !later.iter().any(|l| l.signals.calls_off)) {
            if drafts.iter().any(|x| x.kind == "meeting" && x.due_date == e.date) { continue; }
            let word = if e.item.as_deref() == Some("interview") { "Interview" } else { "Meeting" };
            let sure = e.strong && e.time.is_some() && e.note.is_none();
            drafts.push(make("meeting", m, e, format!("{word} with {who}"), if e.strong { "A meeting with this date is written in the message." } else { "A time was offered. Check it before you agree." }.into(), if sure { "high" } else { "medium" }, word == "Interview" || soon(&e.date)));
        }
    }

    // Who is it up to now? Only the newest message decides.
    let days = age(last.sent_at);
    let open_ask = last.signals.asks.first();
    let question = last.signals.question.as_ref().map(|q| Found { sentence: q.clone(), ..Default::default() });
    let mut reply_state = if last.from_me { "replied" } else { "none" };
    if !last.from_me && !last.is_bulk && !last.signals.no_reply_needed && days <= REPLY_DAYS {
        let ask = last.signals.asks.iter().find(|a| a.item.is_none());
        if open_ask.is_some() || question.is_some() { reply_state = "needs_reply"; }
        if let Some(f) = ask.or(question.as_ref().filter(|_| open_ask.is_none())) {
            let explicit = ask.is_some();
            let mut f = f.clone();
            // A date inside a request is often the subject of it, not its due date.
            if !f.strong && !last.signals.deadlines.iter().any(|d| d.date == f.date) { (f.date, f.time, f.note) = (None, None, None); }
            drafts.push(make("reply", last, &f, format!("Reply to {who}"), if explicit { "They asked you for something and yours is the next step." } else { "They asked a question or expect an answer." }.into(), if explicit { "high" } else { "medium" }, weighty));
        }
    } else if last.from_me && days <= REPLY_DAYS && (open_ask.is_some() || question.is_some()) && !last.to.is_empty() {
        reply_state = "awaiting_response";
        if days >= FOLLOW_UP_AFTER {
            let f = open_ask.cloned().or(question).unwrap_or_default();
            let f = Found { date: None, time: None, note: None, ..f };
            drafts.push(make("follow_up", last, &f, format!("Follow up with {who}"), format!("You asked something {days} days ago and no answer has arrived."), if open_ask.is_some() { "high" } else { "medium" }, weighty));
        }
    }
    Verdict { category, reply_state, person_name, person_email, drafts }
}

fn fingerprint(thread: &str, d: &Draft) -> String {
    let part = if matches!(d.kind, "deadline" | "meeting") { d.due_date.clone().unwrap_or_default() } else { entity::normalize(&d.evidence) };
    blake3::hash(format!("{thread}|{}|{}|{part}", d.kind, d.message_id).as_bytes()).to_hex()[..32].to_string()
}

/// Analyses threads that changed. Decisions the user made are never overwritten,
/// and open suggestions that no longer apply are closed as "resolved".
pub fn analyze_pending(conn: &mut Connection, today: Date, mut progress: impl FnMut(i64) -> bool) -> Result<i64> {
    let mut done = 0;
    loop {
        let tx = conn.transaction()?;
        let batch: Vec<(String, String)> = {
            let mut st = tx.prepare_cached("SELECT id, subject FROM email_thread WHERE needs_analysis = 1 LIMIT 200")?;
            let v = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
            v
        };
        if batch.is_empty() { return Ok(done); }
        for (id, subject) in &batch {
            let msgs = load_messages(&tx, id)?;
            let v = analyze_with(subject, &msgs, today, |e| tx.query_row("SELECT from_name FROM email_message WHERE from_email=? AND from_name IS NOT NULL LIMIT 1", [e], |r| r.get(0)).optional().ok().flatten());
            tx.execute("UPDATE email_thread SET category=?, reply_state=?, person_name=?, person_email=?, message_count=?, last_from_me=?, needs_analysis=0 WHERE id=?",
                params![v.category, v.reply_state, v.person_name, v.person_email, msgs.len() as i64, msgs.last().is_some_and(|m| m.from_me), id])?;
            let mut keep = vec![];
            for d in &v.drafts {
                let fp = fingerprint(id, d);
                tx.execute("INSERT INTO email_suggestion(id,thread_id,message_id,kind,fingerprint,title,person_name,person_email,due_date,due_time,due_note,evidence,reason,confidence,is_important,source_at,created_at)
                            VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)
                            ON CONFLICT(fingerprint) DO UPDATE SET reason=excluded.reason, confidence=excluded.confidence, is_important=excluded.is_important,
                              decided_at = CASE WHEN status='resolved' THEN NULL ELSE decided_at END, status = CASE WHEN status='resolved' THEN 'pending' ELSE status END",
                    params![new_id(), id, d.message_id, d.kind, fp, d.title, v.person_name, v.person_email, d.due_date, d.due_time, d.due_note, d.evidence, d.reason, d.confidence, d.important, d.source_at, now_ms()])?;
                keep.push(fp);
            }
            tx.execute("UPDATE email_suggestion SET status='resolved', decided_at=?1 WHERE thread_id=?2 AND status='pending' AND fingerprint NOT IN (SELECT value FROM json_each(?3))", params![now_ms(), id, json!(keep).to_string()])?;
            tx.execute("INSERT INTO search_doc(entity_kind,entity_id,title,body) VALUES('email_thread',?,?,?) ON CONFLICT(entity_kind,entity_id) DO UPDATE SET title=excluded.title, body=excluded.body",
                params![id, subject, format!("{} {}", v.person_name.as_deref().unwrap_or(""), v.person_email.as_deref().unwrap_or(""))])?;
        }
        tx.commit()?;
        done += batch.len() as i64;
        if !progress(done) { return Ok(done); }
    }
}

/// Time alone changes the picture (a week without an answer, a passed meeting).
pub fn mark_recent_for_review(conn: &Connection) -> Result<()> {
    conn.execute("UPDATE email_thread SET needs_analysis=1 WHERE last_message_at > ? OR id IN (SELECT thread_id FROM email_suggestion WHERE status='pending')", [now_ms() - 200 * 86_400_000])?;
    Ok(())
}

fn load_messages(conn: &Connection, thread: &str) -> Result<Vec<Msg>> {
    let mut st = conn.prepare_cached("SELECT id,from_me,is_bulk,sent_at,from_name,from_email,to_json,json_array_length(attachments_json),signals_json FROM email_message WHERE thread_id=? ORDER BY sent_at, id")?;
    let rows = st.query_map([thread], |r| {
        Ok(Msg { id: r.get(0)?, from_me: r.get(1)?, is_bulk: r.get(2)?, sent_at: r.get(3)?, from_name: r.get(4)?, from_email: r.get(5)?,
            to: serde_json::from_str(&r.get::<_, String>(6)?).unwrap_or_default(), attachments: r.get::<_, i64>(7)? as usize, signals: serde_json::from_str(&r.get::<_, String>(8)?).unwrap_or_default() })
    })?.collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

const SUGGESTION: &str = "SELECT s.*, t.subject, t.category, t.reply_state, t.message_count, (SELECT json_group_array(action) FROM suggestion_result r WHERE r.suggestion_id=s.id) AS done_actions
                          FROM email_suggestion s JOIN email_thread t ON t.id=s.thread_id";

fn section_filter(section: &str) -> Result<(&'static str, &'static str)> {
    Ok(match section {
        "needs_reply" => ("s.status='pending' AND s.kind IN ('reply','document')", "s.is_important DESC, s.source_at DESC"),
        "important" => ("s.status='pending' AND s.is_important=1", "s.due_date IS NULL, s.due_date, s.source_at DESC"),
        "deadlines" => ("s.status='pending' AND s.kind='deadline'", "s.due_date, s.source_at DESC"),
        "waiting" => ("s.status='pending' AND s.kind='waiting'", "s.due_date IS NULL, s.due_date, s.source_at DESC"),
        "applications" => ("s.status='pending' AND (s.kind='application' OR (t.category IN ('academic','job') AND s.kind IN ('document','deadline')))", "s.source_at DESC"),
        "meetings" => ("s.status='pending' AND s.kind='meeting'", "s.due_date, s.due_time"),
        "follow_ups" => ("s.status='pending' AND s.kind IN ('follow_up','commitment')", "s.source_at"),
        "completed" => ("s.status<>'pending'", "s.decided_at DESC"),
        "all" => ("s.status='pending'", "s.source_at DESC"),
        _ => return Err(Error::invalid("Unknown section.")),
    })
}
pub const SECTIONS: &[&str] = &["needs_reply", "important", "deadlines", "waiting", "applications", "meetings", "follow_ups", "completed", "all"];

pub fn overview(conn: &Connection) -> Result<Value> {
    let mut counts = Map::new();
    for s in SECTIONS {
        let n: i64 = conn.query_row(&format!("SELECT count(*) FROM email_suggestion s JOIN email_thread t ON t.id=s.thread_id WHERE {}", section_filter(s)?.0), [], |r| r.get(0))?;
        counts.insert(s.to_string(), json!(n));
    }
    let totals = entity::rows(conn, "SELECT (SELECT count(*) FROM email_thread) AS threads, (SELECT count(*) FROM email_message) AS messages, (SELECT count(*) FROM email_thread WHERE needs_analysis=1) AS not_analyzed, (SELECT count(*) FROM email_message WHERE body_text IS NOT NULL) AS with_text", [])?;
    Ok(json!({ "counts": counts, "totals": totals[0] }))
}

pub fn suggestions(conn: &Connection, section: &str, offset: i64) -> Result<Vec<Value>> {
    let (filter, order) = section_filter(section)?;
    entity::rows(conn, &format!("{SUGGESTION} WHERE {filter} ORDER BY {order}, s.id LIMIT 60 OFFSET ?"), [offset.max(0)])
}

pub fn threads(conn: &Connection, text: &str, category: Option<&str>, offset: i64) -> Result<Vec<Value>> {
    let q = entity::fts_query(text);
    entity::rows(conn, "SELECT id, subject, person_name, person_email, last_message_at, message_count, category, reply_state, last_from_me FROM email_thread
        WHERE (?1='' OR id IN (SELECT d.entity_id FROM search_fts JOIN search_doc d ON d.doc_id=search_fts.rowid WHERE search_fts MATCH CASE WHEN ?1='' THEN 'x' ELSE ?1 END AND d.entity_kind='email_thread'))
          AND (?2 IS NULL OR category=?2) ORDER BY last_message_at DESC, id LIMIT 60 OFFSET ?3", params![q, category, offset.max(0)])
}

pub fn thread(conn: &Connection, id: &str) -> Result<Value> {
    let t = entity::rows(conn, "SELECT t.*, a.account_label FROM email_thread t JOIN integration_account a ON a.id=t.account_id WHERE t.id=?", [id])?.pop().ok_or_else(|| Error::new("not_found", "This conversation is no longer stored."))?;
    Ok(json!({
        "thread": t,
        "messages": entity::rows(conn, "SELECT id, from_name, from_email, to_json, sent_at, from_me, attachments_json, body_text FROM email_message WHERE thread_id=? ORDER BY sent_at, id", [id])?,
        "suggestions": entity::rows(conn, &format!("{SUGGESTION} WHERE s.thread_id=? ORDER BY s.status<>'pending', s.source_at DESC"), [id])?,
        "draft": conn.query_row("SELECT body FROM email_draft WHERE thread_id=?", [id], |r| r.get::<_, String>(0)).optional()?,
        "links": entity::rows(conn, "SELECT o.id, o.kind, o.title FROM email_thread t JOIN link l ON l.from_id=t.record_id OR l.to_id=t.record_id JOIN record o ON o.id = CASE WHEN l.from_id=t.record_id THEN l.to_id ELSE l.from_id END WHERE t.id=? AND o.deleted_at IS NULL", [id])?,
    }))
}

pub fn save_draft(conn: &Connection, thread: &str, body: &str) -> Result<()> {
    if body.trim().is_empty() {
        conn.execute("DELETE FROM email_draft WHERE thread_id=?", [thread])?;
    } else {
        conn.execute("INSERT INTO email_draft(thread_id,body,updated_at) VALUES(?,?,?) ON CONFLICT(thread_id) DO UPDATE SET body=excluded.body, updated_at=excluded.updated_at", params![thread, body, now_ms()])?;
    }
    Ok(())
}

/// A starting text assembled from what the message asks. It answers nothing on
/// the user's behalf: open points are left as clear gaps in square brackets.
pub fn starter_reply(conn: &Connection, thread: &str) -> Result<String> {
    let msgs = load_messages(conn, thread)?;
    let m = msgs.iter().rev().find(|m| !m.from_me).ok_or_else(|| Error::invalid("There is no message to answer in this conversation."))?;
    let name = m.from_name.clone().unwrap_or_default();
    let name = name.split_once(',').map_or(name.clone(), |(last, first)| format!("{} {last}", first.trim()));
    let mut out = format!("Dear {},\n\nThank you for your message.\n\n", if name.is_empty() { "[name]" } else { &name });
    let s = &m.signals;
    for a in &s.asks {
        match &a.item {
            Some(i) => out += &format!("Please find my {i} attached. [Attach the file, or write when you will send it]\n\n"),
            None => out += &format!("About \"{}\": [your answer]\n\n", clip(&a.sentence, 120)),
        }
    }
    if s.asks.is_empty() { out += &s.question.as_ref().map_or("[your answer]\n\n".to_string(), |q| format!("About \"{}\": [your answer]\n\n", clip(q, 120))); }
    Ok(out + "Kind regards,\n[your name]")
}

fn thread_record(conn: &Connection, thread: &str) -> Result<String> {
    let (rec, subject): (Option<String>, String) = conn.query_row("SELECT record_id, subject FROM email_thread WHERE id=?", [thread], |r| Ok((r.get(0)?, r.get(1)?)))?;
    if let Some(r) = rec { return Ok(r); }
    let id = new_id();
    conn.execute("INSERT INTO record(id,kind,title,created_at,updated_at) VALUES(?,'email_thread',?,?,?)", params![id, clip(&subject, 400), now_ms(), now_ms()])?;
    conn.execute("UPDATE email_thread SET record_id=? WHERE id=?", params![id, thread])?;
    Ok(id)
}

fn contact_for(conn: &Connection, email: Option<&str>) -> Result<Option<String>> {
    Ok(conn.query_row("SELECT contact_id FROM contact_email WHERE email_key=?", [email.unwrap_or_default()], |r| r.get(0)).optional()?)
}

/// Carries out one approved action. The user has seen and can change every value.
pub fn act(conn: &mut Connection, id: &str, action: &str, edit: &Value) -> Result<Value> {
    let tx = conn.transaction()?;
    let s = entity::rows(&tx, "SELECT * FROM email_suggestion WHERE id=?", [id])?.pop().ok_or_else(|| Error::new("not_found", "This suggestion no longer exists."))?;
    let get = |k: &str| s[k].as_str().unwrap_or_default().to_string();
    if matches!(action, "dismiss" | "review" | "reopen") {
        let (status, at) = match action { "dismiss" => ("dismissed", Some(now_ms())), "review" => ("reviewed", Some(now_ms())), _ => ("pending", None) };
        tx.execute("UPDATE email_suggestion SET status=?, decided_at=? WHERE id=?", params![status, at, id])?;
        tx.commit()?;
        return Ok(json!({}));
    }
    if tx.query_row("SELECT EXISTS(SELECT 1 FROM suggestion_result WHERE suggestion_id=? AND action=?)", [id, action], |r| r.get::<_, bool>(0))? {
        return Err(Error::new("duplicate", "You have already added this."));
    }
    let title = edit["title"].as_str().map(str::trim).filter(|t| !t.is_empty()).map_or(get("title"), String::from);
    let field = |k: &str, d: &str| -> Value { if edit.get(k).is_some() { edit[k].clone() } else { s[d].clone() } };
    let (date, time) = (field("date", "due_date"), field("time", "due_time"));
    let source = format!("From the email \"{}\": {}", tx.query_row("SELECT subject FROM email_thread WHERE id=?", [get("thread_id")], |r| r.get::<_, String>(0))?, get("evidence"));
    let key = format!("email:{}", get("fingerprint"));
    let thread = thread_record(&tx, &get("thread_id"))?;
    let map = |v: Value| match v { Value::Object(m) => m, _ => Map::new() };
    let who = contact_for(&tx, s["person_email"].as_str())?;
    let made = match action {
        "task" => entity::create(&tx, "task", &title, map(json!({"due_date": date, "due_time": time, "description": source, "status": "not_started", "origin": "gmail", "origin_record_id": thread, "dedupe_key": key, "priority": if s["is_important"] == 1 { 2 } else { 1 }})))?,
        "reminder" => {
            let d = date.as_str().ok_or_else(|| Error::invalid("Choose a day for the reminder."))?;
            crate::services::add_reminder(&tx, Some(&thread), Some(&title), d, time.as_str().unwrap_or("09:00"), Some(&key))?;
            thread.clone()
        }
        "calendar" => {
            if date.is_null() { return Err(Error::invalid("Choose a day for the event.")); }
            let end = time.as_str().and_then(|t| dates::parse_time(t).ok()).map(|(h, m)| if h < 23 { format!("{:02}:{m:02}", h + 1) } else { "23:59".into() });
            entity::create(&tx, "calendar_event", &title, map(json!({"start_date": date, "start_time": time, "end_time": end, "description": source})))?
        }
        "waiting" => entity::create(&tx, "waiting_item", &title, map(json!({"contact_id": who, "requested_date": dates::ms_to_local_date(s["source_at"].as_i64().unwrap_or(0)).to_string(), "expected_date": date,
            "follow_up_date": date.as_str().and_then(|d| d.parse::<Date>().ok()).and_then(|d| d.checked_add(2.days()).ok()).map(|d| d.to_string()), "notes_md": source, "dedupe_key": key})))?,
        "contact" => match who {
            Some(c) => c,
            None => {
                let email = get("person_email");
                if email.is_empty() { return Err(Error::invalid("This email has no sender address.")); }
                let name = edit["title"].as_str().filter(|t| !t.is_empty()).map(String::from).or(s["person_name"].as_str().map(String::from)).unwrap_or(email.clone());
                let c = entity::create(&tx, "contact", &name, Map::new())?;
                entity::set_contact_emails(&tx, &c, &[email])?;
                c
            }
        },
        "application" => {
            let app = edit["application_id"].as_str().ok_or_else(|| Error::invalid("Choose an application."))?;
            if entity::get(&tx, app)?["record_kind"] != "application" { return Err(Error::invalid("Choose an application.")); }
            app.to_string()
        }
        _ => return Err(Error::invalid("Unknown action.")),
    };
    if made != thread { entity::link(&tx, &made, &thread, "related")?; }
    tx.execute("INSERT INTO suggestion_result(suggestion_id,action,record_id,created_at) VALUES(?,?,?,?)", params![id, action, made, now_ms()])?;
    tx.execute("UPDATE email_suggestion SET status='accepted', decided_at=? WHERE id=?", params![now_ms(), id])?;
    tx.commit()?;
    Ok(json!({ "record_id": made }))
}

/// The same sentence of the same conversation becomes a task only once.
fn task_key(thread: &str, task: &Value) -> String {
    let (quote, part) = (task["quote"].as_str().unwrap_or_default(), task["part"].as_i64().unwrap_or(0));
    format!("email-ai:{}", &blake3::hash(format!("{thread}|{}|{part}", entity::normalize(quote)).as_bytes()).to_hex()[..32])
}

/// Says which of these found tasks were created before.
pub fn mark_known(conn: &Connection, thread: &str, found: &mut [Value]) -> Result<()> {
    for t in found {
        let key = task_key(thread, t);
        t["known"] = json!(conn.query_row("SELECT CASE WHEN o.deleted_at IS NULL THEN 'task' ELSE 'trash' END FROM task t JOIN record o ON o.id=t.id WHERE t.dedupe_key=?", [key], |r| r.get::<_, String>(0)).optional()?);
    }
    Ok(())
}

/// The name in the user's own sent mail, or nothing.
pub fn my_name(conn: &Connection) -> Result<String> {
    Ok(conn.query_row("SELECT from_name FROM email_message WHERE from_me=1 AND from_name<>'' ORDER BY sent_at DESC LIMIT 1", [], |r| r.get(0)).optional()?.unwrap_or_default())
}

/// Creates the tasks the user chose and could change before: all of them, or none.
pub fn add_tasks(conn: &Connection, thread: &str, tasks: &[Value]) -> Result<usize> {
    if tasks.is_empty() { return Err(Error::invalid("Choose at least one task.")); }
    let subject: String = conn.query_row("SELECT subject FROM email_thread WHERE id=?", [thread], |r| r.get(0)).optional()?.ok_or_else(|| Error::new("not_found", "This conversation is no longer stored."))?;
    let source = thread_record(conn, thread)?;
    for t in tasks {
        let (title, quote) = (t["title"].as_str().unwrap_or_default().trim(), t["quote"].as_str().unwrap_or_default());
        if title.is_empty() { return Err(Error::invalid("Give every task a name.")); }
        let key = task_key(thread, t);
        if conn.query_row("SELECT EXISTS(SELECT 1 FROM task WHERE dedupe_key=?)", [&key], |r| r.get::<_, bool>(0))? { return Err(Error::new("duplicate", format!("\"{title}\" was already created from this sentence."))); }
        let date = t["date"].as_str().filter(|d| !d.is_empty());
        let Value::Object(fields) = json!({"due_date": date, "due_time": date.and(t["time"].as_str().filter(|x| !x.is_empty())), "description": format!("From the email \"{subject}\": {quote}"), "status": "not_started", "origin": "gmail", "origin_record_id": source, "dedupe_key": key, "priority": 1}) else { continue };
        let made = entity::create(conn, "task", title, fields)?;
        entity::link(conn, &made, &source, "related")?;
    }
    Ok(tasks.len())
}

/// Removes every stored email, suggestion and draft. Tasks, events and other
/// items the user approved stay.
pub fn clear_all(conn: &mut Connection, account: &str) -> Result<()> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM search_doc WHERE entity_kind='email_thread' AND entity_id IN (SELECT id FROM email_thread WHERE account_id=?)", [account])?;
    let mut st = tx.prepare("SELECT record_id FROM email_thread WHERE account_id=? AND record_id IS NOT NULL")?;
    let records: Vec<String> = st.query_map([account], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    drop(st);
    for sql in ["DELETE FROM email_thread WHERE account_id=?", "DELETE FROM sync_cursor WHERE account_id=?", "DELETE FROM sync_run WHERE account_id=?"] { tx.execute(sql, [account])?; }
    for r in records { tx.execute("DELETE FROM record WHERE id=?", [r])?; }
    tx.commit()?;
    // Give the space back, so removed text does not linger in free pages.
    conn.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")?;
    Ok(())
}

pub fn drop_message_text(conn: &Connection) -> Result<()> {
    conn.execute("UPDATE email_message SET body_text=NULL WHERE body_text IS NOT NULL", [])?;
    conn.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const DAY: i64 = 86_400_000;
    fn today() -> Date { "2026-12-29".parse().unwrap() }
    fn noon(days_ago: i64) -> i64 { dates::to_utc_ms("2026-12-29", "12:00", &dates::local_tz()).unwrap() - days_ago * DAY }
    fn m(id: &str, me: bool, days_ago: i64, text: &str) -> Msg {
        let sent = dates::ms_to_local_date(noon(days_ago));
        Msg { id: id.into(), from_me: me, is_bulk: false, sent_at: noon(days_ago), from_name: (!me).then(|| "Ana Lee".into()), from_email: if me { "me@example.com" } else { "ana@example.edu" }.into(),
              to: vec![if me { "ana@example.edu" } else { "me@example.com" }.into()], attachments: 0, signals: signals::extract("PhD position", text, sent) }
    }
    fn kinds(v: &Verdict) -> Vec<&str> { v.drafts.iter().map(|d| d.kind).collect() }

    #[test]
    fn cv_request_until_the_cv_is_sent() {
        let ask = || m("1", false, 2, "Dear Sam, could you please send me your CV?");
        let v = analyze("PhD position", &[ask()], today());
        assert_eq!((kinds(&v), v.reply_state, v.category), (vec!["document"], "needs_reply", "academic"));
        assert_eq!(v.drafts[0].title, "Send CV to Ana Lee");
        let mut sent = m("2", true, 1, "Dear Ana, here is my CV.");
        sent.attachments = 1;
        let v = analyze("PhD position", &[ask(), sent], today());
        assert!(v.drafts.is_empty() && v.reply_state == "replied", "{v:?}");
        let v = analyze("PhD position", &[ask(), m("2", true, 1, "Dear Ana, thank you, it was nice to meet.")], today());
        assert_eq!((kinds(&v), v.drafts[0].confidence), (vec!["document"], "medium"));
    }

    #[test]
    fn examples_from_the_request() {
        let v = analyze("Role", &[m("1", false, 1, "Hi Sam, please let me know your availability for an interview for the position this week.")], today());
        assert!(kinds(&v).contains(&"reply") && kinds(&v).contains(&"application"), "{v:?}");
        let v = analyze("Data", &[m("1", false, 1, "I will send the dataset next week.")], today());
        assert_eq!((kinds(&v), v.reply_state), (vec!["waiting"], "none"));
        let v = analyze("Data", &[m("1", false, 9, "I will send the dataset next week."), m("2", false, 1, "Here is the dataset.")], today());
        assert!(!kinds(&v).contains(&"waiting"));
        let v = analyze("Programme", &[m("1", false, 1, "The application deadline is 15 January 2027.")], today());
        assert_eq!((kinds(&v), v.drafts[0].due_date.as_deref(), v.drafts[0].confidence), (vec!["deadline"], Some("2027-01-15"), "high"));
        let v = analyze("Chat", &[m("1", false, 1, "Let us meet on 7 January at 14:00.")], today());
        assert_eq!((kinds(&v), v.drafts[0].due_time.as_deref()), (vec!["meeting"], Some("14:00")));
        let v = analyze("Old", &[m("1", false, 30, "The application deadline is 5 December 2026.")], today());
        assert!(v.drafts.is_empty(), "past deadlines are not suggested");
    }

    #[test]
    fn follow_up_only_after_a_week() {
        for (days, want) in [(3, false), (8, true), (100, false)] {
            let v = analyze("Q", &[m("1", true, days, "Dear Ana, could you tell me whether the position is open?")], today());
            assert_eq!(kinds(&v).contains(&"follow_up"), want, "{days}");
        }
        let v = analyze("Q", &[m("1", true, 1, "I will send you the draft tomorrow.")], today());
        assert_eq!((kinds(&v), v.drafts[0].due_date.as_deref()), (vec!["commitment"], Some("2026-12-29")));
    }

    #[test]
    fn newsletters_never_ask_for_a_reply() {
        let mut n = m("1", false, 1, "Could you please send us your feedback? Register by 20 January 2027.");
        n.is_bulk = true;
        n.from_email = "news@shop.example".into();
        n.signals.topics.clear();
        let v = analyze("Sale", &[n], today());
        assert_eq!((v.category, v.reply_state), ("bulk", "none"));
        assert!(v.drafts.iter().all(|d| d.kind == "deadline" && d.confidence == "low" && !d.important));
    }

    #[test]
    fn stored_suggestions_follow_the_conversation_and_never_double() {
        let dir = tempfile::tempdir().unwrap();
        let mut c = crate::db::open(&dir.path().join("t.db")).unwrap();
        c.execute("INSERT INTO integration_account(id,provider,account_label,status) VALUES('a','google','me@example.com','connected')", []).unwrap();
        let now = now_ms();
        let day = dates::today();
        c.execute("INSERT INTO email_thread(id,account_id,subject,last_message_at) VALUES('t','a','PhD position',?)", [now]).unwrap();
        let put = |c: &Connection, id: &str, me: bool, at: i64, text: &str, files: &str| {
            c.execute("INSERT INTO email_message(id,thread_id,from_name,from_email,to_json,sent_at,from_me,is_bulk,attachments_json,signals_json) VALUES(?,'t',?,?,?,?,?,0,?,?)",
                params![id, (!me).then_some("Ana Lee"), if me { "me@example.com" } else { "ana@example.edu" }, "[\"x@example.com\"]", at, me, files, serde_json::to_string(&signals::extract("PhD position", text, day)).unwrap()]).unwrap();
            c.execute("UPDATE email_thread SET needs_analysis=1", []).unwrap();
        };
        put(&c, "1", false, now - 2 * DAY, "Could you please send me your CV? The application deadline is tomorrow.", "[]");
        for _ in 0..3 { c.execute("UPDATE email_thread SET needs_analysis=1", []).unwrap(); analyze_pending(&mut c, day, |_| true).unwrap(); }
        let all = suggestions(&c, "all", 0).unwrap();
        assert_eq!(all.len(), 2, "{all:?}");
        assert_eq!(overview(&c).unwrap()["counts"]["needs_reply"], 1);
        let find = |k: &str| all.iter().find(|s| s["kind"] == k).unwrap()["id"].as_str().unwrap().to_string();

        let r = act(&mut c, &find("deadline"), "task", &json!({"title": "Apply", "date": "2027-01-10"})).unwrap();
        let task = entity::get(&c, r["record_id"].as_str().unwrap()).unwrap();
        assert_eq!((task["title"].as_str(), task["due_date"].as_str(), task["origin"].as_str()), (Some("Apply"), Some("2027-01-10"), Some("gmail")));
        assert_eq!(act(&mut c, &find("deadline"), "task", &json!({})).unwrap_err().code, "duplicate");
        act(&mut c, &find("document"), "contact", &json!({})).unwrap();
        for a in ["reminder", "calendar"] { assert!(act(&mut c, &find("document"), a, &json!({})).is_err(), "no date is invented"); }
        for a in ["reminder", "calendar", "waiting"] { act(&mut c, &find("document"), a, &json!({"date": "2027-01-05"})).unwrap(); }
        assert_eq!(thread(&c, "t").unwrap()["links"].as_array().unwrap().len(), 4);
        assert_eq!(entity::detail(&c, r["record_id"].as_str().unwrap()).unwrap()["threads"][0]["id"], "t");
        assert!(starter_reply(&c, "t").unwrap().contains("Please find my CV attached"));

        act(&mut c, &find("document"), "reopen", &json!({})).unwrap();
        put(&c, "2", true, now - DAY, "Attached is my CV.", "[\"cv.pdf\"]");
        analyze_pending(&mut c, day, |_| true).unwrap();
        assert!(suggestions(&c, "all", 0).unwrap().is_empty());
        let status: String = c.query_row("SELECT status FROM email_suggestion WHERE kind='document'", [], |r| r.get(0)).unwrap();
        assert_eq!(status, "resolved");
        assert_eq!(threads(&c, "ana", None, 0).unwrap().len(), 1);
        assert_eq!(threads(&c, "", Some("academic"), 0).unwrap().len(), 1);

        clear_all(&mut c, "a").unwrap();
        assert_eq!(c.query_row("SELECT (SELECT count(*) FROM email_message)+(SELECT count(*) FROM email_suggestion)", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
        assert!(entity::get(&c, r["record_id"].as_str().unwrap()).is_ok(), "approved items stay");
        assert!(entity::search(&c, "phd", 5).unwrap().iter().all(|h| h["kind"] != "email_thread"));
    }
}
