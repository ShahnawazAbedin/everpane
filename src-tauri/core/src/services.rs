//! Everyday behaviour built on the record layer.

use crate::{dates::{self, find_dates, Rule}, db::{self, new_id, now_ms}, entity::{self, rows}, Error, Result};
use jiff::ToSpan;
use regex::Regex;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

fn map(v: Value) -> Map<String, Value> { match v { Value::Object(m) => m, _ => Map::new() } }

// ---- settings -------------------------------------------------------------

pub fn settings(conn: &Connection) -> Result<Value> {
    let mut out = Map::new();
    for r in rows(conn, "SELECT key, value_json FROM app_setting", [])? {
        out.insert(r["key"].as_str().unwrap_or_default().into(), serde_json::from_str(r["value_json"].as_str().unwrap_or("null")).unwrap_or(Value::Null));
    }
    Ok(Value::Object(out))
}
pub fn setting(conn: &Connection, key: &str) -> Result<Value> {
    let v: Option<String> = conn.query_row("SELECT value_json FROM app_setting WHERE key=?", [key], |r| r.get(0)).optional()?;
    Ok(v.and_then(|v| serde_json::from_str(&v).ok()).unwrap_or(Value::Null))
}
/// {"on": true, "from": "22:00", "to": "07:00"}
pub const QUIET: &str = "quiet_hours";
pub fn set_setting(conn: &Connection, key: &str, value: &Value) -> Result<()> {
    if key.len() > 80 || !key.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) { return Err(Error::invalid("Unknown setting.")); }
    if key == QUIET && !value.is_null() {
        let t = |k: &str| dates::parse_time(value[k].as_str().unwrap_or_default());
        if t("from")? == t("to")? { return Err(Error::invalid("Quiet hours need a different start and end.")); }
        hold(conn, now_ms())?; // what the old times held back stays explained
    }
    conn.execute("INSERT INTO app_setting(key,value_json,updated_at) VALUES(?,?,?) ON CONFLICT(key) DO UPDATE SET value_json=excluded.value_json, updated_at=excluded.updated_at", params![key, value.to_string(), now_ms()])?;
    Ok(())
}
pub fn options(conn: &Connection) -> Result<Value> {
    Ok(json!({
        "stages": rows(conn, "SELECT s.id, s.name, s.category, s.position, p.applies_to FROM pipeline_stage s JOIN pipeline p ON p.id=s.pipeline_id WHERE s.archived_at IS NULL ORDER BY p.applies_to, s.position", [])?,
        "expense_categories": rows(conn, "SELECT id, name FROM expense_category ORDER BY name='Other', name", [])?,
        "currencies": rows(conn, "SELECT code, name, minor_digits FROM currency ORDER BY code", [])?,
        "tags": rows(conn, "SELECT name FROM tag ORDER BY name", [])?,
        "time_zone": dates::local_tz(),
        "today": dates::today().to_string(),
    }))
}

// ---- home and calendar ----------------------------------------------------

pub fn home(conn: &Connection) -> Result<Value> {
    let t = dates::today();
    let (today, week) = (t.to_string(), t.checked_add(7.days()).unwrap_or(t).to_string());
    let live = "r.deleted_at IS NULL AND r.archived_at IS NULL";
    // Home shows what is still ahead. Finished items stay visible in the calendar.
    let ahead = |from: &str, to: &str| -> Result<Vec<Value>> { Ok(calendar(conn, from, to)?.into_iter().filter(|e| e["done"] != 1).collect()) };
    Ok(json!({
        "today": today,
        "tasks": rows(conn, &format!("SELECT r.id, r.title, t.status, t.priority, t.due_date, t.due_time, t.due_date < ?1 AS overdue, (SELECT title FROM record WHERE id=t.parent_id) AS main_task FROM task t JOIN record r ON r.id=t.id WHERE {live} AND t.status IN ('inbox','not_started','in_progress') AND t.due_date <= ?1 ORDER BY t.due_date, t.due_time IS NULL, t.due_time, t.priority DESC LIMIT 12"), [&today])?,
        "task_counts": rows(conn, &format!("SELECT count(*) FILTER (WHERE t.due_date < ?1) AS overdue, count(*) FILTER (WHERE t.due_date = ?1) AS today, count(*) FILTER (WHERE t.status='inbox') AS inbox FROM task t JOIN record r ON r.id=t.id WHERE {live} AND t.status IN ('inbox','not_started','in_progress')"), [&today])?[0],
        "agenda": ahead(&today, &today)?,
        "deadlines": ahead(&t.tomorrow().unwrap_or(t).to_string(), &week)?.into_iter().filter(|e| e["type"] != "calendar_event").take(8).collect::<Vec<_>>(),
        "waiting": rows(conn, &format!("SELECT r.id, r.title, w.expected_date, w.follow_up_date, w.follow_up_date <= ?1 AS due, (SELECT title FROM record WHERE id=w.contact_id) AS contact FROM waiting_item w JOIN record r ON r.id=w.id WHERE {live} AND w.status='waiting' ORDER BY coalesce(w.follow_up_date, w.expected_date, '9999') LIMIT 6"), [&today])?,
        "applications": rows(conn, &format!("SELECT r.id, r.title, s.name AS stage, a.deadline_date, a.next_action, a.next_action_date, (SELECT title FROM record WHERE id=a.organization_id) AS organization FROM application a JOIN record r ON r.id=a.id JOIN pipeline_stage s ON s.id=a.stage_id WHERE {live} AND s.category NOT IN ('rejected','withdrawn','accepted') ORDER BY coalesce(a.next_action_date, a.deadline_date, '9999') LIMIT 6"), [])?,
        "study_minutes": conn.query_row("SELECT coalesce(sum(duration_seconds),0)/60 FROM study_session WHERE state='finished' AND started_at >= ?", [dates::to_utc_ms(&today, "00:00", &dates::local_tz())?], |r| r.get::<_, i64>(0))?,
        "recent": rows(conn, "SELECT id, kind, title, updated_at FROM record WHERE deleted_at IS NULL AND kind<>'email_thread' AND NOT EXISTS (SELECT 1 FROM task t WHERE t.id=record.id AND t.parent_id IS NOT NULL) ORDER BY updated_at DESC LIMIT 6", [])?,
        "documents": crate::docs::starred(conn)?,
        "email": if conn.query_row("SELECT EXISTS(SELECT 1 FROM email_thread)", [], |r| r.get::<_, bool>(0))? { crate::email::overview(conn)?["counts"].clone() } else { Value::Null },
        "empty": conn.query_row("SELECT NOT EXISTS(SELECT 1 FROM record WHERE deleted_at IS NULL)", [], |r| r.get::<_, bool>(0))?,
    }))
}

/// What is late, due or on hold in every module, for the colours of the sidebar and
/// of Home. The counts are complete, the list holds the first ones of each kind.
pub fn attention(conn: &Connection) -> Result<Value> {
    let t = dates::today();
    let (today, week) = (t.to_string(), t.checked_add(7.days()).unwrap_or(t).to_string());
    let red = t.checked_add(settings(conn)?["urgent_days"].as_i64().unwrap_or(2).clamp(0, 7).days()).unwrap_or(t).to_string();
    let all = "WITH x(id,type,date,time,hold) AS (
        SELECT id,'task',due_date,due_time,status='waiting' FROM task WHERE status='waiting' OR (due_date<=?2 AND status IN ('inbox','not_started','in_progress'))
        UNION ALL SELECT a.id,'application',a.deadline_date,a.deadline_time,0 FROM application a JOIN pipeline_stage s ON s.id=a.stage_id WHERE a.deadline_date<=?2 AND a.applied_date IS NULL AND a.outcome IS NULL AND s.category NOT IN ('rejected','withdrawn','accepted')
        UNION ALL SELECT id,'interview',on_date,at_time,0 FROM interview WHERE on_date BETWEEN ?1 AND ?2
        UNION ALL SELECT id,'milestone',due_date,NULL,0 FROM milestone WHERE due_date<=?2 AND completed_at IS NULL
        UNION ALL SELECT id,'manuscript',deadline_date,deadline_time,0 FROM manuscript WHERE deadline_date<=?2 AND status IN ('outline','drafting','internal_review')
        UNION ALL SELECT id,'waiting_item',coalesce(follow_up_date,expected_date),NULL,coalesce(follow_up_date,expected_date,'9999')>?1 FROM waiting_item WHERE status='waiting'),
        y AS (SELECT x.*, r.title, CASE WHEN hold THEN 'hold' WHEN date<?1 THEN 'late' WHEN date=?1 THEN 'today' ELSE 'soon' END AS level FROM x JOIN record r ON r.id=x.id WHERE r.deleted_at IS NULL AND r.archived_at IS NULL)";
    let mut out = rows(conn, &format!("{all} SELECT count(*) FILTER (WHERE level='late') AS late, count(*) FILTER (WHERE level='today') AS today, count(*) FILTER (WHERE level='soon') AS soon, count(*) FILTER (WHERE level='hold') AS hold FROM y"), [&today, &week])?.remove(0);
    out["by_type"] = json!(rows(conn, &format!("{all} SELECT type, count(*) FILTER (WHERE level<>'hold' AND date<=?3) AS urgent, count(*) FILTER (WHERE level<>'hold' AND date>?3) AS soon FROM y GROUP BY type"), [&today, &week, &red])?);
    out["items"] = json!(rows(conn, &format!("{all} SELECT *, (SELECT priority FROM task WHERE id=z.id) AS priority, (SELECT m.title FROM task t JOIN record m ON m.id=t.parent_id WHERE t.id=z.id) AS main_task FROM (SELECT y.*, row_number() OVER (PARTITION BY level ORDER BY date IS NULL, date, time IS NULL, time, title) AS n FROM y) z WHERE n<=60 ORDER BY date IS NULL, date, time IS NULL, time, title"), [&today, &week])?);
    Ok(out)
}

/// Everything with a date, from every module, for one range of days.
pub fn calendar(conn: &Connection, from: &str, to: &str) -> Result<Vec<Value>> {
    dates::parse_date(from)?;
    dates::parse_date(to)?;
    rows(conn, "WITH x(id,type,date,time,end_date,end_time,done) AS (
        SELECT id,'calendar_event',start_date,start_time,end_date,end_time,status='cancelled' FROM calendar_event WHERE start_date<=?2 AND end_date>=?1
        UNION ALL SELECT id,'task',due_date,due_time,due_date,NULL,status IN ('completed','cancelled') FROM task WHERE due_date BETWEEN ?1 AND ?2
        UNION ALL SELECT id,'application',deadline_date,deadline_time,deadline_date,NULL,applied_date IS NOT NULL FROM application WHERE deadline_date BETWEEN ?1 AND ?2
        UNION ALL SELECT id,'interview',on_date,at_time,on_date,NULL,0 FROM interview WHERE on_date BETWEEN ?1 AND ?2
        UNION ALL SELECT id,'milestone',due_date,NULL,due_date,NULL,completed_at IS NOT NULL FROM milestone WHERE due_date BETWEEN ?1 AND ?2
        UNION ALL SELECT id,'manuscript',deadline_date,deadline_time,deadline_date,NULL,status IN ('submitted','published') FROM manuscript WHERE deadline_date BETWEEN ?1 AND ?2
        UNION ALL SELECT id,'waiting_item',follow_up_date,NULL,follow_up_date,NULL,status<>'waiting' FROM waiting_item WHERE follow_up_date BETWEEN ?1 AND ?2)
        SELECT x.*, r.title, (SELECT m.title FROM task t JOIN record m ON m.id=t.parent_id WHERE t.id=x.id) AS main_task FROM x JOIN record r ON r.id=x.id WHERE r.deleted_at IS NULL AND r.archived_at IS NULL ORDER BY x.date, x.time IS NOT NULL, x.time, r.title LIMIT 1500", [from, to])
}

// ---- repeating tasks ------------------------------------------------------

pub fn set_repeat(conn: &Connection, task: &str, rule: Option<&str>) -> Result<()> {
    let t = entity::get(conn, task)?;
    let old: Option<String> = conn.query_row("SELECT series_id FROM task WHERE id=?", [task], |r| r.get(0))?;
    if let Some(s) = &old { conn.execute("UPDATE task_series SET ended_at=? WHERE id=?", params![now_ms(), s])?; }
    let Some(rule) = rule.filter(|r| !r.is_empty()) else {
        conn.execute("UPDATE task SET series_id=NULL, occurrence_date=NULL WHERE id=?", [task])?;
        return Ok(());
    };
    if !t["parent_id"].is_null() { return Err(Error::invalid("A subtask cannot repeat on its own. Let its main task repeat.")); }
    Rule::parse(rule)?;
    let due = t["due_date"].as_str().ok_or_else(|| Error::invalid("Set a due date before making the task repeat."))?;
    let id = new_id();
    conn.execute("INSERT INTO task_series(id,rrule,start_date,local_time,tz,template_json) VALUES(?,?,?,?,?,'{}')", params![id, rule, due, t["due_time"].as_str(), t["due_tz"].as_str().map_or_else(dates::local_tz, String::from)])?;
    conn.execute("UPDATE task SET series_id=?, occurrence_date=? WHERE id=?", params![id, due, task])?;
    Ok(())
}

pub fn repeat_of(conn: &Connection, task: &str) -> Result<Option<String>> {
    Ok(conn.query_row("SELECT s.rrule FROM task t JOIN task_series s ON s.id=t.series_id WHERE t.id=? AND s.ended_at IS NULL", [task], |r| r.get(0)).optional()?)
}

// ---- subtasks, finishing and reopening --------------------------------------

/// The steps of a task in their own order, without those in the trash.
pub fn subtasks(conn: &Connection, task: &str) -> Result<Vec<Value>> {
    rows(conn, "SELECT r.id, r.title, t.status, t.priority, t.due_date, t.due_time FROM task t JOIN record r ON r.id=t.id WHERE t.parent_id=? AND r.deleted_at IS NULL ORDER BY t.position, r.created_at, r.id", [task])
}
pub fn order_subtasks(conn: &Connection, task: &str, ids: &[String]) -> Result<()> {
    for (i, id) in ids.iter().enumerate() { conn.execute("UPDATE task SET position=? WHERE id=? AND parent_id=?", params![i as i64 + 1, id, task])?; }
    Ok(())
}

fn over(t: &Value) -> bool { t["status"] == "completed" || t["status"] == "cancelled" }

/// Ticks a task off, or opens it again with the status it had before.
pub fn complete_task(conn: &Connection, id: &str, done: bool) -> Result<Value> {
    let before: Option<String> = conn.query_row("SELECT from_value FROM status_history WHERE record_id=? AND field='status' AND to_value IN ('completed','cancelled') ORDER BY changed_at DESC, rowid DESC LIMIT 1", [id], |r| r.get(0)).optional()?.flatten();
    let open = before.filter(|s| ["inbox", "in_progress", "waiting"].contains(&s.as_str())).unwrap_or_else(|| "not_started".into());
    update_task(conn, id, None, map(json!({"status": if done { "completed".into() } else { open }})))
}

/// Changes a task, and what has to follow when that finishes it or opens it again.
/// Returns the task, the next occurrence and the number of subtasks closed with it.
pub fn update_task(conn: &Connection, id: &str, title: Option<&str>, f: Map<String, Value>) -> Result<Value> {
    let old = entity::get(conn, id)?;
    let t = entity::update(conn, id, title, f)?;
    let closed = match (over(&old), over(&t)) { (false, true) => finish_with(conn, id, &t["status"])?, (true, false) => { reopen_with(conn, id)?; 0 } _ => 0 };
    let next = if t["status"] == "completed" && old["status"] != "completed" { next_occurrence(conn, &t)? } else { None };
    Ok(json!({"record": t, "next": next, "closed": closed}))
}

/// Closes the open subtasks and the reminders of a task that was just finished. All
/// of them carry the moment of the main task, so that undoing brings back exactly these.
fn finish_with(conn: &Connection, id: &str, status: &Value) -> Result<usize> {
    let at: i64 = conn.query_row("SELECT max(changed_at) FROM status_history WHERE record_id=? AND field='status'", [id], |r| r.get(0))?;
    let open = rows(conn, "SELECT c.id FROM task c JOIN record r ON r.id=c.id WHERE c.parent_id=? AND c.status NOT IN ('completed','cancelled') AND r.deleted_at IS NULL", [id])?;
    for c in &open {
        let c = c["id"].as_str().unwrap_or_default();
        entity::update(conn, c, None, map(json!({"status": status})))?;
        conn.execute("UPDATE status_history SET changed_at=?1 WHERE rowid=(SELECT rowid FROM status_history WHERE record_id=?2 AND field='status' ORDER BY changed_at DESC, rowid DESC LIMIT 1)", params![at, c])?;
    }
    for c in open.iter().filter_map(|c| c["id"].as_str()).chain([id]) {
        conn.execute("UPDATE reminder SET state='done', snoozed_until=NULL, updated_at=? WHERE record_id=? AND state IN ('scheduled','snoozed','notified')", params![at, c])?;
    }
    Ok(open.len())
}

fn reopen_with(conn: &Connection, id: &str) -> Result<()> {
    let at: Option<i64> = conn.query_row("SELECT max(changed_at) FROM status_history WHERE record_id=? AND field='status' AND to_value IN ('completed','cancelled')", [id], |r| r.get(0))?;
    let Some(at) = at else { return Ok(()) };
    let back = rows(conn, "SELECT c.id, h.from_value AS was FROM task c JOIN record r ON r.id=c.id JOIN status_history h ON h.record_id=c.id AND h.field='status' AND h.changed_at=?2 AND h.to_value=c.status
        WHERE c.parent_id=?1 AND c.status IN ('completed','cancelled') AND r.deleted_at IS NULL AND NOT EXISTS (SELECT 1 FROM status_history n WHERE n.record_id=c.id AND n.field='status' AND n.changed_at>?2)", params![id, at])?;
    for c in &back { entity::update(conn, c["id"].as_str().unwrap_or_default(), None, map(json!({"status": c["was"]})))?; }
    for c in back.iter().filter_map(|c| c["id"].as_str()).chain([id]) {
        conn.execute("UPDATE reminder SET state=CASE WHEN last_notified_at IS NULL THEN 'scheduled' ELSE 'notified' END, updated_at=? WHERE record_id=? AND state='done' AND updated_at=?", params![now_ms(), c, at])?;
    }
    Ok(())
}

/// A finished repeating task creates its next occurrence exactly once.
fn next_occurrence(conn: &Connection, t: &Value) -> Result<Option<String>> {
    let id = t["id"].as_str().unwrap_or_default();
    let series: Option<(String, String, String, String)> = conn.query_row("SELECT s.id, s.rrule, s.start_date, t.occurrence_date FROM task t JOIN task_series s ON s.id=t.series_id WHERE t.id=? AND s.ended_at IS NULL", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).optional()?;
    let Some((sid, rule, start, occ)) = series else { return Ok(None) };
    let Some(next) = Rule::parse(&rule)?.next_after(dates::parse_date(&start)?, dates::parse_date(&occ)?) else { return Ok(None) };
    if conn.query_row("SELECT EXISTS(SELECT 1 FROM task WHERE series_id=? AND occurrence_date=?)", params![sid, next.to_string()], |r| r.get::<_, bool>(0))? { return Ok(None); }
    let f = json!({"description": t["description"], "status": "not_started", "priority": t["priority"], "due_date": next.to_string(), "due_time": t["due_time"], "due_tz": t["due_tz"],
        "category_id": t["category_id"], "estimate_minutes": t["estimate_minutes"], "series_id": sid, "occurrence_date": next.to_string()});
    let new = entity::create(conn, "task", t["title"].as_str().unwrap_or("Task"), map(f))?;
    let copy_tags = |from: &str, to: &str| conn.execute("INSERT INTO record_tag(record_id,tag_id) SELECT ?, tag_id FROM record_tag WHERE record_id=?", [to, from]);
    copy_tags(id, &new)?;
    // The steps come along, open again. Their own days move by the same distance.
    let days = dates::parse_date(&occ)?.until(next).map_err(|e| Error::invalid(e.to_string()))?;
    for s in subtasks(conn, id)? {
        let s = entity::get(conn, s["id"].as_str().unwrap_or_default())?;
        let due = s["due_date"].as_str().map(dates::parse_date).transpose()?.and_then(|d| d.checked_add(days).ok()).map(|d| d.to_string());
        let f = json!({"description": s["description"], "status": "not_started", "priority": s["priority"], "due_date": due, "due_time": s["due_time"], "due_tz": s["due_tz"],
            "category_id": s["category_id"], "estimate_minutes": s["estimate_minutes"], "parent_id": new, "position": s["position"]});
        let c = entity::create(conn, "task", s["title"].as_str().unwrap_or("Subtask"), map(f))?;
        copy_tags(s["id"].as_str().unwrap_or_default(), &c)?;
    }
    Ok(Some(new))
}

// ---- reminders and notifications -------------------------------------------

pub fn add_reminder(conn: &Connection, record: Option<&str>, title: Option<&str>, date: &str, time: &str, key: Option<&str>) -> Result<String> {
    let tz = dates::local_tz();
    let at = dates::to_utc_ms(date, time, &tz)?;
    if record.is_none() && title.is_none_or(|t| t.trim().is_empty()) { return Err(Error::invalid("Say what the reminder is for.")); }
    let id = new_id();
    conn.execute("INSERT INTO reminder(id,record_id,title,local_date,local_time,tz,fire_at,dedupe_key,created_at,updated_at) VALUES(?,?,?,?,?,?,?,?,?,?)", params![id, record, title, date, time, tz, at, key, now_ms(), now_ms()])?;
    Ok(id)
}

pub fn reminders(conn: &Connection, scope: &str) -> Result<Vec<Value>> {
    let filter = match scope { "past" => "m.state IN ('done','dismissed','cancelled','missed') ORDER BY m.updated_at DESC", _ => "m.state IN ('scheduled','snoozed','notified') ORDER BY coalesce(m.snoozed_until, m.fire_at)" };
    rows(conn, &format!("SELECT m.id, m.record_id, coalesce(m.title, r.title) AS title, r.kind, m.local_date, m.local_time, m.state, m.snoozed_until, coalesce(m.snoozed_until, m.fire_at) AS at FROM reminder m LEFT JOIN record r ON r.id=m.record_id WHERE (r.id IS NULL OR r.deleted_at IS NULL) AND {filter} LIMIT 300"), [])
}

pub fn reminder_action(conn: &Connection, id: &str, action: &str, minutes: i64) -> Result<()> {
    let until = now_ms() + minutes.clamp(1, 60 * 24 * 30) * 60_000;
    let n = match action {
        "snooze" => conn.execute("UPDATE reminder SET state='snoozed', snoozed_until=?, updated_at=? WHERE id=?", params![until, now_ms(), id])?,
        "done" | "dismiss" => conn.execute("UPDATE reminder SET state=?, snoozed_until=NULL, updated_at=? WHERE id=?", params![if action == "done" { "done" } else { "dismissed" }, now_ms(), id])?,
        "delete" => conn.execute("DELETE FROM reminder WHERE id=?", [id])?,
        _ => return Err(Error::invalid("Unknown action.")),
    };
    if n == 0 { return Err(Error::new("not_found", "This reminder no longer exists.")); }
    if action != "delete" {
        conn.execute("INSERT INTO reminder_event(id,reminder_id,event,snoozed_until,at) VALUES(?,?,?,?,?)", params![new_id(), id, match action { "snooze" => "snoozed", "done" => "completed", _ => "dismissed" }, (action == "snooze").then_some(until), now_ms()])?;
        conn.execute("UPDATE notification SET read_at=coalesce(read_at,?) WHERE reminder_id=?", params![now_ms(), id])?;
    }
    Ok(())
}

/// The end of the quiet hours, if `now` lies inside them.
fn quiet_until(conn: &Connection, now: i64) -> Result<Option<i64>> {
    let q = setting(conn, QUIET)?;
    match (q["on"] == json!(true), q["from"].as_str(), q["to"].as_str()) {
        (true, Some(from), Some(to)) => dates::quiet_end(now, from, to, &dates::local_tz()),
        _ => Ok(None),
    }
}

/// Notes which due reminders the quiet hours keep back. Returns whether they are on now.
fn hold(conn: &Connection, now: i64) -> Result<bool> {
    if quiet_until(conn, now)?.is_none() { return Ok(false); }
    for m in rows(conn, "SELECT m.id FROM reminder m WHERE m.state IN ('scheduled','snoozed') AND coalesce(m.snoozed_until, m.fire_at) <= ?1
        AND NOT EXISTS (SELECT 1 FROM reminder_event e WHERE e.reminder_id=m.id AND e.event='held_quiet_hours' AND e.at >= coalesce(m.snoozed_until, m.fire_at))", [now])? {
        conn.execute("INSERT INTO reminder_event(id,reminder_id,event,at) VALUES(?,?,'held_quiet_hours',?)", params![new_id(), m["id"].as_str(), now])?;
    }
    Ok(true)
}

/// When the scheduler must wake up next. None means it can sleep.
pub fn next_due(conn: &Connection, now: i64) -> Result<Option<i64>> {
    let next: Option<i64> = conn.query_row("SELECT min(coalesce(m.snoozed_until, m.fire_at)) FROM reminder m LEFT JOIN record r ON r.id=m.record_id WHERE m.state IN ('scheduled','snoozed') AND (r.id IS NULL OR r.deleted_at IS NULL)", [], |r| r.get(0))?;
    Ok(match (next, quiet_until(conn, now)?) { (Some(n), Some(end)) => Some(n.max(end)), _ => next })
}

/// Turns due reminders into notifications. Each reminder time notifies once, also
/// when the PC was off or asleep at that moment. During the quiet hours nothing
/// appears: the reminders keep their state and come when the quiet hours end.
pub fn fire_due(conn: &mut Connection, now: i64) -> Result<Vec<Value>> {
    let tx = conn.transaction()?;
    if hold(&tx, now)? { tx.commit()?; return Ok(vec![]); }
    let due = rows(&tx, "SELECT m.id, m.record_id, coalesce(m.title, r.title) AS title, coalesce(m.snoozed_until, m.fire_at) AS at, r.kind,
        EXISTS(SELECT 1 FROM reminder_event e WHERE e.reminder_id=m.id AND e.event='held_quiet_hours' AND e.at >= coalesce(m.snoozed_until, m.fire_at)) AS held
        FROM reminder m LEFT JOIN record r ON r.id=m.record_id WHERE m.state IN ('scheduled','snoozed') AND coalesce(m.snoozed_until, m.fire_at) <= ? AND (r.id IS NULL OR r.deleted_at IS NULL) ORDER BY 4 LIMIT 100", [now])?;
    let mut out = vec![];
    for d in due {
        let (id, at) = (d["id"].as_str().unwrap_or_default(), d["at"].as_i64().unwrap_or(now));
        let late = (now - at) / 60_000;
        // The scheduler sleeps through the quiet hours, so the time itself counts as well.
        let body = if d["held"] == 1 || quiet_until(&tx, at)?.is_some() {
            let ((day, time), (today, _)) = (dates::ms_to_local(at), dates::ms_to_local(now));
            format!("Planned for {time}{}, during your quiet hours.", if day == today { String::new() } else if Some(&day) == dates::parse_date(&today)?.yesterday().ok().map(|d| d.to_string()).as_ref() { " yesterday".into() } else { format!(" on {day}") })
        } else if late >= 5 { format!("This was due {} ago, while Everpane was not running.", if late < 60 { format!("{late} minutes") } else if late < 2880 { format!("{} hours", late / 60) } else { format!("{} days", late / 1440) }) } else { String::new() };
        tx.execute("UPDATE reminder SET state='notified', snoozed_until=NULL, last_notified_at=?, updated_at=? WHERE id=?", params![now, now, id])?;
        tx.execute("INSERT INTO reminder_event(id,reminder_id,event,at) VALUES(?,?,'notified',?)", params![new_id(), id, now])?;
        let n = tx.execute("INSERT OR IGNORE INTO notification(id,category,record_id,reminder_id,title,body,dedupe_key,created_at) VALUES(?,'reminder',?,?,?,?,?,?)", params![new_id(), d["record_id"].as_str(), id, d["title"].as_str(), body, format!("{id}:{at}"), now])?;
        if n > 0 { out.push(json!({"id": id, "title": d["title"], "body": body, "record_id": d["record_id"], "kind": d["kind"]})); }
    }
    tx.commit()?;
    Ok(out)
}

/// Many reminders at one moment, such as after a night, become one message.
pub fn together(fired: Vec<Value>) -> Vec<Value> {
    if fired.len() <= 3 { return fired; }
    let names: Vec<&str> = fired.iter().take(3).filter_map(|f| f["title"].as_str()).collect();
    vec![json!({"title": format!("{} reminders are due", fired.len()), "body": format!("{} and {} more", names.join(", "), fired.len() - 3), "count": fired.len()})]
}

pub fn notifications(conn: &Connection) -> Result<Vec<Value>> {
    rows(conn, "SELECT n.id, n.category, n.record_id, n.reminder_id, n.title, n.body, n.created_at, n.read_at, r.kind, m.state FROM notification n LEFT JOIN record r ON r.id=n.record_id LEFT JOIN reminder m ON m.id=n.reminder_id WHERE n.dismissed_at IS NULL ORDER BY n.created_at DESC LIMIT 80", [])
}
pub fn notification_action(conn: &Connection, id: Option<&str>, action: &str) -> Result<()> {
    let col = match action { "read" => "read_at", "dismiss" => "dismissed_at", _ => return Err(Error::invalid("Unknown action.")) };
    conn.execute(&format!("UPDATE notification SET {col}=coalesce({col},?1), read_at=coalesce(read_at,?1) WHERE ?2 IS NULL OR id=?2"), params![now_ms(), id])?;
    Ok(())
}

// ---- stages of applications -----------------------------------------------

/// What a stage stands for. The name is free; this decides the colour and what still counts as open.
const STAGE_KINDS: &[&str] = &["lead", "preparing", "submitted", "interview", "offer", "accepted", "rejected", "withdrawn"];

#[derive(serde::Deserialize)]
pub struct Stage { pub id: Option<String>, pub name: String, pub category: String }

fn application_pipeline(conn: &Connection, applies: &str) -> Result<String> {
    if !applies.starts_with("application_") { return Err(Error::invalid("Only the stages of applications can be changed.")); }
    conn.query_row("SELECT id FROM pipeline WHERE applies_to=? AND is_default=1", [applies], |r| r.get(0)).optional()?.ok_or_else(|| Error::invalid("Only the stages of applications can be changed."))
}

/// The stages in their order, and how many applications are in each. Those in the
/// archive and in the trash count too, because they can come back.
pub fn stages(conn: &Connection, applies: &str) -> Result<Vec<Value>> {
    rows(conn, "SELECT s.id, s.name, s.category, (SELECT count(*) FROM application a WHERE a.stage_id=s.id) AS used FROM pipeline_stage s WHERE s.pipeline_id=? AND s.archived_at IS NULL ORDER BY s.position", [application_pipeline(conn, applies)?])
}

/// Replaces the list of stages. `moves` says for each removed stage in which place of
/// the new list its applications go. Without it, a stage in use cannot be removed.
pub fn save_stages(conn: &Connection, applies: &str, wanted: &[Stage], moves: &std::collections::HashMap<String, usize>) -> Result<()> {
    let pipeline = application_pipeline(conn, applies)?;
    let present = stages(conn, applies)?;
    let text = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    if wanted.is_empty() || wanted.len() > 30 { return Err(Error::invalid("Keep between 1 and 30 stages.")); }
    let (mut names, mut kept) = (std::collections::HashSet::new(), std::collections::HashSet::new());
    for s in wanted {
        let name = s.name.trim();
        if name.is_empty() { return Err(Error::invalid("Every stage needs a name.")); }
        if name.chars().count() > 40 { return Err(Error::invalid("The name of a stage can have 40 characters at most.")); }
        if !names.insert(name.to_lowercase()) { return Err(Error::invalid(format!("There are two stages with the name \"{name}\"."))); }
        if !STAGE_KINDS.contains(&s.category.as_str()) { return Err(Error::invalid("Choose what the stage stands for.")); }
        if let Some(id) = &s.id {
            if !present.iter().any(|p| p["id"] == id.as_str()) || !kept.insert(id.clone()) { return Err(Error::invalid("The stages have changed meanwhile. Open them again.")); }
        }
    }
    let gone: Vec<&Value> = present.iter().filter(|p| !kept.contains(&text(p, "id"))).collect();
    for g in &gone {
        if g["used"].as_i64().unwrap_or(0) > 0 && !moves.get(&text(g, "id")).is_some_and(|to| *to < wanted.len()) { return Err(Error::new("stage_used", format!("Choose where the applications in \"{}\" go.", text(g, "name")))); }
    }
    // Names are unique in the database, also in between. So that two can be exchanged,
    // every present name makes room first.
    conn.execute("UPDATE pipeline_stage SET name=id WHERE pipeline_id=?", [&pipeline])?;
    let mut ids = vec![];
    for (at, s) in wanted.iter().enumerate() {
        let id = s.id.clone().unwrap_or_else(new_id);
        conn.execute("INSERT INTO pipeline_stage(id,pipeline_id,name,position,category) VALUES(?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET name=excluded.name, position=excluded.position, category=excluded.category", params![id, pipeline, s.name.trim(), at as i64, s.category])?;
        ids.push(id);
    }
    let now = now_ms();
    let mut touched = vec![];
    for g in &gone {
        let from = text(g, "id");
        if let Some(to) = moves.get(&from).and_then(|i| ids.get(*i).map(|id| (id, wanted[*i].name.trim()))) {
            for a in rows(conn, "SELECT id FROM application WHERE stage_id=?", [&from])? {
                let a = text(&a, "id");
                conn.execute("INSERT INTO status_history(id,record_id,field,from_value,to_value,changed_at) VALUES(?,?,'stage',?,?,?)", params![new_id(), a, text(g, "name"), to.1, now])?;
                touched.push(a);
            }
            conn.execute("UPDATE application SET stage_id=? WHERE stage_id=?", params![to.0, from])?;
        }
        conn.execute("DELETE FROM pipeline_stage WHERE id=?", [&from])?;
    }
    // The search also knows the names of stages.
    for p in present.iter().filter(|p| wanted.iter().any(|w| w.id.as_deref() == p["id"].as_str() && p["name"] != w.name.trim())) {
        touched.extend(rows(conn, "SELECT id FROM application WHERE stage_id=?", [&text(p, "id")])?.iter().map(|a| text(a, "id")));
    }
    for id in touched { entity::index(conn, &id)?; }
    entity::log(conn, None, "changed", "Changed the stages of applications")
}

// ---- quick capture --------------------------------------------------------

/// Reads one typed line. The result is shown to the user before it is saved.
pub fn parse_capture(text: &str, now: jiff::civil::DateTime) -> Value {
    let today = now.date();
    let mut rest = text.trim().to_string();
    let mut kind = "task";
    let lower = rest.to_lowercase();
    for (prefix, k) in [("note:", "note"), ("event:", "calendar_event"), ("waiting:", "waiting_item"), ("remind me to ", "reminder"), ("remind me ", "reminder"), ("reminder:", "reminder"), ("contact:", "contact"), ("task:", "task"), ("todo:", "task")] {
        if lower.starts_with(prefix) { kind = k; rest = rest.chars().skip(prefix.chars().count()).collect::<String>().trim().into(); break; }
    }
    let (mut tags, mut priority, mut words) = (vec![], None, vec![]);
    for w in rest.split_whitespace() {
        match w {
            w if w.len() > 1 && w.starts_with('#') && !w[1..].chars().all(|c| c.is_ascii_digit()) => tags.push(w[1..].trim_end_matches([',', '.']).to_string()),
            "!urgent" | "!!!" => priority = Some(3),
            "!high" | "!!" => priority = Some(2),
            "!low" => priority = Some(0),
            _ => words.push(w),
        }
    }
    rest = words.join(" ");
    let (mut date, mut time, mut note, mut spans) = (None, None, None, vec![]);
    if !matches!(kind, "note" | "contact") {
        if let Some(f) = find_dates(&rest, today).into_iter().next() {
            spans.push(f.day_at);
            spans.extend(f.time_at);
            (date, time, note) = (Some(f.date), f.time, f.note);
        }
        // The time can stand far from the day, or alone.
        if time.is_none() {
            let alone = dates::find_times(&rest).into_iter().find(|t| !spans.iter().any(|s| t.0 < s.1 && s.0 < t.1) && (matches!(kind, "reminder" | "calendar_event") || LEAD.is_match(&rest[..t.0])));
            if let Some((a, b, t)) = alone {
                spans.push((a, b));
                if date.is_none() {
                    // Which day is meant is a guess, and the preview says so.
                    let past = dates::parse_time(&t).is_ok_and(|(h, m)| (h, m) <= (now.hour(), now.minute()));
                    date = Some(if past { today.tomorrow().unwrap_or(today) } else { today }.to_string());
                    note = Some(if past { "Only a time was written, and it has passed today. Tomorrow is assumed." } else { "Only a time was written. Today is assumed." }.to_string());
                }
                time = Some(t);
            }
        }
    }
    let mut title = rest.clone();
    spans.sort_unstable();
    for (a, b) in spans.iter().rev() {
        let from = LEAD.find(&title[..*a]).map_or(*a, |m| m.start());
        title.replace_range(from..*b, " ");
    }
    if !spans.is_empty() {
        title = GAPS.replace_all(&title.split_whitespace().collect::<Vec<_>>().join(" "), "$1").trim_matches([',', ' ', '-', ';', ':']).to_string();
        if kind == "reminder" { for w in ["to ", "about ", "that "] { if let Some(t) = title.strip_prefix(w) { title = t.trim().into(); break; } } }
    }
    if title.trim_matches('.').is_empty() { title = rest; }
    json!({"kind": kind, "title": title, "date": date, "time": time, "note": note, "tags": tags, "priority": priority})
}
/// The small words that lead to a day or a time and make no sense without it.
static LEAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:\b(?:by|on|at|due|before|until|for|from)\s+(?:the\s+)?)+$").expect("valid pattern"));
/// Commas that stand next to each other, or alone after a space, once a day is taken out.
static GAPS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:\s*,)*\s*([,.;!?])").expect("valid pattern"));

pub fn save_capture(conn: &Connection, c: &Value) -> Result<Value> {
    let (kind, title, date, time) = (c["kind"].as_str().unwrap_or("task"), c["title"].as_str().unwrap_or_default(), &c["date"], &c["time"]);
    let id = match kind {
        "reminder" => {
            let d = date.as_str().map_or_else(|| dates::today().to_string(), String::from);
            let t = time.as_str().unwrap_or("09:00");
            if dates::to_utc_ms(&d, t, &dates::local_tz())? < now_ms() { return Err(Error::invalid("This time has already passed. Choose a later time.")); }
            add_reminder(conn, None, Some(title), &d, t, None)?;
            return Ok(json!({"kind": "reminder"}));
        }
        "task" => entity::create(conn, "task", title, map(json!({"due_date": date, "due_time": if date.is_null() { &Value::Null } else { time }, "priority": c["priority"].as_i64().unwrap_or(1), "origin": "quick_capture", "status": if date.is_null() { "inbox" } else { "not_started" }})))?,
        "calendar_event" => entity::create(conn, kind, title, map(json!({"start_date": date, "start_time": time})))?,
        "waiting_item" => entity::create(conn, kind, title, map(json!({"expected_date": date})))?,
        "note" | "contact" => entity::create(conn, kind, title, Map::new())?,
        _ => return Err(Error::invalid("Unknown type.")),
    };
    let tags: Vec<String> = c["tags"].as_array().into_iter().flatten().filter_map(|t| t.as_str().map(String::from)).collect();
    if !tags.is_empty() { entity::set_tags(conn, &id, &tags)?; }
    Ok(json!({"kind": kind, "id": id}))
}

// ---- study ----------------------------------------------------------------

fn session_seconds(conn: &Connection, id: &str) -> Result<i64> {
    Ok(conn.query_row("SELECT coalesce(sum(coalesce(ended_at,?1)-started_at),0)/1000 FROM study_segment WHERE session_id=?2", params![now_ms(), id], |r| r.get(0))?)
}
pub fn study_current(conn: &Connection) -> Result<Value> {
    let Some(mut s) = rows(conn, "SELECT s.id, s.state, s.topic_id, s.subject_id, s.path_id, s.started_at, (SELECT title FROM record WHERE id=coalesce(s.topic_id,s.subject_id,s.path_id)) AS title FROM study_session s WHERE s.state IN ('running','paused') LIMIT 1", [])?.pop() else { return Ok(Value::Null) };
    s["seconds"] = json!(session_seconds(conn, s["id"].as_str().unwrap_or_default())?);
    Ok(s)
}
pub fn study_action(conn: &Connection, action: &str, record: Option<&str>, notes: Option<&str>) -> Result<Value> {
    let now = now_ms();
    let open: Option<(String, String)> = conn.query_row("SELECT id, state FROM study_session WHERE state IN ('running','paused')", [], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
    let end = |id: &str| conn.execute("UPDATE study_segment SET ended_at=? WHERE session_id=? AND ended_at IS NULL", params![now, id]);
    match (action, open) {
        ("start", Some(_)) => return Err(Error::invalid("A study session is already running.")),
        ("start", None) => {
            let r = record.map(|r| entity::get(conn, r)).transpose()?.unwrap_or(Value::Null);
            let of = |k: &str| if r["record_kind"] == k { r["id"].as_str().map(String::from) } else { None };
            let (topic, subject, path) = (of("topic"), of("subject").or(r["subject_id"].as_str().map(String::from)), of("learning_path").or(r["path_id"].as_str().map(String::from)));
            let id = new_id();
            conn.execute("INSERT INTO study_session(id,path_id,subject_id,topic_id,state,started_at) VALUES(?,?,?,?,'running',?)", params![id, path, subject, topic, now])?;
            conn.execute("INSERT INTO study_segment(session_id,started_at) VALUES(?,?)", params![id, now])?;
        }
        (_, None) => return Err(Error::invalid("No study session is running.")),
        ("pause", Some((id, _))) => { end(&id)?; conn.execute("UPDATE study_session SET state='paused' WHERE id=?", [id])?; }
        ("resume", Some((id, s))) => if s == "paused" {
            conn.execute("INSERT INTO study_segment(session_id,started_at) VALUES(?,?)", params![id, now])?;
            conn.execute("UPDATE study_session SET state='running' WHERE id=?", [id])?;
        },
        ("finish", Some((id, _))) => {
            end(&id)?;
            let secs = session_seconds(conn, &id)?;
            conn.execute("UPDATE study_session SET state='finished', finished_at=?, duration_seconds=?, notes_md=? WHERE id=?", params![now, secs, notes, id])?;
        }
        ("discard", Some((id, _))) => { end(&id)?; conn.execute("UPDATE study_session SET state='discarded', finished_at=? WHERE id=?", params![now, id])?; }
        _ => return Err(Error::invalid("Unknown action.")),
    }
    study_current(conn)
}
pub fn study_stats(conn: &Connection) -> Result<Value> {
    let today = dates::today();
    let from = today.checked_sub(27.days()).unwrap_or(today);
    let mut days: Vec<Value> = vec![];
    let sessions = rows(conn, "SELECT started_at, duration_seconds FROM study_session WHERE state='finished' AND started_at >= ?", [dates::to_utc_ms(&from.to_string(), "00:00", &dates::local_tz())?])?;
    let mut d = from;
    while d <= today {
        let secs: i64 = sessions.iter().filter(|s| dates::ms_to_local_date(s["started_at"].as_i64().unwrap_or(0)) == d).filter_map(|s| s["duration_seconds"].as_i64()).sum();
        days.push(json!({"date": d.to_string(), "minutes": secs / 60}));
        d = d.tomorrow().unwrap_or(d);
    }
    Ok(json!({
        "days": days,
        "sessions": rows(conn, "SELECT s.id, s.started_at, s.duration_seconds, s.notes_md, (SELECT title FROM record WHERE id=coalesce(s.topic_id,s.subject_id,s.path_id)) AS title FROM study_session s WHERE s.state='finished' ORDER BY s.started_at DESC LIMIT 30", [])?,
        "subjects": rows(conn, "SELECT r.id, r.kind, r.title, (SELECT count(*) FROM topic t JOIN record x ON x.id=t.id WHERE x.deleted_at IS NULL AND (t.subject_id=r.id OR t.path_id=r.id)) AS topics,
            (SELECT count(*) FROM topic t JOIN record x ON x.id=t.id WHERE x.deleted_at IS NULL AND (t.subject_id=r.id OR t.path_id=r.id) AND t.status IN ('completed','mastered')) AS done,
            (SELECT coalesce(sum(duration_seconds),0)/60 FROM study_session s WHERE s.state='finished' AND (s.subject_id=r.id OR s.path_id=r.id)) AS minutes
            FROM record r WHERE r.kind IN ('subject','learning_path') AND r.deleted_at IS NULL AND r.archived_at IS NULL ORDER BY r.updated_at DESC LIMIT 100", [])?,
    }))
}

// ---- spending -------------------------------------------------------------

/// Totals stay separate for each currency. Nothing is converted by guesswork.
pub fn spending(conn: &Connection, month: &str) -> Result<Value> {
    dates::parse_date(&format!("{month}-01"))?;
    let live = "r.deleted_at IS NULL AND substr(e.spent_date,1,7)=?";
    Ok(json!({
        "totals": rows(conn, &format!("SELECT e.currency_code, c.minor_digits, sum(e.amount_minor) AS total, count(*) AS count FROM expense e JOIN record r ON r.id=e.id JOIN currency c ON c.code=e.currency_code WHERE {live} GROUP BY 1 ORDER BY 4 DESC"), [month])?,
        "categories": rows(conn, &format!("SELECT e.currency_code, c.minor_digits, g.name, g.id, sum(e.amount_minor) AS total FROM expense e JOIN record r ON r.id=e.id JOIN currency c ON c.code=e.currency_code JOIN expense_category g ON g.id=e.category_id WHERE {live} GROUP BY 1,4 ORDER BY 1, total DESC"), [month])?,
        "budgets": rows(conn, "SELECT b.id, b.limit_minor, b.currency_code, c.minor_digits, b.category_id, (SELECT name FROM expense_category WHERE id=b.category_id) AS category,
            (SELECT coalesce(sum(e.amount_minor),0) FROM expense e JOIN record r ON r.id=e.id WHERE r.deleted_at IS NULL AND substr(e.spent_date,1,7)=?1 AND e.currency_code=b.currency_code AND (b.category_id IS NULL OR e.category_id=b.category_id)) AS spent
            FROM budget b JOIN currency c ON c.code=b.currency_code WHERE b.start_month<=?1 AND (b.end_month IS NULL OR b.end_month>=?1) ORDER BY b.category_id IS NOT NULL", [month])?,
    }))
}
pub fn set_budget(conn: &Connection, category: Option<&str>, currency: &str, limit: i64, month: &str) -> Result<()> {
    conn.execute("DELETE FROM budget WHERE currency_code=? AND category_id IS ?", params![currency, category])?;
    if limit > 0 { conn.execute("INSERT INTO budget(id,category_id,limit_minor,currency_code,start_month) VALUES(?,?,?,?,?)", params![new_id(), category, limit, currency, month])?; }
    Ok(())
}

// ---- project progress and checklists ---------------------------------------

pub fn progress(conn: &Connection, project: &str) -> Result<Value> {
    Ok(rows(conn, "SELECT (SELECT count(*) FROM milestone m JOIN record r ON r.id=m.id WHERE (m.project_id=?1 OR m.path_id=?1) AND r.deleted_at IS NULL) AS milestones,
        (SELECT count(*) FROM milestone m JOIN record r ON r.id=m.id WHERE (m.project_id=?1 OR m.path_id=?1) AND r.deleted_at IS NULL AND m.completed_at IS NOT NULL) AS milestones_done,
        (SELECT count(*) FROM task t JOIN record r ON r.id=t.id JOIN link l ON (l.from_id=t.id AND l.to_id=?1) OR (l.to_id=t.id AND l.from_id=?1) WHERE r.deleted_at IS NULL AND t.status<>'cancelled') AS tasks,
        (SELECT count(*) FROM task t JOIN record r ON r.id=t.id JOIN link l ON (l.from_id=t.id AND l.to_id=?1) OR (l.to_id=t.id AND l.from_id=?1) WHERE r.deleted_at IS NULL AND t.status='completed') AS tasks_done", [project])?.remove(0))
}
pub fn requirements(conn: &Connection, app: &str) -> Result<Vec<Value>> {
    rows(conn, "SELECT id, name, status, is_required, due_date FROM application_requirement WHERE application_id=? ORDER BY position, name", [app])
}
pub fn set_requirement(conn: &Connection, app: &str, name: &str, status: Option<&str>) -> Result<()> {
    let name = name.trim();
    if name.is_empty() { return Err(Error::invalid("Give the document a name.")); }
    match status {
        Some("remove") => conn.execute("DELETE FROM application_requirement WHERE application_id=? AND name=?", [app, name])?,
        s => conn.execute("INSERT INTO application_requirement(id,application_id,name,status,position) VALUES(?1,?2,?3,?4,(SELECT coalesce(max(position),0)+1 FROM application_requirement WHERE application_id=?2)) ON CONFLICT(application_id,name) DO UPDATE SET status=excluded.status", params![new_id(), app, name, s.unwrap_or("needed")])?,
    };
    Ok(())
}

// ---- data safety ----------------------------------------------------------

/// Subtasks that went together with their main task are not listed separately.
/// `parts` names everything that a permanent removal takes along.
pub fn trash(conn: &Connection) -> Result<Vec<Value>> {
    let mut all = rows(conn, "SELECT r.id, r.kind, r.title, r.deleted_at, (SELECT title FROM record WHERE id=t.parent_id) AS main_task FROM record r LEFT JOIN task t ON t.id=r.id
        WHERE r.deleted_at IS NOT NULL AND NOT EXISTS (SELECT 1 FROM record m WHERE m.id=t.parent_id AND m.deleted_at=r.deleted_at) ORDER BY r.deleted_at DESC LIMIT 500", [])?;
    for r in &mut all { let p = entity::parts(conn, r["id"].as_str().unwrap_or_default())?; r["parts"] = json!(p); }
    Ok(all)
}
pub fn activity(conn: &Connection) -> Result<Vec<Value>> { rows(conn, "SELECT a.id, a.record_id, a.action, a.summary, a.at, r.kind FROM activity_log a LEFT JOIN record r ON r.id=a.record_id ORDER BY a.at DESC LIMIT 200", []) }

pub fn sha256(path: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    std::io::copy(&mut std::fs::File::open(path)?, &mut h)?;
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
pub fn note_backup(conn: &Connection, path: &Path, kind: &str, size: u64, sum: &str) -> Result<()> {
    conn.execute("INSERT INTO backup_entry(id,path,kind,size_bytes,sha256,schema_version,app_version,verified_at,created_at) VALUES(?,?,?,?,?,?,?,?,?)", params![new_id(), path.to_string_lossy(), kind, size as i64, sum, db::schema_version(), env!("CARGO_PKG_VERSION"), now_ms(), now_ms()])?;
    Ok(())
}
/// The database only. `backup.rs` adds the stored documents.
pub fn backup(conn: &Connection, dir: &Path, kind: &str) -> Result<Value> {
    let stamp = jiff::ZonedDateTime::now().strftime("%Y-%m-%d %H-%M-%S").to_string();
    let path = db::unique_path(&dir.join(format!("Everpane {stamp}.everpanebackup")));
    let (size, _) = db::backup_to(conn, &path)?;
    note_backup(conn, &path, kind, size, &sha256(&path)?)?;
    Ok(json!({"path": path.to_string_lossy(), "size": size, "documents": 0, "missing": []}))
}
pub fn backups(conn: &Connection) -> Result<Vec<Value>> {
    let mut v = rows(conn, "SELECT id, path, kind, size_bytes, created_at FROM backup_entry ORDER BY created_at DESC LIMIT 50", [])?;
    for b in &mut v { let ok = Path::new(b["path"].as_str().unwrap_or_default()).exists(); b["exists"] = json!(ok); }
    Ok(v)
}
/// Replaces the data. The caller has saved the present data before.
pub fn restore(conn: &mut Connection, file: &Path) -> Result<()> {
    // The list of backups describes files on this PC, not the restored content.
    // Without this step the copy made a moment ago could not be found again.
    let list = rows(conn, "SELECT * FROM backup_entry", [])?;
    db::restore_from(conn, file)?;
    let tx = conn.transaction()?;
    for b in list {
        let (t, n) = (|k: &str| b[k].as_str().map(String::from), |k: &str| b[k].as_i64());
        tx.execute("INSERT OR IGNORE INTO backup_entry(id,path,kind,size_bytes,sha256,schema_version,app_version,verified_at,created_at) VALUES(?,?,?,?,?,?,?,?,?)", params![t("id"), t("path"), t("kind"), n("size_bytes"), t("sha256"), n("schema_version"), t("app_version"), n("verified_at"), n("created_at")])?;
    }
    // Data from before version 0.5.0 still carries the app's earlier name.
    tx.execute("UPDATE calendar SET name='Everpane' WHERE name='LifeOS' AND direction='local'", [])?;
    tx.commit()?;
    Ok(())
}

/// A readable copy of everything, for use outside Everpane. Contains no sign-ins.
pub fn export_json(conn: &Connection, dir: &Path) -> Result<PathBuf> {
    let mut out = Map::new();
    for k in entity::KINDS {
        let (mut all, mut offset) = (vec![], 0);
        loop {
            let page = entity::list(conn, &entity::Query { kind: k.name.into(), limit: Some(1000), offset, sort: Some("created_at".into()), ..Default::default() })?;
            let Value::Array(r) = page["rows"].clone() else { break };
            let n = r.len() as i64;
            all.extend(r);
            offset += n;
            if n < 1000 { break; }
        }
        if !all.is_empty() { out.insert(k.name.into(), Value::Array(all)); }
    }
    out.insert("links".into(), json!(rows(conn, "SELECT from_id, to_id, role FROM link", [])?));
    let path = db::unique_path(&dir.join(format!("Everpane export {}.json", dates::today())));
    std::fs::write(&path, serde_json::to_vec_pretty(&out)?)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fresh() -> (tempfile::TempDir, Connection) {
        let d = tempfile::tempdir().unwrap();
        let c = db::open(&d.path().join("t.db")).unwrap();
        (d, c)
    }
    fn n(c: &Connection, sql: &str) -> i64 { c.query_row(sql, [], |r| r.get(0)).unwrap() }

    #[test]
    fn capture_reads_a_line() {
        let p = |t: &str| parse_capture(t, "2026-12-29T12:00".parse().unwrap());
        let c = p("Send the report to Ana tomorrow at 5 pm #phd !high");
        assert_eq!((c["kind"].as_str(), c["title"].as_str(), c["date"].as_str(), c["time"].as_str(), c["priority"].as_i64(), c["tags"][0].as_str()),
            (Some("task"), Some("Send the report to Ana"), Some("2026-12-30"), Some("17:00"), Some(2), Some("phd")));
        assert_eq!(p("Pay rent by 1 January")["title"], "Pay rent");
        assert_eq!(p("note: Ideas from Friday")["title"], "Ideas from Friday");
        assert_eq!((p("remind me to call Bo on 3 January at 10:00")["kind"].as_str(), p("remind me to call Bo on 3 January at 10:00")["title"].as_str()), (Some("reminder"), Some("call Bo")));
        assert_eq!(p("tomorrow")["title"], "tomorrow");
        assert!(p("Buy 15 eggs #1")["date"].is_null());
        assert_eq!(p("")["title"], "");
    }

    #[test]
    fn capture_takes_out_only_the_day_and_the_time() {
        let p = |t: &str| { let c = parse_capture(t, "2026-12-29T12:00".parse().unwrap()); let s = |k: &str| c[k].as_str().unwrap_or("-").to_string(); format!("{} | {} | {} | {}", s("kind"), s("title"), s("date"), s("time")) };
        for (text, want) in [
            ("Remind me at 18:00 today to call the bank", "reminder | call the bank | 2026-12-29 | 18:00"),
            ("remind me tomorrow at 9 am to call the bank", "reminder | call the bank | 2026-12-30 | 09:00"),
            ("remind me at 18:00 to call the bank", "reminder | call the bank | 2026-12-29 | 18:00"),
            ("remind me at 8 am to take the bus", "reminder | take the bus | 2026-12-30 | 08:00"),
            ("Remind me about the exam on Friday", "reminder | the exam | 2027-01-01 | -"),
            ("Friday call Bo at 5 pm", "task | call Bo | 2027-01-01 | 17:00"),
            ("Meet Ana on Friday at 5 pm in the library", "task | Meet Ana in the library | 2027-01-01 | 17:00"),
            ("Call the bank tomorrow about the new student loan at 5 pm", "task | Call the bank about the new student loan | 2026-12-30 | 17:00"),
            ("Send the form by the 3rd of March", "task | Send the form | 2027-03-03 | -"),
            ("Submit the statement, due by Friday", "task | Submit the statement | 2027-01-01 | -"),
            ("Dinner, Friday, with Ana", "task | Dinner, with Ana | 2027-01-01 | -"),
            ("Call Bo tomorrow.", "task | Call Bo. | 2026-12-30 | -"),
            ("event: Group meeting 14:00", "calendar_event | Group meeting | 2026-12-29 | 14:00"),
            ("Call Bo at 5 pm", "task | Call Bo | 2026-12-29 | 17:00"),
            // A time that is part of the name stays in it, and so do ordinary words.
            ("Read the notes of the 10:30 talk", "task | Read the notes of the 10:30 talk | - | -"),
            ("Look at the results", "task | Look at the results | - | -"),
            ("note: Lunch at 12:30 was good", "note | Lunch at 12:30 was good | - | -"),
            ("at 18:00", "task | at 18:00 | 2026-12-29 | 18:00"),
        ] { assert_eq!(p(text), want, "{text}"); }
        let note = |t: &str| parse_capture(t, "2026-12-29T12:00".parse().unwrap())["note"].as_str().unwrap_or_default().to_string();
        assert!(note("remind me at 18:00 to call").contains("Today is assumed") && note("remind me at 8 am to call").contains("Tomorrow is assumed") && note("Call Bo tomorrow at 5 pm").is_empty());
    }

    #[test]
    fn stages_can_be_changed_without_losing_an_application() {
        let (_d, c) = fresh();
        let of = |c: &Connection| stages(c, "application_job").unwrap();
        let names = |c: &Connection| of(c).iter().map(|s| s["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        let list = |c: &Connection| of(c).iter().map(|s| Stage { id: s["id"].as_str().map(String::from), name: s["name"].as_str().unwrap().into(), category: s["category"].as_str().unwrap().into() }).collect::<Vec<_>>();
        let none = std::collections::HashMap::new();
        let stage = |c: &Connection, n: &str| of(c).iter().find(|s| s["name"] == n).unwrap()["id"].as_str().unwrap().to_string();
        let app = |c: &Connection, t: &str, s: &str| entity::create(c, "application", t, map(json!({"app_type": "job", "stage_id": stage(c, s)}))).unwrap();
        let (a, b, gone) = (app(&c, "Engineer", "Assessment"), app(&c, "Analyst", "Interview"), app(&c, "Deleted", "Assessment"));
        entity::set_state(&c, &gone, "trash").unwrap();
        assert_eq!(of(&c).iter().find(|s| s["name"] == "Assessment").unwrap()["used"], 2, "one in the trash counts too");

        // Two names are exchanged, one is new, and the order changes.
        let mut l = list(&c);
        let (x, y) = (l.iter().position(|s| s.name == "Assessment").unwrap(), l.iter().position(|s| s.name == "Interview").unwrap());
        (l[x].name, l[y].name) = ("Interview".into(), "Assessment".into());
        l.insert(0, Stage { id: None, name: "  Dream job ".into(), category: "lead".into() });
        save_stages(&c, "application_job", &l, &none).unwrap();
        assert_eq!(names(&c)[..3], ["Dream job", "Saved", "Researching"]);
        assert_eq!((entity::get(&c, &a).unwrap()["stage_id_label"].as_str(), entity::get(&c, &b).unwrap()["stage_id_label"].as_str()), (Some("Interview"), Some("Assessment")));
        assert!(entity::search(&c, "assessment", 9).unwrap().iter().any(|h| h.to_string().contains("Analyst")), "the search knows the new name");
        let first = entity::create(&c, "application", "New one", map(json!({"app_type": "job"}))).unwrap();
        assert_eq!(entity::get(&c, &first).unwrap()["stage_id_label"], "Dream job", "new ones start in the first stage");

        // A stage in use goes only when its applications have a place.
        let id = stage(&c, "Interview");
        let l: Vec<Stage> = list(&c).into_iter().filter(|s| s.id.as_deref() != Some(id.as_str())).collect();
        let before = names(&c);
        assert_eq!(save_stages(&c, "application_job", &l, &none).unwrap_err().code, "stage_used");
        assert!(save_stages(&c, "application_job", &l, &[(id.clone(), 99)].into()).is_err());
        assert_eq!(names(&c), before);
        let to = l.iter().position(|s| s.name == "Offer").unwrap();
        save_stages(&c, "application_job", &l, &[(id.clone(), to)].into()).unwrap();
        assert!(!names(&c).contains(&"Interview".to_string()));
        assert_eq!(entity::get(&c, &a).unwrap()["stage_id_label"], "Offer");
        entity::set_state(&c, &gone, "restore").unwrap();
        assert_eq!(entity::get(&c, &gone).unwrap()["stage_id_label"], "Offer");
        assert_eq!(n(&c, "SELECT count(*) FROM status_history WHERE field='stage' AND from_value='Interview' AND to_value='Offer'"), 2);

        // Mistakes change nothing. The other lists stay as they are.
        let wrong = |f: &dyn Fn(&mut Vec<Stage>)| { let mut l = list(&c); f(&mut l); save_stages(&c, "application_job", &l, &none).unwrap_err().message };
        assert!(wrong(&|l| l[1].name = "offer".into()).contains("two stages"));
        assert!(wrong(&|l| l[1].name = " ".into()).contains("needs a name"));
        assert!(wrong(&|l| l[1].category = "done".into()).contains("stands for"));
        assert!(wrong(&|l| l[1].id = Some("unknown".into())).contains("changed meanwhile"));
        assert!(wrong(&|l| l.clear()).contains("between"));
        assert!(stages(&c, "project").is_err() && save_stages(&c, "research", &[], &none).is_err());
        assert_eq!(stages(&c, "application_academic").unwrap().len(), 14);
    }

    #[test]
    fn repeating_tasks_create_one_next_task() {
        let (_d, c) = fresh();
        let id = entity::create(&c, "task", "Water plants", map(json!({"due_date":"2027-01-31","due_time":"08:00"}))).unwrap();
        assert!(set_repeat(&c, &entity::create(&c, "task", "No date", Map::new()).unwrap(), Some("FREQ=DAILY")).is_err());
        set_repeat(&c, &id, Some("FREQ=MONTHLY")).unwrap();
        entity::set_tags(&c, &id, &["home".into()]).unwrap();
        let done = |id: &str| complete_task(&c, id, true).unwrap()["next"].as_str().map(String::from);
        let next = done(&id).unwrap();
        complete_task(&c, &id, false).unwrap();
        assert!(done(&id).is_none(), "no duplicate");
        let t = entity::get(&c, &next).unwrap();
        assert_eq!((t["due_date"].as_str(), t["due_time"].as_str()), (Some("2027-02-28"), Some("08:00")));
        let after = done(&next).unwrap();
        assert_eq!(entity::get(&c, &after).unwrap()["due_date"], "2027-03-31");
        set_repeat(&c, &after, None).unwrap();
        assert!(done(&after).is_none());
    }

    #[test]
    fn finishing_a_task_closes_its_subtasks_and_undo_brings_back_exactly_those() {
        let (_d, c) = fresh();
        let main = entity::create(&c, "task", "Move house", map(json!({"status": "in_progress"}))).unwrap();
        let sub = |t: &str, s: &str| entity::create(&c, "task", t, map(json!({"parent_id": main, "status": s}))).unwrap();
        let (a, b, d, x) = (sub("Pack books", "not_started"), sub("Call the movers", "waiting"), sub("Return the keys", "not_started"), sub("Paint", "not_started"));
        let is = |id: &str| entity::get(&c, id).unwrap()["status"].as_str().unwrap().to_string();
        let all = || [&a, &b, &d, &x].map(|i| is(i));
        add_reminder(&c, Some(&main), None, "2099-01-01", "09:00", None).unwrap();
        add_reminder(&c, Some(&b), None, "2099-01-02", "09:00", None).unwrap();
        add_reminder(&c, Some(&d), None, "2099-01-03", "09:00", None).unwrap();
        let planned = || n(&c, "SELECT count(*) FROM reminder WHERE state='scheduled'");
        let wait = || std::thread::sleep(std::time::Duration::from_millis(3));

        assert_eq!(complete_task(&c, &d, true).unwrap()["closed"], 0);
        entity::update(&c, &x, None, map(json!({"status": "cancelled"}))).unwrap();
        assert_eq!(planned(), 2);
        assert_eq!(is(&main), "in_progress", "a finished subtask never finishes the main task");
        wait();
        assert_eq!(complete_task(&c, &main, true).unwrap()["closed"], 2);
        assert_eq!((all(), planned()), (["completed", "completed", "completed", "cancelled"].map(String::from), 0));
        wait();
        complete_task(&c, &main, false).unwrap();
        assert_eq!((is(&main), all(), planned()), ("in_progress".into(), ["not_started", "waiting", "completed", "cancelled"].map(String::from), 2));

        // The same through the status field, and for a cancelled task.
        wait();
        update_task(&c, &main, None, map(json!({"status": "cancelled"}))).unwrap();
        assert_eq!((all(), planned()), (["cancelled", "cancelled", "completed", "cancelled"].map(String::from), 0));
        wait();
        // One subtask was opened and finished again in between: that decision stays.
        complete_task(&c, &a, false).unwrap(); wait(); complete_task(&c, &a, true).unwrap(); wait();
        update_task(&c, &main, None, map(json!({"status": "not_started"}))).unwrap();
        assert_eq!((all(), planned()), (["completed", "waiting", "completed", "cancelled"].map(String::from), 2));

        order_subtasks(&c, &main, &[x.clone(), d.clone(), a.clone(), b.clone()]).unwrap();
        let names: Vec<Value> = subtasks(&c, &main).unwrap().iter().map(|s| s["title"].clone()).collect();
        assert_eq!(names, ["Paint", "Return the keys", "Pack books", "Call the movers"]);
    }

    #[test]
    fn a_repeating_task_brings_its_subtasks_along() {
        let (_d, c) = fresh();
        let main = entity::create(&c, "task", "Monthly report", map(json!({"due_date": "2027-01-31"}))).unwrap();
        let first = entity::create(&c, "task", "Collect numbers", map(json!({"parent_id": main, "due_date": "2027-01-29", "due_time": "10:00", "priority": 2, "description": "From the archive"}))).unwrap();
        let second = entity::create(&c, "task", "Write", map(json!({"parent_id": main}))).unwrap();
        entity::set_tags(&c, &first, &["office".into()]).unwrap();
        set_repeat(&c, &main, Some("FREQ=MONTHLY")).unwrap();
        assert!(set_repeat(&c, &first, Some("FREQ=DAILY")).unwrap_err().message.contains("main task"));
        let alone = entity::create(&c, "task", "Alone", Map::new()).unwrap();
        assert!(entity::update(&c, &main, None, map(json!({"parent_id": alone}))).is_err());
        order_subtasks(&c, &main, &[second.clone(), first.clone()]).unwrap();
        complete_task(&c, &first, true).unwrap();
        let r = complete_task(&c, &main, true).unwrap();
        assert_eq!(r["closed"], 1);
        let next = subtasks(&c, r["next"].as_str().unwrap()).unwrap();
        assert_eq!(next.iter().map(|s| (s["title"].as_str().unwrap(), s["status"].as_str().unwrap(), s["due_date"].as_str())).collect::<Vec<_>>(), [("Write", "not_started", None), ("Collect numbers", "not_started", Some("2027-02-26"))]);
        let copy = entity::detail(&c, next[1]["id"].as_str().unwrap()).unwrap();
        assert_eq!((copy["record"]["due_time"].as_str(), copy["record"]["priority"].as_i64(), copy["record"]["description"].as_str(), copy["tags"][0]["name"].as_str()), (Some("10:00"), Some(2), Some("From the archive"), Some("office")));
        assert_eq!(subtasks(&c, &main).unwrap().len(), 2, "the finished one keeps its own");
    }

    #[test]
    fn undoing_a_repeating_task_takes_the_next_one_back() {
        let (_d, c) = fresh();
        let main = entity::create(&c, "task", "Weekly review", map(json!({"due_date": "2027-01-04"}))).unwrap();
        entity::create(&c, "task", "Empty the inbox", map(json!({"parent_id": main}))).unwrap();
        set_repeat(&c, &main, Some("FREQ=WEEKLY")).unwrap();
        let (tasks, found) = (|| n(&c, "SELECT count(*) FROM task"), || n(&c, "SELECT count(*) FROM search_doc"));
        let before = (tasks(), found());
        let finish = || { let r = complete_task(&c, &main, true).unwrap()["next"].as_str().unwrap().to_string(); assert_eq!(tasks(), 4); r };
        let undo = |next: &str| { let gone = entity::take_back(&c, &main, next).unwrap(); complete_task(&c, &main, false).unwrap(); gone };

        assert!(undo(&finish()));
        assert_eq!((tasks(), found()), before, "nothing is left, also not in the search");
        // Finishing it again plans the next one again.
        let next = finish();
        assert!(!entity::take_back(&c, &next, &main).unwrap(), "never the earlier one");
        let other = entity::create(&c, "task", "Other", Map::new()).unwrap();
        assert!(!entity::take_back(&c, &main, &other).unwrap(), "nor a task outside the series");
        entity::update(&c, &other, None, Map::new()).unwrap(); entity::set_state(&c, &other, "trash").unwrap(); entity::purge(&c, &other).unwrap();
        // Something was done with the next one: it stays.
        let id = add_reminder(&c, Some(&next), None, "2099-01-01", "09:00", None).unwrap();
        assert!(!undo(&next));
        reminder_action(&c, &id, "delete", 0).unwrap();
        let step = entity::create(&c, "task", "One more step", map(json!({"parent_id": next}))).unwrap();
        assert!(!entity::take_back(&c, &main, &next).unwrap());
        entity::set_state(&c, &step, "trash").unwrap(); entity::purge(&c, &step).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(3));
        entity::update(&c, &next, Some("Weekly review, long"), Map::new()).unwrap();
        assert!(!entity::take_back(&c, &main, &next).unwrap());
        assert_eq!(tasks(), 4);
    }

    #[test]
    fn subtasks_on_home_in_the_calendar_and_in_the_trash() {
        let (_d, c) = fresh();
        let today = dates::today().to_string();
        let main = entity::create(&c, "task", "Trip", Map::new()).unwrap();
        entity::create(&c, "task", "Quiet step", map(json!({"parent_id": main}))).unwrap();
        let step = entity::create(&c, "task", "Dated step", map(json!({"parent_id": main, "due_date": today, "status": "not_started"}))).unwrap();
        let h = home(&c).unwrap();
        assert_eq!((h["tasks"].as_array().unwrap().len(), h["tasks"][0]["main_task"].as_str(), h["task_counts"]["today"].as_i64()), (1, Some("Trip"), Some(1)));
        assert_eq!(h["recent"].as_array().unwrap().len(), 1, "steps do not crowd out other changes");
        assert_eq!(calendar(&c, &today, &today).unwrap()[0]["main_task"], "Trip");
        entity::set_state(&c, &step, "trash").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(3));
        entity::set_state(&c, &main, "trash").unwrap();
        let t: Vec<(String, usize)> = trash(&c).unwrap().iter().map(|r| (r["title"].as_str().unwrap().into(), r["parts"].as_array().unwrap().len())).collect();
        assert_eq!(t, [("Trip".to_string(), 2), ("Dated step".to_string(), 0)]);
    }

    #[test]
    fn quiet_hours_hold_reminders_back_and_lose_none() {
        let (_d, mut c) = fresh();
        let tz = dates::local_tz();
        let at = |d: &str, t: &str| dates::to_utc_ms(d, t, &tz).unwrap();
        for bad in [json!({"on": true, "from": "22:00", "to": "22:00"}), json!({"on": true, "from": "", "to": "07:00"}), json!({"on": true, "from": "22:00", "to": "7"})] { assert!(set_setting(&c, QUIET, &bad).is_err(), "{bad}"); }
        set_setting(&c, QUIET, &json!({"on": true, "from": "22:00", "to": "07:00"})).unwrap();
        add_reminder(&c, None, Some("Evening"), "2027-06-01", "21:00", None).unwrap();
        add_reminder(&c, None, Some("Night"), "2027-06-01", "23:15", None).unwrap();
        add_reminder(&c, None, Some("Early"), "2027-06-02", "06:30", None).unwrap();
        // Before the quiet hours everything is as usual.
        assert_eq!(next_due(&c, at("2027-06-01", "20:00")).unwrap(), Some(at("2027-06-01", "21:00")));
        assert_eq!(fire_due(&mut c, at("2027-06-01", "21:00")).unwrap()[0]["title"], "Evening");
        // During them nothing comes, nothing is lost, and the app sleeps until they end.
        for (d, t) in [("2027-06-01", "23:15"), ("2027-06-02", "00:10"), ("2027-06-02", "06:59")] {
            assert!(fire_due(&mut c, at(d, t)).unwrap().is_empty(), "{t}");
            assert_eq!(next_due(&c, at(d, t)).unwrap(), Some(at("2027-06-02", "07:00")), "{t}");
        }
        assert_eq!(n(&c, "SELECT count(*) FROM reminder_event WHERE event='held_quiet_hours'"), 2, "noted once for each");
        assert_eq!((notifications(&c).unwrap().len(), reminders(&c, "open").unwrap().len()), (1, 3));
        let f = fire_due(&mut c, at("2027-06-02", "07:00")).unwrap();
        assert_eq!(f.iter().map(|f| f["title"].as_str().unwrap()).collect::<Vec<_>>(), ["Night", "Early"]);
        assert_eq!((f[0]["body"].as_str(), f[1]["body"].as_str()), (Some("Planned for 23:15 yesterday, during your quiet hours."), Some("Planned for 06:30, during your quiet hours.")));
        assert!(fire_due(&mut c, at("2027-06-02", "07:01")).unwrap().is_empty(), "each comes once");
        // The scheduler sleeps from evening to morning. The reason is right all the same.
        add_reminder(&c, None, Some("Asleep"), "2027-06-02", "23:30", None).unwrap();
        assert_eq!(fire_due(&mut c, at("2027-06-03", "07:00")).unwrap()[0]["body"], "Planned for 23:30 yesterday, during your quiet hours.");
        add_reminder(&c, None, Some("Closed"), "2027-06-03", "09:00", None).unwrap();
        assert_eq!(fire_due(&mut c, at("2027-06-03", "11:00")).unwrap()[0]["body"], "This was due 2 hours ago, while Everpane was not running.");
        // Off again: a night reminder comes on time.
        set_setting(&c, QUIET, &json!({"on": false, "from": "22:00", "to": "07:00"})).unwrap();
        add_reminder(&c, None, Some("Late"), "2027-06-03", "23:00", None).unwrap();
        let f = fire_due(&mut c, at("2027-06-03", "23:00")).unwrap();
        assert_eq!((f.len(), f[0]["body"].as_str()), (1, Some("")));
    }

    #[test]
    fn many_reminders_at_once_become_one_message() {
        let f = |n: usize| (1..=n).map(|i| json!({"title": format!("R{i}"), "body": ""})).collect::<Vec<_>>();
        assert_eq!(together(f(3)).len(), 3);
        let one = together(f(5));
        assert_eq!((one.len(), one[0]["title"].as_str(), one[0]["body"].as_str(), one[0]["count"].as_i64()), (1, Some("5 reminders are due"), Some("R1, R2, R3 and 2 more"), Some(5)));
    }

    #[test]
    fn reminders_fire_once_even_late() {
        let (_d, mut c) = fresh();
        add_reminder(&c, None, Some("Call"), "2020-01-01", "09:00", Some("k")).unwrap();
        assert_eq!(add_reminder(&c, None, Some("Call"), "2020-01-01", "09:00", Some("k")).unwrap_err().code, "duplicate");
        let f = fire_due(&mut c, now_ms()).unwrap();
        assert!(f.len() == 1 && f[0]["body"].as_str().unwrap().contains("days ago"));
        assert!(fire_due(&mut c, now_ms()).unwrap().is_empty() && next_due(&c, now_ms()).unwrap().is_none());
        let id = f[0]["id"].as_str().unwrap();
        reminder_action(&c, id, "snooze", 10).unwrap();
        assert!(fire_due(&mut c, now_ms()).unwrap().is_empty());
        assert_eq!(fire_due(&mut c, now_ms() + 11 * 60_000).unwrap().len(), 1);
        reminder_action(&c, id, "done", 0).unwrap();
        assert_eq!((notifications(&c).unwrap().len(), next_due(&c, now_ms()).unwrap()), (2, None));
        notification_action(&c, None, "dismiss").unwrap();
        assert!(notifications(&c).unwrap().is_empty());
    }

    #[test]
    fn home_calendar_spending_study_and_checklists() {
        let (_d, c) = fresh();
        assert_eq!(home(&c).unwrap()["empty"], true);
        let today = dates::today().to_string();
        entity::create(&c, "task", "T", map(json!({"due_date": today}))).unwrap();
        entity::create(&c, "calendar_event", "E", map(json!({"start_date": today, "start_time": "10:00", "end_time": "11:00"}))).unwrap();
        assert!(entity::create(&c, "calendar_event", "Bad", map(json!({"start_date": "2027-01-02", "end_date": "2027-01-01"}))).is_err());
        let h = home(&c).unwrap();
        assert_eq!((h["tasks"].as_array().unwrap().len(), h["agenda"].as_array().unwrap().len()), (1, 2));
        // A finished task leaves Home and stays in the calendar.
        let soon = dates::today().tomorrow().unwrap().to_string();
        let done = entity::create(&c, "task", "Soon", map(json!({"due_date": soon}))).unwrap();
        assert_eq!(home(&c).unwrap()["deadlines"].as_array().unwrap().len(), 1);
        complete_task(&c, &done, true).unwrap();
        assert_eq!((home(&c).unwrap()["deadlines"].as_array().unwrap().len(), calendar(&c, &soon, &soon).unwrap().len()), (0, 1));
        for (a, cur) in [(1050, "USD"), (950, "USD"), (300, "JPY")] { entity::create(&c, "expense", "X", map(json!({"amount_minor": a, "currency_code": cur, "spent_date": "2027-01-05"}))).unwrap(); }
        set_budget(&c, None, "USD", 5000, "2027-01").unwrap();
        let s = spending(&c, "2027-01").unwrap();
        assert_eq!((s["totals"].as_array().unwrap().len(), s["budgets"][0]["spent"].as_i64()), (2, Some(2000)));
        let sub = entity::create(&c, "subject", "Maths", Map::new()).unwrap();
        study_action(&c, "start", Some(&sub), None).unwrap();
        assert!(study_action(&c, "start", None, None).is_err());
        for a in ["pause", "resume", "finish"] { std::thread::sleep(std::time::Duration::from_millis(3)); study_action(&c, a, None, None).unwrap(); }
        assert_eq!((study_stats(&c).unwrap()["days"].as_array().unwrap().len(), study_current(&c).unwrap()), (28, Value::Null));
        let app = entity::create(&c, "application", "A", Map::new()).unwrap();
        set_requirement(&c, &app, "CV", None).unwrap();
        set_requirement(&c, &app, "CV", Some("ready")).unwrap();
        assert_eq!((requirements(&c, &app).unwrap().len(), requirements(&c, &app).unwrap()[0]["status"].as_str().unwrap().to_string()), (1, "ready".into()));
        progress(&c, &entity::create(&c, "project", "P", Map::new()).unwrap()).unwrap();
        options(&c).unwrap();
    }

    #[test]
    fn restore_keeps_a_copy_of_present_data_and_export_works() {
        let (d, mut c) = fresh();
        entity::create(&c, "task", "Old", Map::new()).unwrap();
        let b = backup(&c, &d.path().join("b"), "database").unwrap();
        entity::create(&c, "task", "New", Map::new()).unwrap();
        let kept = backup(&c, &d.path().join("b"), "pre_restore").unwrap();
        restore(&mut c, Path::new(b["path"].as_str().unwrap())).unwrap();
        assert_eq!(n(&c, "SELECT count(*) FROM task"), 1);
        let listed = backups(&c).unwrap();
        assert!(listed.len() == 2 && listed.iter().any(|b| b["path"] == kept["path"] && b["exists"] == true), "both copies stay in the list");
        restore(&mut c, Path::new(kept["path"].as_str().unwrap())).unwrap();
        assert_eq!(n(&c, "SELECT count(*) FROM task"), 2);
        let v: Value = serde_json::from_slice(&std::fs::read(export_json(&c, d.path()).unwrap()).unwrap()).unwrap();
        assert_eq!(v["task"].as_array().unwrap().len(), 2);
        set_setting(&c, "theme", &json!("dark")).unwrap();
        assert_eq!(settings(&c).unwrap()["theme"], "dark");
    }
}
