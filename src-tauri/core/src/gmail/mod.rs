//! Google sign-in (OAuth 2.0 for desktop apps with PKCE) and a read-only Gmail client.
//! Everpane never sees the Google password and asks for `gmail.readonly` only.

#[cfg(any(test, feature = "simulator"))]
pub mod fake;
pub mod sync;

use crate::{Error, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const SCOPE: &str = "https://www.googleapis.com/auth/gmail.readonly";

/// Google's addresses. Tests point these at a simulated server on this computer.
#[derive(Clone)]
pub struct Endpoints {
    pub auth: String,
    pub token: String,
    pub revoke: String,
    pub api: String,
}
impl Default for Endpoints {
    fn default() -> Self {
        Self {
            auth: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            token: "https://oauth2.googleapis.com/token".into(),
            revoke: "https://oauth2.googleapis.com/revoke".into(),
            api: "https://gmail.googleapis.com/gmail/v1/users/me".into(),
        }
    }
}

/// The user's own Google Cloud desktop client. Kept in Windows Credential Manager.
#[derive(Clone, Serialize, Deserialize)]
pub struct Client {
    pub id: String,
    pub secret: String,
}
impl Client {
    pub fn check(&self) -> Result<()> {
        if !self.id.ends_with(".apps.googleusercontent.com") || self.id.contains(char::is_whitespace) {
            return Err(Error::invalid("This is not a Google client ID. It ends with .apps.googleusercontent.com."));
        }
        if self.secret.trim().is_empty() {
            return Err(Error::invalid("Enter the client secret shown beside the client ID."));
        }
        Ok(())
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .tls_config(ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).build())
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(60)))
        .timeout_connect(Some(Duration::from_secs(15)))
        .user_agent("Everpane")
        .max_redirects(0)
        .build()
        .into()
}

fn offline(e: ureq::Error) -> Error {
    Error::new("offline", match e {
        ureq::Error::Timeout(_) => "Google did not answer in time. Everpane will continue from here next time.",
        _ => "Google could not be reached. Check the internet connection.",
    })
}

pub(crate) fn percent(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
fn unpercent(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        match hex { Some(v) => { out.push(v); i += 3; } None => { out.push(if b[i] == b'+' { b' ' } else { b[i] }); i += 1; } }
    }
    String::from_utf8_lossy(&out).into()
}
fn random() -> String {
    URL_SAFE_NO_PAD.encode([uuid::Uuid::new_v4().into_bytes(), uuid::Uuid::new_v4().into_bytes(), uuid::Uuid::new_v4().into_bytes()].concat())
}

pub struct SignIn {
    listener: TcpListener,
    verifier: String,
    state: String,
    redirect: String,
    pub url: String,
}

pub struct Tokens {
    pub access: String,
    pub refresh: String,
}

impl SignIn {
    /// Opens a one-time listener on this computer only and prepares the address
    /// for the system browser.
    pub fn start(ep: &Endpoints, client: &Client) -> Result<SignIn> {
        client.check()?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let redirect = format!("http://127.0.0.1:{}", listener.local_addr()?.port());
        let (verifier, state) = (random(), random());
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        let url = format!(
            "{}?response_type=code&client_id={}&redirect_uri={}&scope={}&code_challenge={challenge}&code_challenge_method=S256&state={state}&access_type=offline&prompt=consent",
            ep.auth, percent(&client.id), percent(&redirect), percent(SCOPE)
        );
        Ok(SignIn { listener, verifier, state, redirect, url })
    }

    /// Waits for Google to send the browser back, then finishes the sign-in.
    pub fn finish(self, ep: &Endpoints, client: &Client, cancel: &AtomicBool, wait: Duration) -> Result<Tokens> {
        let end = Instant::now() + wait;
        let code = loop {
            if cancel.load(Ordering::Relaxed) { return Err(Error::new("cancelled", "The sign-in was cancelled.")); }
            if Instant::now() > end { return Err(Error::new("timeout", "The sign-in was not finished in time. Please try again.")); }
            match self.listener.accept() {
                Ok((s, _)) => if let Some(answer) = self.read_redirect(s)? { break answer?; },
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(120)),
                Err(e) => return Err(e.into()),
            }
        };
        let body = [("grant_type", "authorization_code"), ("code", &code), ("client_id", &client.id), ("client_secret", client.secret.trim()), ("redirect_uri", &self.redirect), ("code_verifier", &self.verifier)];
        let v = token_request(ep, &body)?;
        if !v["scope"].as_str().unwrap_or(SCOPE).split(' ').any(|s| s == SCOPE) {
            return Err(Error::new("scope", "Permission to read Gmail was not ticked. Connect again and tick the Gmail box."));
        }
        match (v["access_token"].as_str(), v["refresh_token"].as_str()) {
            (Some(a), Some(r)) => Ok(Tokens { access: a.into(), refresh: r.into() }),
            _ => Err(Error::new("auth", "Google did not return a lasting sign-in. Please try again.")),
        }
    }

    /// Returns None for unrelated requests, such as the browser asking for an icon.
    fn read_redirect(&self, mut s: TcpStream) -> Result<Option<Result<String>>> {
        s.set_nonblocking(false)?;
        s.set_read_timeout(Some(Duration::from_secs(3)))?;
        let mut buf = [0u8; 8192];
        let n = s.read(&mut buf).unwrap_or(0);
        let head = String::from_utf8_lossy(&buf[..n]).to_string();
        let query = head.split_whitespace().nth(1).and_then(|p| p.split_once('?')).map(|(_, q)| q.to_string()).unwrap_or_default();
        let get = |k: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|(a, _)| *a == k).map(|(_, v)| unpercent(v));
        // Another program could call this port. Without the secret state it is ignored.
        let answer = if get("state").as_deref() != Some(&self.state) { None } else if let Some(c) = get("code") { Some(Ok(c)) } else {
            Some(Err(Error::new("denied", "Access was not granted in the browser. Nothing was connected.")))
        };
        let (status, text) = match &answer {
            Some(Ok(_)) => ("200 OK", "Signed in. You can close this tab and return to Everpane."),
            Some(Err(_)) => ("200 OK", "Nothing was connected. You can close this tab and return to Everpane."),
            None => ("404 Not Found", "Nothing here."),
        };
        let page = format!("<!doctype html><meta charset=utf-8><title>Everpane</title><body style=\"font:16px 'Segoe UI',sans-serif;display:grid;place-items:center;height:90vh;margin:0\"><p>{text}</p>");
        let _ = write!(s, "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{page}", page.len());
        Ok(answer)
    }
}

fn token_request(ep: &Endpoints, form: &[(&str, &str)]) -> Result<Value> {
    let mut r = agent().post(&ep.token).send_form(form.iter().copied()).map_err(offline)?;
    let status = r.status().as_u16();
    let v: Value = r.body_mut().read_json().unwrap_or(Value::Null);
    if status == 200 { return Ok(v); }
    // Only Google's short error code is used; responses are never logged.
    Err(match v["error"].as_str().unwrap_or("") {
        "invalid_grant" => Error::new("expired", "Google no longer accepts the saved sign-in. Reconnect Gmail to continue."),
        "invalid_client" => Error::new("client", "Google does not recognise the client ID or secret. Check them under Integrations."),
        _ if status >= 500 => Error::new("offline", "Google's sign-in service has a problem. Try again later."),
        other => Error::new("auth", format!("Google refused the sign-in ({other}).")),
    })
}

pub fn revoke(ep: &Endpoints, refresh: &str) -> Result<()> {
    let r = agent().post(&ep.revoke).send_form([("token", refresh)]).map_err(offline)?;
    // 400 means the token was already invalid, which is the wanted end state.
    if matches!(r.status().as_u16(), 200 | 400) { Ok(()) } else { Err(Error::new("auth", "Google could not confirm that access was removed.")) }
}

/// A read-only Gmail connection. The access token exists only in memory.
pub struct Gmail {
    ep: Endpoints,
    client: Client,
    refresh: String,
    access: Mutex<Option<(String, Instant)>>,
    agent: ureq::Agent,
}

impl Gmail {
    pub fn new(ep: Endpoints, client: Client, tokens: Tokens) -> Gmail {
        let access = (!tokens.access.is_empty()).then(|| (tokens.access, Instant::now() + Duration::from_secs(3000)));
        Gmail { ep, client, refresh: tokens.refresh, access: Mutex::new(access), agent: agent() }
    }

    fn token(&self, renew: bool) -> Result<String> {
        let mut a = self.access.lock().unwrap_or_else(|p| p.into_inner());
        if let Some((t, until)) = a.as_ref().filter(|_| !renew) {
            if Instant::now() < *until { return Ok(t.clone()); }
        }
        let v = token_request(&self.ep, &[("grant_type", "refresh_token"), ("refresh_token", &self.refresh), ("client_id", &self.client.id), ("client_secret", self.client.secret.trim())])?;
        let t = v["access_token"].as_str().ok_or_else(|| Error::new("auth", "Google did not renew the sign-in."))?.to_string();
        *a = Some((t.clone(), Instant::now() + Duration::from_secs(v["expires_in"].as_u64().unwrap_or(3600).saturating_sub(120))));
        Ok(t)
    }

    /// GET with renewal after 401 and growing pauses when Google asks to slow down.
    pub fn get(&self, path: &str, cancel: &AtomicBool) -> Result<Value> {
        let mut renewed = false;
        let mut pause = Duration::from_millis(800);
        for attempt in 0..7 {
            if cancel.load(Ordering::Relaxed) { return Err(Error::new("cancelled", "Cancelled.")); }
            let token = self.token(false)?;
            let sent = self.agent.get(format!("{}{path}", self.ep.api)).header("Authorization", format!("Bearer {token}")).call();
            let mut r = match sent {
                Ok(r) => r,
                Err(e) if attempt >= 3 => return Err(offline(e)),
                Err(_) => { wait(pause, cancel); pause *= 2; continue; }
            };
            let status = r.status().as_u16();
            if status == 200 {
                return r.body_mut().with_config().limit(80 << 20).read_json().map_err(|_| Error::new("gmail", "Gmail sent an answer Everpane could not read."));
            }
            let retry = r.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
            let v: Value = r.body_mut().read_json().unwrap_or(Value::Null);
            let reason = v["error"]["errors"][0]["reason"].as_str().or(v["error"]["status"].as_str()).unwrap_or("").to_string();
            match status {
                401 if !renewed => { renewed = true; self.token(true)?; }
                401 => return Err(Error::new("expired", "Google no longer accepts the saved sign-in. Reconnect Gmail to continue.")),
                404 => return Err(Error::new("not_found", "Gmail no longer has this item.")),
                403 if reason.contains("accessNotConfigured") || reason.contains("SERVICE_DISABLED") => return Err(Error::new("client", "The Gmail API is not switched on in your Google Cloud project.")),
                403 if reason.to_lowercase().contains("dailylimit") => return Err(Error::new("quota", "Today's Gmail limit for this project is used up. Continue tomorrow.")),
                429 | 500..=599 => { wait(retry.map(Duration::from_secs).unwrap_or(pause).min(Duration::from_secs(60)), cancel); pause *= 2; }
                403 if reason.to_lowercase().contains("ratelimit") || reason == "RESOURCE_EXHAUSTED" => { wait(pause, cancel); pause *= 2; }
                403 => return Err(Error::new("scope", "Google does not allow Everpane to read this mailbox. Reconnect and tick the Gmail box.")),
                _ => return Err(Error::new("gmail", format!("Gmail answered with an unexpected status ({status})."))),
            }
        }
        Err(Error::new("quota", "Gmail keeps asking Everpane to slow down. Continue in a few minutes."))
    }
}

fn wait(d: Duration, cancel: &AtomicBool) {
    let end = Instant::now() + d;
    while Instant::now() < end && !cancel.load(Ordering::Relaxed) { std::thread::sleep(Duration::from_millis(50)); }
}

pub struct Message {
    pub id: String,
    pub thread_id: String,
    pub labels: Vec<String>,
    pub sent_at: i64,
    pub from_name: Option<String>,
    pub from_email: String,
    pub to: Vec<String>,
    pub subject: String,
    pub is_bulk: bool,
    pub attachments: Vec<String>,
    pub text: String,
}

pub fn address(s: &str) -> (Option<String>, String) {
    match (s.rfind('<'), s.rfind('>')) {
        (Some(a), Some(b)) if a < b => {
            let name = s[..a].trim().trim_matches('"').trim();
            ((!name.is_empty()).then(|| name.to_string()), s[a + 1..b].trim().to_lowercase())
        }
        _ => (None, s.trim().to_lowercase()),
    }
}

/// Reads the parts Everpane needs from Gmail's message format.
pub fn parse_message(v: &Value) -> Result<Message> {
    let bad = || Error::new("gmail", "Gmail sent a message Everpane could not read.");
    let header = |name: &str| v["payload"]["headers"].as_array().and_then(|h| h.iter().find(|x| x["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(name)))).and_then(|x| x["value"].as_str());
    let (from_name, from_email) = address(header("From").unwrap_or_default());
    let labels: Vec<String> = v["labelIds"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let (mut plain, mut html, mut attachments) = (String::new(), String::new(), vec![]);
    walk(&v["payload"], &mut plain, &mut html, &mut attachments, 0);
    let local = from_email.split('@').next().unwrap_or_default();
    let is_bulk = header("List-Unsubscribe").is_some() || header("List-Id").is_some()
        || header("Precedence").is_some_and(|p| matches!(p.to_lowercase().trim(), "bulk" | "list" | "junk"))
        || header("Auto-Submitted").is_some_and(|a| !a.eq_ignore_ascii_case("no"))
        || ["noreply", "no-reply", "donotreply", "do-not-reply", "notification", "mailer-daemon", "newsletter"].iter().any(|n| local.contains(n));
    Ok(Message {
        id: v["id"].as_str().ok_or_else(bad)?.into(),
        thread_id: v["threadId"].as_str().ok_or_else(bad)?.into(),
        labels,
        sent_at: v["internalDate"].as_str().and_then(|s| s.parse().ok()).or(v["internalDate"].as_i64()).ok_or_else(bad)?,
        from_name, from_email,
        to: [header("To"), header("Cc")].into_iter().flatten().flat_map(|h| h.split(',')).map(|a| address(a).1).filter(|a| a.contains('@')).collect(),
        subject: header("Subject").map(str::trim).filter(|s| !s.is_empty()).unwrap_or("(no subject)").to_string(),
        is_bulk, attachments,
        text: if plain.trim().is_empty() { html_to_text(&html) } else { plain },
    })
}

fn walk(part: &Value, plain: &mut String, html: &mut String, files: &mut Vec<String>, depth: u8) {
    if depth > 12 { return; }
    let name = part["filename"].as_str().unwrap_or_default();
    if !name.is_empty() {
        // Pictures inside a signature are not attachments a person sent on purpose.
        let inline = part["headers"].as_array().is_some_and(|h| h.iter().any(|x| x["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case("Content-ID"))));
        if !(inline && part["mimeType"].as_str().is_some_and(|m| m.starts_with("image/"))) { files.push(name.into()); }
        return;
    }
    if let Some(d) = part["body"]["data"].as_str() {
        let text = URL_SAFE_NO_PAD.decode(d.trim_end_matches('=')).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        match part["mimeType"].as_str() { Some("text/plain") => plain.push_str(&text), Some("text/html") => html.push_str(&text), _ => {} }
    }
    for p in part["parts"].as_array().into_iter().flatten() { walk(p, plain, html, files, depth + 1); }
}

pub fn html_to_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len() / 3);
    let lower = html.to_ascii_lowercase();
    let mut i = 0;
    while i < html.len() {
        if html.as_bytes()[i] == b'<' {
            let tag = &lower[i + 1..];
            if let Some(skip) = ["style", "script", "head", "blockquote", "title"].iter().find(|t| tag.starts_with(**t) && tag[t.len()..].starts_with(['>', ' ', '\n', '\t'])) {
                match lower[i..].find(&format!("</{skip}")) { Some(e) => { i += e + 2 + skip.len(); } None => break }
            }
            let name: String = tag.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
            if matches!(name.as_str(), "br" | "p" | "div" | "tr" | "li" | "h1" | "h2" | "h3" | "table") && !out.ends_with('\n') { out.push('\n'); }
            if name == "td" { out.push(' '); }
            match html[i..].find('>') { Some(e) => i += e + 1, None => break }
        } else {
            let e = html[i..].find('<').map_or(html.len(), |e| i + e);
            out.push_str(&html[i..e].replace(['\r', '\n'], " "));
            i = e;
        }
    }
    entities(&out)
}
fn entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(a) = rest.find('&') {
        out.push_str(&rest[..a]);
        rest = &rest[a..];
        let end = rest.char_indices().take(10).find(|(_, c)| *c == ';').map(|(i, _)| i);
        let c = end.and_then(|e| match &rest[1..e] {
            "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''), "nbsp" => Some(' '),
            "rsquo" | "lsquo" => Some('\''), "ldquo" | "rdquo" => Some('"'), "ndash" | "mdash" => Some('-'), "hellip" => Some('…'), "zwnj" => Some(' '),
            n => n.strip_prefix('#').and_then(|n| n.strip_prefix(['x', 'X']).map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok())).and_then(char::from_u32),
        });
        match (c, end) { (Some(c), Some(e)) => { out.push(c); rest = &rest[e + 1..]; } _ => { out.push('&'); rest = &rest[1..]; } }
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn html_and_entities_become_text() {
        let t = html_to_text("<html><head><title>x</title><style>p{}</style></head><body><p>Hello&nbsp;Zo&#235; &amp; co</p>\n<div>Line<br>two</div><blockquote>old text</blockquote>&unknown; 5 < 6</body>");
        assert!(t.contains("Hello Zoë & co") && t.contains("Line\ntwo") && !t.contains("old text") && !t.contains("p{}"), "{t}");
        html_to_text("<style>never closed");
        html_to_text("text <");
        html_to_text("&#xD800; & é&");
    }

    #[test]
    fn message_parts_are_read() {
        let b = |s: &str| URL_SAFE_NO_PAD.encode(s);
        let m = parse_message(&json!({"id":"m1","threadId":"t1","internalDate":"1700000000000","labelIds":["INBOX"],"payload":{"mimeType":"multipart/mixed",
            "headers":[{"name":"from","value":"\"Lee, Ana\" <Ana.Lee@Example.edu>"},{"name":"To","value":"me@example.com, Bo <bo@example.com>"},{"name":"Subject","value":"Hi"}],
            "parts":[{"mimeType":"multipart/alternative","parts":[{"mimeType":"text/plain","body":{"data":b("Plain")}},{"mimeType":"text/html","body":{"data":b("<p>Html</p>")}}]},
                     {"mimeType":"application/pdf","filename":"cv.pdf","body":{"attachmentId":"x"}},
                     {"mimeType":"image/png","filename":"logo.png","headers":[{"name":"Content-ID","value":"<1>"}],"body":{}}]}})).unwrap();
        assert_eq!((m.from_name.as_deref(), m.from_email.as_str(), m.text.as_str()), (Some("Lee, Ana"), "ana.lee@example.edu", "Plain"));
        assert_eq!((m.attachments, m.to.len(), m.is_bulk), (vec!["cv.pdf".to_string()], 2, false));
        assert!(parse_message(&json!({"id":"x"})).is_err());
    }

    #[test]
    fn sign_in_uses_pkce_and_rejects_strangers() {
        let c = Client { id: "test.apps.googleusercontent.com".into(), secret: "s".into() };
        assert!(SignIn::start(&Endpoints::default(), &Client { id: "me@gmail.com".into(), secret: "x".into() }).is_err());
        // The simulated token service answers only when the PKCE proof is right.
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let ep = Endpoints { token: format!("http://{}", server.local_addr().unwrap()), ..Default::default() };
        let s = SignIn::start(&ep, &c).unwrap();
        assert!(s.url.starts_with("https://accounts.google.com/") && s.url.contains("code_challenge_method=S256") && !s.url.contains(&s.verifier));
        assert!(s.url.contains("gmail.readonly") && !s.url.contains("gmail.send") && !s.url.contains("gmail.modify"));
        let (port, state, verifier) = (s.listener.local_addr().unwrap(), s.state.clone(), s.verifier.clone());
        let call = move |q: String| { let mut t = TcpStream::connect(port).unwrap(); write!(t, "GET /?{q} HTTP/1.1\r\n\r\n").unwrap(); let mut o = String::new(); t.read_to_string(&mut o).unwrap(); o };
        std::thread::spawn(move || {
            assert!(call("code=evil&state=wrong".into()).starts_with("HTTP/1.1 404"));
            assert!(call(format!("code=good%2Fcode&state={state}")).contains("Signed in"));
        });
        std::thread::spawn(move || {
            let (mut t, _) = server.accept().unwrap();
            let mut b = String::new();
            let mut buf = [0u8; 4096];
            while !b.contains("code_verifier=") || !b.contains("client_secret=") { let n = t.read(&mut buf).unwrap(); b.push_str(&String::from_utf8_lossy(&buf[..n])); }
            let ok = b.contains(&format!("code_verifier={verifier}")) && (b.contains("code=good%2Fcode"));
            let body = if ok { format!(r#"{{"access_token":"a","refresh_token":"r","expires_in":3600,"scope":"{SCOPE}"}}"#) } else { r#"{"error":"invalid_grant"}"#.into() };
            write!(t, "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", if ok { "200 OK" } else { "400 Bad" }, body.len()).unwrap();
        });
        let t = s.finish(&ep, &c, &AtomicBool::new(false), Duration::from_secs(20)).unwrap();
        assert_eq!((t.access.as_str(), t.refresh.as_str()), ("a", "r"));
        let s = SignIn::start(&ep, &c).unwrap();
        assert_eq!(s.finish(&ep, &c, &AtomicBool::new(true), Duration::from_secs(1)).err().unwrap().code, "cancelled");
    }
}
