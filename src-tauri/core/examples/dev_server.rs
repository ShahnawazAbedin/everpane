//! Test server: the real core and the real interface in an ordinary browser,
//! with a simulated mailbox. It listens on this computer only and is not part
//! of the application. Usage: dev_server <dist folder> <data folder> <port>

use everpane_core::{ai, api::{App, OpenAs}, gmail::fake::Fake};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const POLL: &str = "let n=0;setInterval(async()=>{for(const [name,v] of await (await fetch('/events?'+n)).json()){n++;dispatchEvent(new CustomEvent('dev:'+name,{detail:v}))}},300)";

/// A window station of its own has its own clipboard. Tests that copy files then
/// never replace what the user of this computer has copied.
fn own_clipboard() {
    use windows_sys::Win32::System::StationsAndDesktops::{CreateWindowStationW, SetProcessWindowStation};
    // SAFETY: called before anything else runs; the station ends with this process.
    let ok = std::env::var_os("EVERPANE_REAL_DESKTOP").is_some() || unsafe { let own = CreateWindowStationW(std::ptr::null(), 0, 0x37f, std::ptr::null()); !own.is_null() && SetProcessWindowStation(own) != 0 };
    assert!(ok, "a separate clipboard is needed for tests");
}

fn main() {
    own_clipboard();
    let a: Vec<String> = std::env::args().collect();
    let (dist, dir, port) = (PathBuf::from(&a[1]), PathBuf::from(&a[2]), a[3].clone());
    let fake = Fake::start();
    fake.sample_mailbox();
    // More invented mail for a trial: a JSON list of {from, subject, text}.
    if let Some(list) = std::env::var_os("EVERPANE_TEST_MAIL").and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice::<Vec<serde_json::Value>>(&b).ok()) {
        for m in &list { let s = |k: &str| m[k].as_str().unwrap_or_default(); fake.receive(s("from"), s("subject"), s("text"), 0, &[]); }
    }
    let events: Arc<Mutex<Vec<(String, Value)>>> = Default::default();
    let e = events.clone();
    let open = Box::new(|u: &str, how: OpenAs| { println!("open {how:?} {u}"); if u.contains("/auth?") { let u = u.to_string(); std::thread::spawn(move || { let _ = ureq::get(&u).call(); }); } Ok(()) });
    let mut app = App::open(dir, "devserver-", fake.endpoints(), Box::new(move |n, v| e.lock().unwrap().push((n.into(), v))), open).expect("the data folder opens");
    // The real Ollama of this PC is used only when a test asks for it.
    if std::env::var_os("EVERPANE_REAL_AI").is_none() { app.ai = Arc::new(ai::Engine::at(ai::fake::Fake::start().port)); }
    let app = Arc::new(app);
    let s = app.clone();
    std::thread::spawn(move || s.run_scheduler());
    let l = TcpListener::bind(format!("127.0.0.1:{port}")).expect("the port is free");
    println!("ready on http://127.0.0.1:{port}");
    for c in l.incoming().flatten() {
        let (app, events, dist) = (app.clone(), events.clone(), dist.clone());
        std::thread::spawn(move || { let _ = serve(c, &app, &events, &dist); });
    }
}

fn serve(mut c: TcpStream, app: &Arc<App>, events: &Mutex<Vec<(String, Value)>>, dist: &Path) -> std::io::Result<()> {
    let (mut raw, mut buf) = (vec![], [0u8; 65536]);
    let head_end = loop {
        let n = c.read(&mut buf)?;
        if n == 0 { return Ok(()); }
        raw.extend_from_slice(&buf[..n]);
        if let Some(i) = raw.windows(4).position(|w| w == b"\r\n\r\n") { break i + 4; }
    };
    let head = String::from_utf8_lossy(&raw[..head_end]).to_string();
    let len: usize = head.lines().find_map(|l| l.to_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok())).unwrap_or(0);
    while raw.len() < head_end + len { let n = c.read(&mut buf)?; if n == 0 { break; } raw.extend_from_slice(&buf[..n]); }
    let body: Value = serde_json::from_slice(&raw[head_end..]).unwrap_or(json!({}));
    let url = head.split_whitespace().nth(1).unwrap_or("/");
    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    let (status, kind, out) = if let Some(name) = path.strip_prefix("/api/") {
        match app.call(name, &body) { Ok(v) => (200, "application/json", v.to_string().into_bytes()), Err(e) => (400, "application/json", serde_json::to_vec(&e).unwrap()) }
    } else if path == "/picture" {
        match app.picture(body["path"].as_str().map(Path::new), body["max"].as_u64().unwrap_or(4096) as u32) { Ok(b) => (200, "application/octet-stream", b), Err(e) => (400, "application/json", serde_json::to_vec(&e).unwrap()) }
    } else if path == "/events" {
        let e = events.lock().unwrap();
        (200, "application/json", serde_json::to_vec(&e.iter().skip(query.parse().unwrap_or(e.len())).collect::<Vec<_>>()).unwrap())
    } else if path == "/dev.js" { (200, "text/javascript", POLL.into()) } else {
        let name = if path == "/" { "index.html" } else { path.trim_start_matches('/') };
        let kind = match name.rsplit('.').next() { Some("js") => "text/javascript", Some("css") => "text/css", Some("svg") => "image/svg+xml", _ => "text/html; charset=utf-8" };
        if name.contains("..") { (404, kind, vec![]) } else { match std::fs::read(dist.join(name)) {
            Ok(b) if name == "index.html" => (200, kind, [b, b"<script src=\"/dev.js\"></script>".to_vec()].concat()),
            Ok(b) => (200, kind, b),
            Err(_) => (404, kind, vec![]),
        } }
    };
    write!(c, "HTTP/1.1 {status} X\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", out.len())?;
    c.write_all(&out)
}
