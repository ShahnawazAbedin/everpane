//! A small simulated Gmail for tests and the `simulator` test build. It listens
//! on this computer only and is never part of the normal application.

use super::{unpercent, Endpoints};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

const DAY: i64 = 86_400_000;

#[derive(Default)]
struct State {
    mail: Vec<Value>,
    history: Vec<(u64, Value)>,
    now: u64,
    oldest: u64,
    token: u32,
    slow: u32,
    requests: usize,
    revoked: bool,
}

pub struct Fake {
    state: Arc<Mutex<State>>,
    base: String,
}

impl Fake {
    pub fn start() -> Fake {
        let l = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let base = format!("http://{}", l.local_addr().expect("an address"));
        let state = Arc::new(Mutex::new(State { now: 1000, oldest: 1000, ..Default::default() }));
        let s = state.clone();
        std::thread::spawn(move || for c in l.incoming().flatten() { let s = s.clone(); std::thread::spawn(move || { let _ = serve(c, &s); }); });
        Fake { state, base }
    }
    pub fn endpoints(&self) -> Endpoints {
        Endpoints { auth: format!("{}/auth", self.base), token: format!("{}/token", self.base), revoke: format!("{}/revoke", self.base), api: format!("{}/api", self.base) }
    }

    pub fn add(&self, thread: &str, from: &str, to: &str, subject: &str, text: &str, days_ago: i64, labels: &[&str], files: &[&str], bulk: bool) -> String {
        let mut s = self.state.lock().unwrap();
        let id = format!("m{:05}", s.mail.len());
        let mut headers = vec![json!({"name":"From","value":from}), json!({"name":"To","value":to}), json!({"name":"Subject","value":subject})];
        if bulk { headers.push(json!({"name":"List-Unsubscribe","value":"<https://example.com>"})); }
        let mut parts = vec![json!({"mimeType":"text/plain","filename":"","body":{"data":URL_SAFE_NO_PAD.encode(text)}})];
        parts.extend(files.iter().map(|f| json!({"mimeType":"application/pdf","filename":f,"body":{"attachmentId":"x"}})));
        let at = crate::db::now_ms() - days_ago * DAY - 3_600_000 + s.mail.len() as i64;
        let m = json!({"id":id,"threadId":if thread.is_empty() { format!("t-{id}") } else { thread.into() },"labelIds":labels,"internalDate":at.to_string(),"payload":{"mimeType":"multipart/mixed","filename":"","headers":headers,"body":{},"parts":parts}});
        s.now += 1;
        let entry = (s.now, json!({"messagesAdded":[{"message":{"id":id,"threadId":m["threadId"],"labelIds":labels}}]}));
        s.history.push(entry);
        s.mail.push(m);
        id
    }
    pub fn receive(&self, from: &str, subject: &str, text: &str, days_ago: i64, labels: &[&str]) -> String {
        self.add("", from, "me@example.com", subject, text, days_ago, &[&["INBOX"], labels].concat(), &[], false)
    }
    pub fn fill(&self, n: usize) {
        for i in 0..n {
            let l: &[&str] = match i % 25 { 3 => &["SPAM"], 7 => &["TRASH"], 11 => &["DRAFT"], 15 => &["SENT"], _ => &["INBOX"] };
            self.add(&format!("t{}", i / 2), "Person <person@example.com>", "me@example.com", &format!("Subject {}", i / 2), "Just some words about the weather.", (i % 300) as i64, l, &[], false);
        }
    }
    pub fn visible(&self) -> usize { self.state.lock().unwrap().mail.iter().filter(|m| !["SPAM", "TRASH", "DRAFT"].iter().any(|l| has(m, l))).count() }
    pub fn requests(&self) -> usize { self.state.lock().unwrap().requests }
    pub fn slow_down(&self, n: u32) { self.state.lock().unwrap().slow = n; }
    pub fn expire_token(&self) { self.state.lock().unwrap().token += 1; }
    pub fn revoke_all(&self) { self.state.lock().unwrap().revoked = true; }
    pub fn forget_history(&self) { let mut s = self.state.lock().unwrap(); s.now += 100; s.oldest = s.now; }
    pub fn trash(&self, id: &str) {
        let mut s = self.state.lock().unwrap();
        s.now += 1;
        let n = s.now;
        if let Some(m) = s.mail.iter_mut().find(|m| m["id"] == id) { m["labelIds"] = json!(["TRASH"]); }
        s.history.push((n, json!({"labelsAdded":[{"message":{"id":id,"labelIds":["TRASH"]},"labelIds":["TRASH"]}]})));
    }

    /// A believable mailbox for looking at the interface. All people are invented.
    pub fn sample_mailbox(&self) {
        let me = "me@example.com";
        let a = |t: &str, f: &str, s: &str, x: &str, d: i64| { self.add(t, f, me, s, x, d, &["INBOX"], &[], false) };
        let mine = |t: &str, to: &str, s: &str, x: &str, d: i64, files: &[&str]| { self.add(t, "Sam Example <me@example.com>", to, s, x, d, &["SENT"], files, false) };
        let (kim, rec) = ("Prof. Mina Kim <m.kim@cs.example.edu>", "Jonas Weber <jonas.weber@talent.example.com>");
        mine("phd", "m.kim@cs.example.edu", "PhD position in machine learning", "Dear Prof. Kim,\n\nI am interested in your PhD position. Is it still open?", 9, &[]);
        a("phd", kim, "Re: PhD position in machine learning", "Dear Sam,\n\nThank you for your message. The position is still open. Could you please send me your CV and transcript? The application deadline is 25 January 2027 at 17:00.\n\nBest regards,\nMina Kim", 2);
        a("int", rec, "Interview for the Data Engineer position", "Hi Sam,\n\nThank you for your application. We would like to invite you to an online interview for the position. Are you available on 8 January 2027 at 10:30?\n\nBest,\nJonas", 1);
        a("data", "Dr. Leila Haddad <leila@lab.example.org>", "Dataset access", "Hi Sam,\n\nI will send you the dataset next week, once our ethics office signs the form.\n\nLeila", 3);
        mine("follow", "admissions@grad.example.ac.uk", "Question about scholarship documents", "Dear Admissions Team,\n\nCould you please confirm whether a language certificate is required for the scholarship?\n\nKind regards,\nSam", 12, &[]);
        a("meet", "Omar Silva <omar@example.org>", "Workshop paper", "Hi Sam,\n\nLet us meet on 6 January 2027 at 14:00 to discuss the workshop paper.\n\nOmar", 1);
        mine("promise", "omar@example.org", "Draft of section 3", "Hi Omar,\n\nI will send you the revised draft by Friday.\n\nSam", 1, &[]);
        a("rej", "Careers <no-reply@careers.example.com>", "Your application", "Dear Sam,\n\nWe regret to inform you that your application for the position of Analyst was not successful.", 6);
        a("done", kim, "Reading list", "Dear Sam,\n\nCould you please send me your slides from the seminar?\n\nMina Kim", 8);
        mine("done", "m.kim@cs.example.edu", "Re: Reading list", "Dear Prof. Kim,\n\nPlease find the slides attached.\n\nSam", 7, &["seminar-slides.pdf"]);
        self.add("news", "Conference News <news@list.example.org>", me, "Call for papers: Example Conference 2027", "The submission deadline is 1 March 2027. Submit your paper on our website.", 4, &["INBOX"], &[], true);
        for i in 0..240 { a(&format!("old{i}"), "Archive Person <person@example.com>", &format!("Older message {}", i + 1), "Hello Sam,\n\nThis is an ordinary message about nothing in particular.", 30 + i * 3); }
    }
}

fn has(m: &Value, l: &str) -> bool { m["labelIds"].as_array().is_some_and(|a| a.iter().any(|x| x == l)) }

fn serve(mut c: TcpStream, state: &Mutex<State>) -> std::io::Result<()> {
    let mut raw = vec![];
    let mut buf = [0u8; 8192];
    let head_end = loop {
        let n = c.read(&mut buf)?;
        if n == 0 { return Ok(()); }
        raw.extend_from_slice(&buf[..n]);
        if let Some(i) = raw.windows(4).position(|w| w == b"\r\n\r\n") { break i + 4; }
    };
    let head = String::from_utf8_lossy(&raw[..head_end]).to_string();
    let len: usize = head.lines().find_map(|l| l.to_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok())).unwrap_or(0);
    while raw.len() < head_end + len { let n = c.read(&mut buf)?; if n == 0 { break; } raw.extend_from_slice(&buf[..n]); }
    let url = head.split_whitespace().nth(1).unwrap_or("/").to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    let q = |k: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|(a, _)| *a == k).map(|(_, v)| unpercent(v));
    if path == "/auth" {
        let to = format!("{}?code=simulated&state={}", q("redirect_uri").unwrap_or_default(), q("state").unwrap_or_default());
        return write!(c, "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    }
    let (status, body) = answer(path, &q, &head, &mut state.lock().unwrap());
    let body = body.to_string();
    write!(c, "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
}

fn answer(path: &str, q: &dyn Fn(&str) -> Option<String>, head: &str, s: &mut State) -> (u16, Value) {
    let error = |code: u16, reason: &str| (code, json!({"error":{"code":code,"errors":[{"reason":reason}]}}));
    match path {
        "/token" if s.revoked => return (400, json!({"error":"invalid_grant"})),
        "/token" => return (200, json!({"access_token":format!("token-{}", s.token),"refresh_token":"simulated","expires_in":3600,"scope":super::SCOPE})),
        "/revoke" => { s.revoked = false; return (200, json!({})); }
        _ => {}
    }
    s.requests += 1;
    if !head.to_lowercase().contains(&format!("authorization: bearer token-{}\r", s.token)) { return error(401, "authError"); }
    if s.slow > 0 { s.slow -= 1; return error(429, "rateLimitExceeded"); }
    let page = |n: usize, total: usize, size: usize| (n + size < total).then(|| (n + size).to_string());
    let start: usize = q("pageToken").and_then(|t| t.parse().ok()).unwrap_or(0);
    let size: usize = q("maxResults").and_then(|t| t.parse().ok()).unwrap_or(100);
    match path.trim_start_matches("/api") {
        "/profile" => (200, json!({"emailAddress":"me@example.com","messagesTotal":s.mail.len(),"historyId":s.now.to_string()})),
        "/labels" => (200, json!({"labels":[{"id":"INBOX","name":"INBOX","type":"system"},{"id":"SENT","name":"SENT","type":"system"},{"id":"Label_1","name":"PhD","type":"user"},{"id":"Label_2","name":"Jobs","type":"user"}]})),
        "/messages" => {
            let after = q("q").and_then(|v| v.strip_prefix("after:").map(|d| d.replace('/', "-"))).and_then(|d| crate::dates::to_utc_ms(&d, "00:00", "UTC").ok()).unwrap_or(0);
            let label = q("labelIds");
            let junk = q("includeSpamTrash").as_deref() == Some("true");
            let mut v: Vec<&Value> = s.mail.iter().filter(|m| (junk || !has(m, "SPAM") && !has(m, "TRASH")) && label.as_ref().is_none_or(|l| has(m, l)) && m["internalDate"].as_str().unwrap().parse::<i64>().unwrap() >= after).collect();
            v.sort_by_key(|m| std::cmp::Reverse(m["internalDate"].as_str().unwrap().parse::<i64>().unwrap()));
            let ids: Vec<Value> = v.iter().skip(start).take(size).map(|m| json!({"id":m["id"],"threadId":m["threadId"]})).collect();
            let mut out = json!({"messages":ids,"resultSizeEstimate":v.len()});
            if let Some(t) = page(start, v.len(), size) { out["nextPageToken"] = json!(t); }
            (200, out)
        }
        "/history" => {
            let from: u64 = q("startHistoryId").and_then(|t| t.parse().ok()).unwrap_or(0);
            if from < s.oldest { return error(404, "notFound"); }
            (200, json!({"history":s.history.iter().filter(|h| h.0 > from).map(|h| h.1.clone()).collect::<Vec<_>>(),"historyId":s.now.to_string()}))
        }
        p => {
            if let Some(id) = p.strip_prefix("/messages/") { return s.mail.iter().find(|m| m["id"] == id).map_or_else(|| error(404, "notFound"), |m| (200, m.clone())); }
            if let Some(id) = p.strip_prefix("/threads/") { return (200, json!({"messages":s.mail.iter().filter(|m| m["threadId"] == id).cloned().collect::<Vec<_>>()})); }
            error(404, "notFound")
        }
    }
}
