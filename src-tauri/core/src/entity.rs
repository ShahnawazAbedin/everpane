//! One shared way to create, read, change, link and search every kind of record.
//!
//! Each kind lists its columns once. SQL is only ever built from these fixed
//! names; everything the user types is passed as a parameter.

use crate::{dates, db::{new_id, now_ms}, Error, Result};
use rusqlite::{params, params_from_iter, types::Value as Sql, Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{json, Map, Value};

#[derive(Clone, Copy)]
pub enum Ty {
    Text,
    Int,
    Bool,
    Date,
    Time,
    Tz,
    One(&'static [&'static str]),
    /// Points to another table; the readable name is returned as `<column>_label`.
    Ref(&'static str, &'static str),
}
pub struct Col(pub &'static str, pub Ty);

pub struct Kind {
    pub name: &'static str,
    pub cols: &'static [Col],
    /// Optional 1:1 detail table: (table, key column, columns).
    pub ext: &'static [(&'static str, &'static str, &'static [Col])],
    pub search: &'static [&'static str],
}

use Ty::*;
const PRIORITY: Col = Col("priority", Int);
const REC: Ty = Ref("record", "title");

pub static KINDS: &[Kind] = &[
    Kind { name: "task", ext: &[], search: &["description"], cols: &[
        Col("description", Text), Col("status", One(&["inbox", "not_started", "in_progress", "waiting", "completed", "cancelled"])),
        PRIORITY, Col("start_date", Date), Col("due_date", Date), Col("due_time", Time), Col("due_tz", Tz), Col("due_at", Int),
        Col("category_id", Ref("task_category", "name")), Col("estimate_minutes", Int), Col("actual_minutes", Int), Col("parent_id", REC),
        Col("position", Int), Col("series_id", Text), Col("occurrence_date", Date), Col("origin", Text), Col("origin_record_id", REC),
        Col("dedupe_key", Text), Col("completed_at", Int)] },
    Kind { name: "waiting_item", ext: &[], search: &["notes_md"], cols: &[
        Col("contact_id", REC), Col("organization_id", REC), Col("requested_date", Date), Col("last_contact_date", Date), Col("expected_date", Date),
        Col("follow_up_date", Date), Col("status", One(&["waiting", "response_received", "closed", "cancelled"])), Col("notes_md", Text), Col("dedupe_key", Text)] },
    Kind { name: "calendar_event", ext: &[], search: &["location", "description"], cols: &[
        Col("calendar_id", Ref("calendar", "name")), Col("all_day", Bool), Col("start_date", Date), Col("start_time", Time), Col("end_date", Date),
        Col("end_time", Time), Col("tz", Tz), Col("start_at", Int), Col("end_at", Int), Col("location", Text), Col("description", Text),
        Col("status", One(&["confirmed", "tentative", "cancelled"]))] },
    Kind { name: "contact", ext: &[], search: &["role_title", "interests", "notes_md"], cols: &[
        Col("organization_id", REC), Col("role_title", Text), Col("relationship_type", Text), Col("phone", Text), Col("profile_url", Text), Col("location", Text),
        Col("tz", Text), Col("interests", Text), Col("notes_md", Text), Col("last_contacted_date", Date), Col("next_follow_up_date", Date)] },
    Kind { name: "organization", ext: &[], search: &["country", "notes_md"], cols: &[
        Col("org_type", Text), Col("website_url", Text), Col("country", Text), Col("location", Text), Col("notes_md", Text)] },
    Kind { name: "application", search: &["country", "city", "next_action", "notes_md"], cols: &[
        Col("app_type", One(&["phd", "academic", "scholarship", "internship", "job", "other"])), Col("is_opportunity", Bool), Col("organization_id", REC),
        Col("stage_id", Ref("pipeline_stage", "name")), PRIORITY, Col("country", Text), Col("city", Text), Col("tz", Tz), Col("official_url", Text), Col("portal_url", Text),
        Col("deadline_date", Date), Col("deadline_time", Time), Col("deadline_tz", Tz), Col("deadline_at", Int), Col("applied_date", Date),
        Col("outcome", One(&["accepted", "rejected", "withdrawn", "no_response"])), Col("outcome_date", Date), Col("next_action", Text), Col("next_action_date", Date),
        Col("notes_md", Text), Col("duplicate_key", Text)],
        ext: &[("application_academic", "application_id", &[
            Col("department", Text), Col("degree_level", Text), Col("intake_term", Text), Col("research_area", Text), Col("fit_notes", Text),
            Col("funding_status", Text), Col("funding_notes", Text), Col("initial_contact_date", Date)]),
        ("application_job", "application_id", &[
            Col("team", Text), Col("employment_type", Text), Col("work_mode", One(&["onsite", "hybrid", "remote"])), Col("requirements", Text), Col("salary_notes", Text)])] },
    Kind { name: "interview", ext: &[], search: &["notes_md"], cols: &[
        Col("application_id", REC), Col("kind", One(&["interview", "assessment"])), Col("format", Text), Col("on_date", Date), Col("at_time", Time), Col("tz", Tz),
        Col("start_at", Int), Col("location", Text), Col("notes_md", Text), Col("result", Text)] },
    Kind { name: "project", search: &["summary", "goal", "notes_md"], cols: &[
        Col("project_type", One(&["general", "personal", "software", "academic", "research", "event_or_trip", "other"])), Col("summary", Text), Col("goal", Text),
        Col("stage_id", Ref("pipeline_stage", "name")), PRIORITY, Col("start_date", Date), Col("target_date", Date), Col("progress_mode", One(&["manual", "tasks", "milestones"])),
        Col("manual_progress", Int), Col("next_action", Text), Col("notes_md", Text)],
        ext: &[("research_project", "project_id", &[
            Col("research_stage_id", Ref("pipeline_stage", "name")), Col("abstract", Text), Col("research_area", Text), Col("problem_statement", Text)])] },
    Kind { name: "milestone", ext: &[], search: &["description"], cols: &[
        Col("project_id", REC), Col("path_id", REC), Col("description", Text), Col("due_date", Date), Col("weight", Int), Col("position", Int), Col("completed_at", Int)] },
    Kind { name: "paper", ext: &[], search: &["authors", "venue", "abstract", "summary_md", "personal_notes_md", "key_findings"], cols: &[
        Col("authors", Text), Col("year", Int), Col("venue", Text), Col("doi", Text), Col("doi_key", Text), Col("url", Text), Col("abstract", Text), Col("file_id", REC),
        Col("reading_status", One(&["to_read", "reading", "read", "summarized", "cited", "not_relevant"])), Col("summary_md", Text), Col("personal_notes_md", Text),
        Col("research_question", Text), Col("methodology", Text), Col("datasets_used", Text), Col("metrics_used", Text), Col("key_findings", Text), Col("limitations", Text)] },
    Kind { name: "dataset", ext: &[], search: &["source", "notes_md"], cols: &[
        Col("source", Text), Col("source_url", Text), Col("license_notes", Text), Col("notes_md", Text)] },
    Kind { name: "experiment", ext: &[], search: &["objective", "hypothesis", "observations_md"], cols: &[
        Col("project_id", REC), Col("objective", Text), Col("hypothesis", Text), Col("repo_url", Text), Col("environment", Text),
        Col("status", One(&["planned", "running", "completed", "failed", "abandoned"])), Col("observations_md", Text), Col("limitations", Text), Col("reproducibility_notes", Text)] },
    Kind { name: "manuscript", ext: &[], search: &["target_venue", "publication_notes"], cols: &[
        Col("project_id", REC), Col("target_venue", Text), Col("status", One(&["outline", "drafting", "internal_review", "submitted", "revision", "accepted", "published", "rejected", "withdrawn"])),
        Col("deadline_date", Date), Col("deadline_time", Time), Col("deadline_tz", Tz), Col("published_date", Date), Col("published_doi", Text), Col("publication_notes", Text)] },
    Kind { name: "learning_path", ext: &[], search: &["description", "goal"], cols: &[
        Col("description", Text), Col("goal", Text), Col("start_proficiency", Text), Col("target_proficiency", Text), Col("start_date", Date), Col("target_date", Date), PRIORITY,
        Col("status", One(&["planned", "active", "paused", "completed"])), Col("estimated_minutes", Int)] },
    Kind { name: "subject", ext: &[], search: &["description", "objective"], cols: &[
        Col("description", Text), Col("provider", Text), Col("objective", Text), Col("estimated_minutes", Int), Col("start_date", Date), Col("end_date", Date),
        Col("status", One(&["planned", "active", "paused", "completed"])), PRIORITY] },
    Kind { name: "topic", ext: &[], search: &["description"], cols: &[
        Col("path_id", REC), Col("subject_id", REC), Col("parent_id", REC), Col("level", One(&["module", "topic", "subtopic"])), Col("position", Int), Col("description", Text),
        Col("status", One(&["not_started", "planned", "learning", "completed", "needs_revision", "mastered", "skipped"])), Col("mastery", Int), Col("difficulty", Int),
        PRIORITY, Col("estimated_minutes", Int), Col("target_date", Date), Col("next_up_position", Int), Col("completed_at", Int)] },
    Kind { name: "resource", ext: &[], search: &["url", "author", "notes_md"], cols: &[
        Col("resource_type", One(&["document", "video", "course", "website", "book", "other"])), Col("url", Text), Col("file_id", REC), Col("author", Text), Col("notes_md", Text)] },
    Kind { name: "note", ext: &[], search: &["body_md"], cols: &[
        Col("body_md", Text), Col("folder_id", Ref("note_folder", "name")), Col("source_url", Text), Col("pinned_at", Int)] },
    Kind { name: "file", ext: &[], search: &["path", "extension", "notes_md"], cols: &[
        Col("storage_mode", One(&["referenced", "managed"])), Col("path", Text), Col("path_key", Text), Col("extension", Text), Col("size_bytes", Int),
        Col("fs_modified_at", Int), Col("origin", One(&["picked", "job_output", "snapshot", "import"])), Col("availability", One(&["available", "missing", "offline"])),
        Col("hash_blake3", Text), Col("folder_id", Ref("file_folder", "name")), Col("starred_at", Int), Col("notes_md", Text)] },
    Kind { name: "expense", ext: &[], search: &["merchant", "notes_md"], cols: &[
        Col("spent_date", Date), Col("spent_time", Time), Col("amount_minor", Int), Col("currency_code", Text), Col("category_id", Ref("expense_category", "name")),
        Col("merchant", Text), Col("payment_method", Text), Col("notes_md", Text)] },
];

pub fn kind(name: &str) -> Result<&'static Kind> {
    KINDS.iter().find(|k| k.name == name).ok_or_else(|| Error::invalid(format!("Unknown record type \"{name}\".")))
}

fn all_cols(k: &'static Kind) -> impl Iterator<Item = (&'static str, &'static Col)> {
    k.cols.iter().map(move |c| (k.name, c)).chain(k.ext.iter().flat_map(|(t, _, cs)| cs.iter().map(move |c| (*t, c))))
}

fn to_sql(c: &Col, v: &Value) -> Result<Sql> {
    let bad = |what: &str| Error::invalid(format!("{} {what}", label(c.0)));
    Ok(match (c.1, v) {
        (_, Value::Null) => Sql::Null,
        (_, Value::String(s)) if s.trim().is_empty() => Sql::Null,
        (Int, Value::Number(n)) => Sql::Integer(n.as_i64().ok_or_else(|| bad("must be a whole number."))?),
        (Bool, Value::Bool(b)) => Sql::Integer(*b as i64),
        (Bool, Value::Number(n)) => Sql::Integer((n.as_i64() != Some(0)) as i64),
        (Date, Value::String(s)) => Sql::Text(dates::parse_date(s)?.to_string()),
        (Time, Value::String(s)) => { let (h, m) = dates::parse_time(s)?; Sql::Text(format!("{h:02}:{m:02}")) }
        (One(options), Value::String(s)) => {
            if !options.contains(&s.as_str()) { return Err(bad("has a value that is not in the list.")); }
            Sql::Text(s.clone())
        }
        (Text | Tz | Ref(..), Value::String(s)) => {
            if s.len() > 2_000_000 { return Err(bad("is too long.")); }
            Sql::Text(s.trim_end().to_string())
        }
        _ => return Err(bad("has the wrong type.")),
    })
}

fn label(col: &str) -> String {
    let s = col.trim_end_matches("_id").trim_end_matches("_md").replace('_', " ");
    s[..1].to_uppercase() + &s[1..]
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Query {
    pub kind: String,
    pub filters: Vec<(String, String, Value)>,
    pub text: Option<String>,
    pub tag: Option<String>,
    pub linked_to: Option<String>,
    pub sort: Option<String>,
    pub desc: bool,
    /// "active" (default), "archived" or "trash".
    pub scope: Option<String>,
    pub limit: Option<i64>,
    pub offset: i64,
    /// Tasks: leaves out subtasks, except those with a day of their own.
    pub main_only: bool,
}

fn select(k: &'static Kind) -> String {
    let mut cols = String::from("r.id, r.kind AS record_kind, r.title, r.is_sample, r.created_at, r.updated_at, r.archived_at, r.deleted_at");
    let mut joins = format!(" FROM record r JOIN {} t ON t.id = r.id", k.name);
    for (table, key, _) in k.ext {
        joins += &format!(" LEFT JOIN {table} ON {table}.{key} = r.id");
    }
    for (table, c) in all_cols(k) {
        let a = if table == k.name { "t" } else { table };
        cols += &format!(", {a}.{0} AS {0}", c.0);
        if let Ref(rt, name) = c.1 {
            cols += &format!(", (SELECT x.{name} FROM {rt} x WHERE x.id = {a}.{0}) AS {0}_label", c.0);
        }
    }
    if k.name == "task" {
        for (name, only) in [("subtasks", "c.status<>'cancelled'"), ("subtasks_done", "c.status='completed'")] {
            cols += &format!(", (SELECT count(*) FROM task c JOIN record x ON x.id=c.id WHERE c.parent_id=t.id AND x.deleted_at IS NULL AND {only}) AS {name}");
        }
    }
    format!("SELECT {cols}{joins}")
}

fn row_to_json(row: &rusqlite::Row) -> rusqlite::Result<Value> {
    let mut m = Map::new();
    for i in 0..row.as_ref().column_count() {
        let name = row.as_ref().column_name(i)?.to_string();
        let v = match row.get::<_, Sql>(i)? {
            Sql::Null => Value::Null,
            Sql::Integer(n) => json!(n),
            Sql::Real(f) => json!(f),
            Sql::Text(s) => json!(s),
            Sql::Blob(_) => Value::Null,
        };
        m.insert(name, v);
    }
    Ok(Value::Object(m))
}

/// Runs a read-only query written in this crate and returns rows as JSON.
pub fn rows(conn: &Connection, sql: &str, args: impl rusqlite::Params) -> Result<Vec<Value>> {
    let mut stmt = conn.prepare_cached(sql)?;
    let out = stmt.query_map(args, row_to_json)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(out)
}

pub fn list(conn: &Connection, q: &Query) -> Result<Value> {
    let k = kind(&q.kind)?;
    let mut wh = vec![match q.scope.as_deref() {
        Some("trash") => "r.deleted_at IS NOT NULL",
        Some("archived") => "r.archived_at IS NOT NULL AND r.deleted_at IS NULL",
        _ => "r.archived_at IS NULL AND r.deleted_at IS NULL",
    }.to_string()];
    if q.main_only && k.name == "task" { wh.push("(t.parent_id IS NULL OR t.due_date IS NOT NULL)".into()); }
    let mut args: Vec<Sql> = vec![];
    let column = |name: &str| -> Result<(String, Option<&'static Col>)> {
        if ["title", "created_at", "updated_at"].contains(&name) {
            return Ok((format!("r.{name}"), None));
        }
        let (t, c) = all_cols(k).find(|(_, c)| c.0 == name).ok_or_else(|| Error::invalid(format!("Unknown column \"{name}\".")))?;
        Ok((format!("{}.{}", if t == k.name { "t" } else { t }, c.0), Some(c)))
    };
    for (name, op, value) in &q.filters {
        let (col, c) = column(name)?;
        let one = |v: &Value| -> Result<Sql> { match c { Some(c) => to_sql(c, v), None => Ok(Sql::Text(v.as_str().unwrap_or_default().into())) } };
        match (op.as_str(), value) {
            ("=", Value::Null) => wh.push(format!("{col} IS NULL")),
            ("!=", Value::Null) => wh.push(format!("{col} IS NOT NULL")),
            ("in" | "not in", Value::Array(vs)) => {
                for v in vs { args.push(one(v)?); }
                let marks = vec!["?"; vs.len()].join(",");
                wh.push(format!("{col} {} ({marks})", if op == "in" { "IN" } else { "NOT IN" }));
            }
            ("=" | "!=" | "<" | "<=" | ">" | ">=", v) => { args.push(one(v)?); wh.push(format!("{col} {op} ?")); }
            _ => return Err(Error::invalid("Unknown filter.")),
        }
    }
    if let Some(t) = q.text.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        wh.push("r.id IN (SELECT d.entity_id FROM search_fts JOIN search_doc d ON d.doc_id = search_fts.rowid WHERE search_fts MATCH ? AND d.entity_kind = ?)".into());
        args.push(Sql::Text(fts_query(t)));
        args.push(Sql::Text(k.name.into()));
    }
    if let Some(tag) = &q.tag {
        wh.push("r.id IN (SELECT record_id FROM record_tag rt JOIN tag g ON g.id = rt.tag_id WHERE g.name = ?)".into());
        args.push(Sql::Text(tag.clone()));
    }
    if let Some(id) = &q.linked_to {
        wh.push("r.id IN (SELECT to_id FROM link WHERE from_id = ? UNION SELECT from_id FROM link WHERE to_id = ?)".into());
        args.push(Sql::Text(id.clone()));
        args.push(Sql::Text(id.clone()));
    }
    let base = select(k);
    let from = &base[base.find(" FROM record r JOIN").expect("select has a FROM")..];
    let wh = wh.join(" AND ");
    let total: i64 = conn.query_row(&format!("SELECT count(*){from} WHERE {wh}"), params_from_iter(args.iter()), |r| r.get(0))?;
    let sort = column(q.sort.as_deref().unwrap_or("updated_at"))?.0;
    let dir = if q.desc || q.sort.is_none() { "DESC" } else { "ASC" };
    let sql = format!("{base} WHERE {wh} ORDER BY {sort} IS NULL, {sort} {dir}, r.id LIMIT {} OFFSET {}", q.limit.unwrap_or(200).clamp(1, 1000), q.offset.max(0));
    Ok(json!({ "total": total, "rows": rows(conn, &sql, params_from_iter(args.iter()))? }))
}

pub fn get(conn: &Connection, id: &str) -> Result<Value> {
    let name: String = conn.query_row("SELECT kind FROM record WHERE id = ?", [id], |r| r.get(0))?;
    let k = kind(&name)?;
    Ok(conn.query_row(&format!("{} WHERE r.id = ?", select(k)), [id], row_to_json)?)
}

/// Everything the side panel shows around a record.
pub fn detail(conn: &Connection, id: &str) -> Result<Value> {
    Ok(json!({
        "record": get(conn, id)?,
        "tags": rows(conn, "SELECT g.id, g.name FROM record_tag rt JOIN tag g ON g.id = rt.tag_id WHERE rt.record_id = ? ORDER BY g.name", [id])?,
        "links": rows(conn, "SELECT o.id, o.kind, o.title, l.role, o.deleted_at FROM link l JOIN record o ON o.id = CASE WHEN l.from_id = ?1 THEN l.to_id ELSE l.from_id END
                             WHERE (l.from_id = ?1 OR l.to_id = ?1) AND o.deleted_at IS NULL ORDER BY o.kind, o.title", [id])?,
        "history": rows(conn, "SELECT field, from_value, to_value, changed_at FROM status_history WHERE record_id = ? ORDER BY changed_at DESC LIMIT 50", [id])?,
        "reminders": rows(conn, "SELECT id, local_date, local_time, tz, state, snoozed_until, fire_at FROM reminder WHERE record_id = ? AND state NOT IN ('done','cancelled','dismissed') ORDER BY fire_at", [id])?,
        "emails": rows(conn, "SELECT lower(email) AS email FROM contact_email WHERE contact_id = ? ORDER BY is_primary DESC, email", [id])?,
        "threads": rows(conn, "SELECT e.id, e.subject, e.last_message_at FROM email_thread e JOIN link l ON (l.to_id = e.record_id AND l.from_id = ?1) OR (l.from_id = e.record_id AND l.to_id = ?1)", [id])?,
    }))
}

/// Fills values that must always agree with each other.
fn derive(conn: &Connection, k: &Kind, f: &mut Map<String, Value>, old: Option<&Value>, title: &str) -> Result<()> {
    let cur = |f: &Map<String, Value>, key: &str| -> Option<String> {
        match f.get(key) { Some(v) => v.as_str().filter(|s| !s.is_empty()).map(String::from), None => old.and_then(|o| o[key].as_str()).map(String::from) }
    };
    let zoned = |f: &mut Map<String, Value>, d: &str, t: &str, z: &str, at: &str| -> Result<()> {
        if ![d, t, z].iter().any(|c| f.contains_key(*c)) { return Ok(()); }
        match (cur(f, d), cur(f, t)) {
            (Some(date), Some(time)) => {
                let zone = cur(f, z).unwrap_or_else(dates::local_tz);
                f.insert(at.into(), json!(dates::to_utc_ms(&date, &time, &zone)?));
                f.insert(z.into(), json!(zone));
            }
            (None, Some(_)) => return Err(Error::invalid("Choose a date as well as a time.")),
            _ => { f.insert(at.into(), Value::Null); }
        }
        Ok(())
    };
    match k.name {
        "task" => {
            zoned(f, "due_date", "due_time", "due_tz", "due_at")?;
            if let Some(s) = f.get("status").and_then(Value::as_str) {
                let was = old.and_then(|o| o["completed_at"].as_i64());
                let at = if s == "completed" { json!(was.unwrap_or_else(now_ms)) } else { Value::Null };
                f.insert("completed_at".into(), at);
            }
            if let Some(main) = f.get("parent_id").and_then(Value::as_str).filter(|p| !p.is_empty()).map(String::from) {
                if old.is_none_or(|o| o["parent_id"] != main.as_str()) {
                    may_be_subtask(conn, &main, old)?;
                    // The inbox lists main tasks only, so a subtask must not wait there unseen.
                    if cur(f, "status").is_none_or(|s| s == "inbox") { f.insert("status".into(), json!("not_started")); }
                    if !f.contains_key("position") {
                        let last: i64 = conn.query_row("SELECT coalesce(max(position),0) FROM task WHERE parent_id=?", [&main], |r| r.get(0))?;
                        f.insert("position".into(), json!(last + 1));
                    }
                }
            }
        }
        "topic" => if let Some(s) = f.get("status").and_then(Value::as_str) {
            let done = ["completed", "mastered", "needs_revision"].contains(&s);
            let was = old.and_then(|o| o["completed_at"].as_i64());
            let at = if done { json!(was.unwrap_or_else(now_ms)) } else { Value::Null };
            f.insert("completed_at".into(), at);
        },
        "application" => {
            zoned(f, "deadline_date", "deadline_time", "deadline_tz", "deadline_at")?;
            let org = cur(f, "organization_id").unwrap_or_default();
            f.insert("duplicate_key".into(), json!(format!("{org}|{}", normalize(title))));
        }
        "interview" => zoned(f, "on_date", "at_time", "tz", "start_at")?,
        "calendar_event" => {
            if old.is_none() {
                if !f.contains_key("calendar_id") {
                    let id: String = conn.query_row("SELECT id FROM calendar WHERE direction = 'local' LIMIT 1", [], |r| r.get(0))?;
                    f.insert("calendar_id".into(), json!(id));
                }
            }
            if cur(f, "end_date").is_none() || f.contains_key("start_date") && !f.contains_key("end_date") {
                f.insert("end_date".into(), json!(cur(f, "start_date")));
            }
            f.insert("all_day".into(), json!(cur(f, "start_time").is_none()));
            zoned(f, "start_date", "start_time", "tz", "start_at")?;
            zoned(f, "end_date", "end_time", "tz", "end_at")?;
            if cur(f, "end_date") < cur(f, "start_date") { return Err(Error::invalid("The event ends before it starts.")); }
        }
        "paper" => if f.contains_key("doi") {
            let key = cur(f, "doi").map(|d| d.to_lowercase().trim_start_matches("https://doi.org/").trim_start_matches("doi:").trim().to_string());
            f.insert("doi_key".into(), json!(key));
        },
        _ => {}
    }
    Ok(())
}

/// Subtasks have one level, so that a list stays readable and progress has one meaning.
fn may_be_subtask(conn: &Connection, main: &str, task: Option<&Value>) -> Result<()> {
    let found: Option<(bool, bool)> = conn.query_row("SELECT r.deleted_at IS NOT NULL, t.parent_id IS NOT NULL FROM task t JOIN record r ON r.id=t.id WHERE t.id=?", [main], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
    match found {
        None => return Err(Error::invalid("The main task no longer exists.")),
        Some((true, _)) => return Err(Error::invalid("The main task is in the trash.")),
        Some((_, true)) => return Err(Error::invalid("A subtask cannot have subtasks of its own. Choose a main task.")),
        _ => {}
    }
    let Some(t) = task else { return Ok(()) };
    if t["id"] == main { return Err(Error::invalid("A task cannot be part of itself.")); }
    if !t["series_id"].is_null() { return Err(Error::invalid("A repeating task cannot become a subtask. Stop the repetition first.")); }
    let has_own: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM task c JOIN record x ON x.id=c.id WHERE c.parent_id=? AND x.deleted_at IS NULL)", [t["id"].as_str()], |r| r.get(0))?;
    if has_own { return Err(Error::invalid("This task has subtasks, so it cannot become a subtask itself.")); }
    Ok(())
}

pub fn normalize(s: &str) -> String {
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

fn defaults(conn: &Connection, k: &Kind, f: &mut Map<String, Value>) -> Result<()> {
    let stage = |applies: &str| -> Result<String> {
        Ok(conn.query_row("SELECT s.id FROM pipeline_stage s JOIN pipeline p ON p.id = s.pipeline_id WHERE p.applies_to = ? AND p.is_default = 1 AND s.archived_at IS NULL ORDER BY s.position LIMIT 1", [applies], |r| r.get(0))?)
    };
    let mut set = |key: &str, v: Value| { if f.get(key).is_none_or(Value::is_null) { f.insert(key.into(), v); } };
    match k.name {
        "application" => {
            set("app_type", json!("phd"));
            let job = matches!(f["app_type"].as_str(), Some("job" | "internship"));
            if f.get("stage_id").is_none_or(Value::is_null) { f.insert("stage_id".into(), json!(stage(if job { "application_job" } else { "application_academic" })?)); }
        }
        "project" => {
            set("project_type", json!("general"));
            set("stage_id", json!(stage("project")?));
            if f["project_type"] == "research" && f.get("research_stage_id").is_none_or(Value::is_null) { f.insert("research_stage_id".into(), json!(stage("research")?)); }
        }
        "waiting_item" => set("requested_date", json!(dates::today().to_string())),
        "calendar_event" => set("start_date", json!(dates::today().to_string())),
        "interview" => set("on_date", json!(dates::today().to_string())),
        "resource" => set("resource_type", json!("website")),
        "expense" => {
            set("spent_date", json!(dates::today().to_string()));
            let other: String = conn.query_row("SELECT id FROM expense_category WHERE name = 'Other'", [], |r| r.get(0))?;
            set("category_id", json!(other));
        }
        _ => {}
    }
    Ok(())
}

fn check_fields(k: &'static Kind, f: &Map<String, Value>) -> Result<()> {
    match f.keys().find(|key| !all_cols(k).any(|(_, c)| c.0 == key.as_str())) {
        Some(key) => Err(Error::invalid(format!("Unknown field \"{key}\"."))),
        None => Ok(()),
    }
}

fn write_ext(conn: &Connection, k: &'static Kind, id: &str, f: &Map<String, Value>) -> Result<()> {
    for (table, key, cols) in k.ext {
        let used: Vec<&Col> = cols.iter().filter(|c| f.contains_key(c.0)).collect();
        if used.is_empty() { continue; }
        let mut args = vec![Sql::Text(id.into())];
        for c in &used { args.push(to_sql(c, &f[c.0])?); }
        let names = used.iter().map(|c| c.0).collect::<Vec<_>>().join(",");
        let sets = used.iter().map(|c| format!("{0}=excluded.{0}", c.0)).collect::<Vec<_>>().join(",");
        conn.execute(&format!("INSERT INTO {table}({key},{names}) VALUES({}) ON CONFLICT({key}) DO UPDATE SET {sets}", vec!["?"; args.len()].join(",")), params_from_iter(args))?;
    }
    Ok(())
}

/// Creates a record inside the caller's transaction. Returns its ID.
pub fn create(conn: &Connection, kind_name: &str, title: &str, f: Map<String, Value>) -> Result<String> { create_as(conn, &new_id(), kind_name, title, f) }
/// The same with an ID chosen before, for a document whose copy already lies in its folder.
pub fn create_as(conn: &Connection, id: &str, kind_name: &str, title: &str, mut f: Map<String, Value>) -> Result<String> {
    let k = kind(kind_name)?;
    let title = title.trim();
    if title.is_empty() { return Err(Error::invalid("Give it a name first.")); }
    if title.chars().count() > 500 { return Err(Error::invalid("The name is too long (500 characters at most).")); }
    check_fields(k, &f)?;
    defaults(conn, k, &mut f)?;
    derive(conn, k, &mut f, None, title)?;
    f.retain(|_, v| !v.is_null());
    let now = now_ms();
    conn.execute("INSERT INTO record(id,kind,title,created_at,updated_at) VALUES(?,?,?,?,?)", params![id, k.name, title, now, now])?;
    let used: Vec<&Col> = k.cols.iter().filter(|c| f.contains_key(c.0)).collect();
    let mut args = vec![Sql::Text(id.into())];
    for c in &used { args.push(to_sql(c, &f[c.0])?); }
    let names: String = used.iter().map(|c| format!(",{}", c.0)).collect();
    conn.execute(&format!("INSERT INTO {}(id{names}) VALUES({})", k.name, vec!["?"; args.len()].join(",")), params_from_iter(args))?;
    write_ext(conn, k, id, &f)?;
    index(conn, id)?;
    log(conn, Some(id), "created", &format!("Added \"{title}\""))?;
    Ok(id.into())
}

pub fn update(conn: &Connection, id: &str, title: Option<&str>, mut f: Map<String, Value>) -> Result<Value> {
    let old = get(conn, id)?;
    let k = kind(old["record_kind"].as_str().unwrap_or_default())?;
    check_fields(k, &f)?;
    let new_title = title.map(str::trim).unwrap_or(old["title"].as_str().unwrap_or_default()).to_string();
    if new_title.is_empty() { return Err(Error::invalid("The name cannot be empty.")); }
    derive(conn, k, &mut f, Some(&old), &new_title)?;
    let now = now_ms();
    if k.name == "note" && f.contains_key("body_md") && f["body_md"] != old["body_md"] {
        // Keep one earlier version for every ten minutes of editing.
        let last: Option<i64> = conn.query_row("SELECT max(saved_at) FROM note_version WHERE note_id = ?", [id], |r| r.get(0))?;
        if last.is_none_or(|t| now - t > 600_000) && old["body_md"].as_str().is_some_and(|b| !b.is_empty()) {
            conn.execute("INSERT INTO note_version(id,note_id,body_md,saved_at) VALUES(?,?,?,?)", params![new_id(), id, old["body_md"].as_str(), now])?;
        }
    }
    let used: Vec<&Col> = k.cols.iter().filter(|c| f.contains_key(c.0)).collect();
    if !used.is_empty() {
        let sets = used.iter().map(|c| format!("{}=?", c.0)).collect::<Vec<_>>().join(",");
        let mut args = vec![];
        for c in &used {
            let v = to_sql(c, &f[c.0])?;
            // Free text that may not be empty in the database becomes "".
            args.push(if matches!(v, Sql::Null) && c.0 == "body_md" { Sql::Text(String::new()) } else { v });
        }
        args.push(Sql::Text(id.into()));
        conn.execute(&format!("UPDATE {} SET {sets} WHERE id=?", k.name), params_from_iter(args))?;
    }
    write_ext(conn, k, id, &f)?;
    conn.execute("UPDATE record SET title=?, updated_at=? WHERE id=?", params![new_title, now, id])?;
    let new = get(conn, id)?;
    for field in ["status", "stage_id", "research_stage_id", "reading_status", "mastery", "outcome"] {
        if f.contains_key(field) && old[field] != new[field] {
            let show = |r: &Value| -> Option<String> {
                r[format!("{field}_label")].as_str().or(r[field].as_str()).map(String::from).or(r[field].as_i64().map(|n| n.to_string()))
            };
            conn.execute("INSERT INTO status_history(id,record_id,field,from_value,to_value,changed_at) VALUES(?,?,?,?,?,?)",
                params![new_id(), id, field.trim_end_matches("_id"), show(&old), show(&new).unwrap_or_else(|| "none".into()), now])?;
            log(conn, Some(id), "changed", &format!("\"{new_title}\": {}", show(&new).unwrap_or_else(|| "cleared".into()).replace('_', " ")))?;
        }
    }
    index(conn, id)?;
    Ok(new)
}

pub fn set_state(conn: &Connection, id: &str, action: &str) -> Result<()> {
    let (title, archived, deleted): (String, Option<i64>, Option<i64>) = conn.query_row("SELECT title, archived_at, deleted_at FROM record WHERE id=?", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    let now = now_ms();
    let (col, from, to, verb) = match action {
        "archive" => ("archived_at", None, Some(now), "Archived"),
        "unarchive" => ("archived_at", archived, None, "Restored"),
        "trash" => ("deleted_at", None, Some(now), "Moved to trash"),
        "restore" => ("deleted_at", deleted, None, "Restored"),
        _ => return Err(Error::invalid("Unknown action.")),
    };
    if action == "restore" {
        let main: Option<(bool, bool)> = conn.query_row("SELECT r.deleted_at IS NOT NULL, m.parent_id IS NOT NULL FROM task t JOIN task m ON m.id=t.parent_id JOIN record r ON r.id=m.id WHERE t.id=?", [id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
        match main {
            Some((true, _)) => return Err(Error::invalid("The main task is in the trash too. Restore that one first.")),
            // The main task became a subtask meanwhile, so this comes back on its own.
            Some((_, true)) => { conn.execute("UPDATE task SET parent_id=NULL WHERE id=?", [id])?; }
            _ => {}
        }
    }
    // Subtasks go and come back with their main task. The shared moment tells which
    // ones went together: a subtask removed earlier stays in the trash.
    let mut all = vec![id.to_string()];
    for r in rows(conn, &format!("SELECT c.id FROM task c JOIN record x ON x.id=c.id WHERE c.parent_id=? AND x.{col} IS ?"), params![id, from])? { all.extend(r["id"].as_str().map(String::from)); }
    for one in &all {
        conn.execute(&format!("UPDATE record SET {col}=?, updated_at=? WHERE id=?"), params![to, now, one])?;
        index(conn, one)?;
    }
    log(conn, Some(id), action, &format!("{verb} \"{title}\"{}", if all.len() > 1 { format!(" with {} subtasks", all.len() - 1) } else { String::new() }))
}

/// Kinds that exist only as part of another record, and the columns that say of which.
const PARTS: &[(&str, &str)] = &[("task", "parent_id"), ("milestone", "project_id"), ("milestone", "path_id"), ("interview", "application_id"), ("experiment", "project_id"),
    ("manuscript", "project_id"), ("topic", "subject_id"), ("topic", "path_id"), ("topic", "parent_id")];

/// Everything that cannot remain when this record is removed for good.
pub fn parts(conn: &Connection, id: &str) -> Result<Vec<String>> {
    let (mut all, mut i) = (vec![id.to_string()], 0);
    while i < all.len() {
        for (table, col) in PARTS {
            for r in rows(conn, &format!("SELECT id FROM {table} WHERE {col}=?"), [&all[i]])? {
                if let Some(p) = r["id"].as_str() { if !all.iter().any(|a| a == p) { all.push(p.into()); } }
            }
        }
        i += 1;
    }
    all.remove(0);
    Ok(all)
}

/// Permanent. Only allowed from the trash, and never touches files on disk.
pub fn purge(conn: &Connection, id: &str) -> Result<()> {
    let found: Option<(String, Option<i64>)> = conn.query_row("SELECT title, deleted_at FROM record WHERE id=?", [id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
    // Already gone, for example together with its main task.
    let Some((title, deleted)) = found else { return Ok(()) };
    if deleted.is_none() { return Err(Error::invalid("Move it to the trash first.")); }
    let with = remove(conn, id)?;
    log(conn, None, "purged", &format!("Permanently removed \"{title}\"{}", if with == 0 { String::new() } else { format!(" and {with} that belonged to it") }))
}

/// Deletes a record with everything that belongs to it, and returns how many parts that were.
fn remove(conn: &Connection, id: &str) -> Result<usize> {
    let with = parts(conn, id)?;
    for one in with.iter().rev().map(String::as_str).chain([id]) {
        conn.execute("DELETE FROM search_doc WHERE entity_id=?", [one])?;
        conn.execute("DELETE FROM record WHERE id=?", [one]).map_err(|e| if e.to_string().contains("FOREIGN KEY") {
            Error::invalid("Something still depends on this item, so it cannot be removed.")
        } else { e.into() })?;
    }
    Ok(with.len())
}

/// Removes the next task that finishing `id` created, as part of undoing that. If it was
/// used in the meantime in any way, it stays. Returns whether it was removed.
pub fn take_back(conn: &Connection, id: &str, next: &str) -> Result<bool> {
    let same: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM task a JOIN task b ON b.series_id=a.series_id AND b.occurrence_date>a.occurrence_date WHERE a.id=? AND b.id=?)", [id, next], |r| r.get(0))?;
    let mut all = parts(conn, next)?;
    let steps: i64 = conn.query_row("SELECT count(*) FROM task t JOIN record r ON r.id=t.id WHERE t.parent_id=? AND r.deleted_at IS NULL", [id], |r| r.get(0))?;
    if !same || all.len() as i64 != steps { return Ok(false); }
    all.push(next.into());
    for one in &all {
        let used: bool = conn.query_row("SELECT updated_at<>created_at OR EXISTS(SELECT 1 FROM reminder WHERE record_id=?1) OR EXISTS(SELECT 1 FROM link WHERE from_id=?1 OR to_id=?1) FROM record WHERE id=?1", [one], |r| r.get(0))?;
        if used { return Ok(false); }
    }
    let title: String = conn.query_row("SELECT title FROM record WHERE id=?", [next], |r| r.get(0))?;
    remove(conn, next)?;
    log(conn, None, "purged", &format!("Undone, so the next \"{title}\" was taken back"))?;
    Ok(true)
}

pub fn link(conn: &Connection, from: &str, to: &str, role: &str) -> Result<()> {
    if from == to { return Err(Error::invalid("An item cannot be linked to itself.")); }
    let known: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM link WHERE (from_id=?1 AND to_id=?2) OR (from_id=?2 AND to_id=?1))", [from, to], |r| r.get(0))?;
    if !known {
        conn.execute("INSERT INTO link(from_id,to_id,role,created_at) VALUES(?,?,?,?)", params![from, to, role, now_ms()])?;
    }
    Ok(())
}
pub fn unlink(conn: &Connection, a: &str, b: &str) -> Result<()> {
    conn.execute("DELETE FROM link WHERE (from_id=?1 AND to_id=?2) OR (from_id=?2 AND to_id=?1)", [a, b])?;
    Ok(())
}

pub fn set_tags(conn: &Connection, id: &str, names: &[String]) -> Result<()> {
    conn.execute("DELETE FROM record_tag WHERE record_id=?", [id])?;
    for n in names.iter().map(|n| n.trim().trim_start_matches('#')).filter(|n| !n.is_empty() && n.len() <= 60) {
        conn.execute("INSERT INTO tag(id,name) VALUES(?,?) ON CONFLICT(name) DO NOTHING", params![new_id(), n])?;
        conn.execute("INSERT OR IGNORE INTO record_tag(record_id,tag_id) SELECT ?, id FROM tag WHERE name=?", params![id, n])?;
    }
    conn.execute("DELETE FROM tag WHERE id NOT IN (SELECT tag_id FROM record_tag)", [])?;
    index(conn, id)
}

pub fn set_contact_emails(conn: &Connection, id: &str, emails: &[String]) -> Result<()> {
    conn.execute("DELETE FROM contact_email WHERE contact_id=?", [id])?;
    for (i, e) in emails.iter().map(|e| e.trim()).filter(|e| !e.is_empty()).enumerate() {
        if !e.contains('@') || e.contains(char::is_whitespace) { return Err(Error::invalid(format!("\"{e}\" is not an email address."))); }
        let owner: Option<String> = conn.query_row("SELECT r.title FROM contact_email c JOIN record r ON r.id = c.contact_id WHERE c.email_key=?", [e.to_lowercase()], |r| r.get(0)).optional()?;
        if let Some(o) = owner { return Err(Error::new("duplicate", format!("{e} already belongs to \"{o}\"."))); }
        conn.execute("INSERT INTO contact_email(email_key,contact_id,email,is_primary) VALUES(?,?,?,?)", params![e.to_lowercase(), id, e, i == 0])?;
    }
    index(conn, id)
}

pub fn index(conn: &Connection, id: &str) -> Result<()> {
    let r = get(conn, id)?;
    let k = kind(r["record_kind"].as_str().unwrap_or_default())?;
    let mut body: Vec<String> = k.search.iter().filter_map(|c| r[*c].as_str().map(String::from)).collect();
    body.extend(k.cols.iter().filter(|c| matches!(c.1, Ref(..))).filter_map(|c| r[format!("{}_label", c.0)].as_str().map(String::from)));
    for sql in ["SELECT g.name FROM record_tag t JOIN tag g ON g.id=t.tag_id WHERE t.record_id=?", "SELECT email FROM contact_email WHERE contact_id=?"] {
        let mut s = conn.prepare_cached(sql)?;
        for v in s.query_map([id], |r| r.get::<_, String>(0))? { body.push(v?); }
    }
    if !r["deleted_at"].is_null() {
        conn.execute("DELETE FROM search_doc WHERE entity_kind=? AND entity_id=?", params![k.name, id])?;
        return Ok(());
    }
    if k.name == "file" {
        if let Some(f) = r["folder_id"].as_str() { body.push(crate::docs::folder_names(conn, f)?.join(" ")); }
        body.extend(conn.query_row("SELECT content_text FROM file WHERE id=?", [id], |r| r.get::<_, Option<String>>(0))?);
    }
    conn.execute("INSERT INTO search_doc(entity_kind,entity_id,title,body,is_archived) VALUES(?,?,?,?,?)
                  ON CONFLICT(entity_kind,entity_id) DO UPDATE SET title=excluded.title, body=excluded.body, is_archived=excluded.is_archived",
        params![k.name, id, r["title"].as_str(), body.join("\n"), !r["archived_at"].is_null()])?;
    Ok(())
}

pub fn log(conn: &Connection, id: Option<&str>, action: &str, summary: &str) -> Result<()> {
    conn.execute("INSERT INTO activity_log(id,record_id,action,summary,at) VALUES(?,?,?,?,?)", params![new_id(), id, action, summary, now_ms()])?;
    Ok(())
}

/// Turns typed words into a safe search: every word must match, as a word start.
pub fn fts_query(text: &str) -> String {
    text.split_whitespace().map(|w| w.replace('"', "")).filter(|w| !w.is_empty()).map(|w| format!("\"{w}\"*")).collect::<Vec<_>>().join(" ")
}

pub fn search(conn: &Connection, text: &str, limit: i64) -> Result<Vec<Value>> {
    let q = fts_query(text);
    if q.is_empty() { return Ok(vec![]); }
    // Rank within the most recent matches, so very common words stay fast.
    rows(conn, "SELECT d.entity_kind AS kind, d.entity_id AS id, d.title, d.is_archived,
                       snippet(search_fts, 1, '', '', ' … ', 12) AS snippet
                FROM search_fts JOIN search_doc d ON d.doc_id = search_fts.rowid
                WHERE search_fts MATCH ? ORDER BY d.is_archived, bm25(search_fts, 6.0, 1.0) LIMIT ?", params![q, limit])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn db() -> (tempfile::TempDir, Connection) {
        let d = tempfile::tempdir().unwrap();
        let c = crate::db::open(&d.path().join("t.db")).unwrap();
        (d, c)
    }
    fn f(v: Value) -> Map<String, Value> { v.as_object().unwrap().clone() }

    #[test]
    fn every_kind_can_be_created_listed_changed_and_removed() {
        let (_d, c) = db();
        let project = create(&c, "project", "P", Map::new()).unwrap();
        let app = create(&c, "application", "A", Map::new()).unwrap();
        let subject = create(&c, "subject", "S", Map::new()).unwrap();
        for k in KINDS {
            let mut m = Map::new();
            match k.name {
                "milestone" | "experiment" | "manuscript" => { m.insert("project_id".into(), json!(project)); }
                "interview" => { m.insert("application_id".into(), json!(app)); }
                "topic" => { m.insert("subject_id".into(), json!(subject)); }
                "expense" => { m.insert("amount_minor".into(), json!(1250)); m.insert("currency_code".into(), json!("USD")); }
                "file" => { m = f(json!({"storage_mode":"referenced","path":"C:\\a.pdf","path_key":"c:\\a.pdf","size_bytes":1,"origin":"picked"})); }
                _ => {}
            }
            let id = create(&c, k.name, &format!("Example {}", k.name), m).unwrap_or_else(|e| panic!("{}: {e}", k.name));
            assert!(list(&c, &Query { kind: k.name.into(), ..Default::default() }).unwrap()["total"].as_i64().unwrap() >= 1);
            update(&c, &id, Some("Renamed thing"), Map::new()).unwrap();
            assert!(purge(&c, &id).is_err(), "purge needs the trash first");
            set_state(&c, &id, "trash").unwrap();
            purge(&c, &id).unwrap();
        }
        assert_eq!(rows(&c, "PRAGMA foreign_key_check", []).unwrap().len(), 0);
        assert!(search(&c, "renamed", 10).unwrap().is_empty());
    }

    #[test]
    fn subtasks_have_one_level_and_follow_their_main_task() {
        let (_d, c) = db();
        let sub = |main: &str, t: &str| create(&c, "task", t, f(json!({"parent_id": main}))).unwrap();
        let state = |id: &str, col: &str| get(&c, id).unwrap()[col].is_null();
        let main = create(&c, "task", "Conference trip", Map::new()).unwrap();
        let (a, b, x) = (sub(&main, "Book the train"), sub(&main, "Print the poster"), sub(&main, "Old idea"));
        let positions: Vec<i64> = [&a, &b, &x].iter().map(|i| get(&c, i).unwrap()["position"].as_i64().unwrap()).collect();
        assert_eq!(positions, [1, 2, 3]);

        // One level only, never a circle, never below something that is gone.
        let other = create(&c, "task", "Alone", Map::new()).unwrap();
        let into = |id: &str, main: &str| update(&c, id, None, f(json!({"parent_id": main}))).map(|_| ()).map_err(|e| e.message);
        assert!(create(&c, "task", "Deep", f(json!({"parent_id": a}))).unwrap_err().message.contains("of its own"));
        assert!(into(&main, &other).unwrap_err().contains("has subtasks"));
        assert!(into(&other, &other).unwrap_err().contains("part of itself"));
        assert!(into(&other, "nothing").is_err());
        assert!(into(&other, &create(&c, "note", "Not a task", Map::new()).unwrap()).is_err());
        assert_eq!(get(&c, &other).unwrap()["status"], "inbox");
        into(&other, &main).unwrap();
        assert_eq!(get(&c, &other).unwrap()["status"], "not_started", "it leaves the inbox");
        update(&c, &other, None, f(json!({"parent_id": null}))).unwrap();

        // The list shows main tasks, and subtasks only with a day of their own.
        let shown = |main_only: bool| list(&c, &Query { kind: "task".into(), main_only, sort: Some("title".into()), ..Default::default() }).unwrap();
        assert_eq!((shown(true)["total"].as_i64(), shown(false)["total"].as_i64()), (Some(2), Some(5)));
        update(&c, &a, None, f(json!({"due_date": "2027-01-10", "status": "completed"}))).unwrap();
        let v = shown(true);
        assert_eq!(v["total"], 3);
        let row = |t: &str| v["rows"].as_array().unwrap().iter().find(|r| r["title"] == t).unwrap().clone();
        assert_eq!((row("Conference trip")["subtasks"].as_i64(), row("Conference trip")["subtasks_done"].as_i64(), row("Book the train")["parent_id_label"].as_str()), (Some(3), Some(1), Some("Conference trip")));

        // Trash and archive take the subtasks along and bring back only those.
        std::thread::sleep(std::time::Duration::from_millis(3));
        set_state(&c, &x, "trash").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(3));
        set_state(&c, &main, "trash").unwrap();
        assert!(!state(&b, "deleted_at") && search(&c, "poster", 5).unwrap().is_empty());
        assert!(set_state(&c, &b, "restore").unwrap_err().message.contains("Restore that one first"));
        assert!(create(&c, "task", "Late", f(json!({"parent_id": main}))).unwrap_err().message.contains("in the trash"));
        set_state(&c, &main, "restore").unwrap();
        assert!(state(&a, "deleted_at") && state(&b, "deleted_at") && !state(&x, "deleted_at"), "the one removed earlier stays removed");
        assert_eq!(search(&c, "poster", 5).unwrap().len(), 1);
        set_state(&c, &main, "archive").unwrap();
        assert!(!state(&b, "archived_at"));
        set_state(&c, &main, "unarchive").unwrap();
        assert!(state(&b, "archived_at"));

        // Meanwhile the main task became a subtask: the old step comes back on its own.
        for s in [&a, &b] { update(&c, s, None, f(json!({"parent_id": null}))).unwrap(); }
        into(&main, &other).unwrap();
        set_state(&c, &x, "restore").unwrap();
        assert!(state(&x, "parent_id"));

        // Removing for good leaves nothing behind, also when both are listed.
        set_state(&c, &main, "trash").unwrap();
        set_state(&c, &other, "trash").unwrap();
        for id in [&other, &main] { purge(&c, id).unwrap(); }
        assert!(get(&c, &main).is_err() && search(&c, "conference", 5).unwrap().is_empty());
        assert_eq!(rows(&c, "SELECT 1 FROM record r WHERE r.kind='task' AND NOT EXISTS (SELECT 1 FROM task t WHERE t.id=r.id)", []).unwrap().len(), 0);
    }

    #[test]
    fn deleting_something_for_good_leaves_no_remains_of_its_parts() {
        let (_d, c) = db();
        let project = create(&c, "project", "Bridge", Map::new()).unwrap();
        let step = create(&c, "milestone", "Foundation", f(json!({"project_id": project}))).unwrap();
        let path = create(&c, "learning_path", "Statics", Map::new()).unwrap();
        let topic = create(&c, "topic", "Beams", f(json!({"path_id": path}))).unwrap();
        create(&c, "topic", "Bending", f(json!({"path_id": path, "parent_id": topic}))).unwrap();
        let other = create(&c, "project", "Garden", Map::new()).unwrap();
        create(&c, "milestone", "Fence", f(json!({"project_id": other}))).unwrap();
        for id in [&project, &path] { set_state(&c, id, "trash").unwrap(); purge(&c, id).unwrap(); }
        assert!(get(&c, &step).is_err());
        for (word, left) in [("foundation", 0), ("beams", 0), ("bending", 0), ("fence", 1)] { assert_eq!(search(&c, word, 10).unwrap().len(), left, "{word}"); }
        let names: Vec<Value> = rows(&c, "SELECT title FROM record ORDER BY title", []).unwrap().into_iter().map(|r| r["title"].clone()).collect();
        assert_eq!(names, ["Fence", "Garden"]);
    }

    #[test]
    fn rejects_bad_input_and_injection() {
        let (_d, c) = db();
        assert!(create(&c, "task", "  ", Map::new()).is_err());
        assert!(create(&c, "task", "x", f(json!({"status":"nonsense"}))).is_err());
        assert!(create(&c, "task", "x", f(json!({"due_time":"10:00"}))).is_err());
        assert!(create(&c, "task", "x", f(json!({"title; DROP TABLE record":"1"}))).is_err());
        assert!(list(&c, &Query { kind: "task".into(), sort: Some("1; DROP TABLE record".into()), ..Default::default() }).is_err());
        assert!(list(&c, &Query { kind: "task".into(), text: Some("\" OR 1=1 --".into()), ..Default::default() }).is_ok());
        create(&c, "task", "'); DROP TABLE record; --", Map::new()).unwrap();
        assert_eq!(list(&c, &Query { kind: "task".into(), ..Default::default() }).unwrap()["total"], 1);
    }

    #[test]
    fn stage_changes_are_kept_and_labels_resolved() {
        let (_d, c) = db();
        let id = create(&c, "application", "PhD", f(json!({"app_type":"phd","department":"Physics","deadline_date":"2027-01-15","deadline_time":"17:00","deadline_tz":"Asia/Tokyo"}))).unwrap();
        let r = get(&c, &id).unwrap();
        assert_eq!((r["stage_id_label"].as_str(), r["department"].as_str()), (Some("Interested"), Some("Physics")));
        assert_eq!(r["deadline_at"], 1_800_000_000_000i64 / 1000 * 1000 - 1_800_000_000_000i64 + crate::dates::to_utc_ms("2027-01-15", "08:00", "UTC").unwrap());
        let next: String = c.query_row("SELECT id FROM pipeline_stage WHERE name='Submitted'", [], |r| r.get(0)).unwrap();
        update(&c, &id, None, f(json!({"stage_id": next}))).unwrap();
        let d = detail(&c, &id).unwrap();
        assert_eq!((d["history"][0]["from_value"].as_str(), d["history"][0]["to_value"].as_str()), (Some("Interested"), Some("Submitted")));
    }

    #[test]
    fn links_tags_emails_and_search() {
        let (_d, c) = db();
        let p = create(&c, "contact", "Zoë Example", Map::new()).unwrap();
        let q = create(&c, "contact", "Other", Map::new()).unwrap();
        let t = create(&c, "task", "Write proposal", Map::new()).unwrap();
        link(&c, &t, &p, "related").unwrap();
        link(&c, &p, &t, "related").unwrap();
        assert_eq!(detail(&c, &p).unwrap()["links"].as_array().unwrap().len(), 1);
        set_contact_emails(&c, &p, &["Zoe@Example.org".into()]).unwrap();
        assert_eq!(set_contact_emails(&c, &q, &["zoe@example.org".into()]).unwrap_err().code, "duplicate");
        set_tags(&c, &t, &["#urgent".into(), "Urgent".into()]).unwrap();
        assert_eq!(detail(&c, &t).unwrap()["tags"].as_array().unwrap().len(), 1);
        for (w, n) in [("zoe", 1), ("propos", 1), ("urgent", 1), ("example.org", 1), ("nothing", 0)] {
            assert_eq!(search(&c, w, 10).unwrap().len(), n, "{w}");
        }
        set_state(&c, &p, "trash").unwrap();
        assert!(search(&c, "zoe", 10).unwrap().is_empty());
    }
}
