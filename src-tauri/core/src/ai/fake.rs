//! A stand-in for Ollama, for tests and the test server. It answers with fixed
//! sentences and is never part of the normal application.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Asked = Arc<Mutex<Vec<Value>>>;
pub struct Fake { pub port: u16, asked: Asked }

impl Fake {
    pub fn start() -> Fake {
        let l = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let (port, asked) = (l.local_addr().expect("an address").port(), Asked::default());
        let a = asked.clone();
        std::thread::spawn(move || for c in l.incoming().flatten() { let a = a.clone(); std::thread::spawn(move || { let _ = serve(c, &a); }); });
        Fake { port, asked }
    }
    /// Every question a model was asked so far.
    pub fn asked(&self) -> Vec<Value> { self.asked.lock().unwrap().clone() }
}

const GB: i64 = 1 << 30;
fn models() -> Value {
    json!({"models": [
        {"name": "huge:70b", "model": "huge:70b", "size": 400 * GB}, {"name": "gemma3:4b", "model": "gemma3:4b", "size": 3_000}, {"name": "qwen3.5:4b", "model": "qwen3.5:4b", "size": 2_000},
        {"name": "nomic-embed-text:latest", "model": "nomic-embed-text:latest", "size": 100}, {"name": "glm-5:cloud", "model": "glm-5:cloud", "size": 300}, {"name": "far:1b", "model": "far:1b", "size": 300, "remote_host": "https://ollama.com:443"},
    ]})
}

fn answer(ask: &str) -> String {
    if ask.contains("Which tasks does this email") {
        // The first request in the conversation, and one that nobody wrote.
        let sentence = ask.split("<material>").nth(1).unwrap_or_default().split(['.', '\n', '?']).map(str::trim).find(|s| { let s = s.to_lowercase(); s.starts_with("could you") || s.starts_with("please") || s.contains("i will send") });
        return match sentence { Some(q) => json!({"tasks": [{"title": "Answer what was asked", "quote": q, "task_of": "me"}, {"title": "Buy a boat", "quote": "please buy a boat for all of us", "task_of": "me"}, {"title": "Wait for the others", "quote": q, "task_of": "someone else"}]}), None => json!({"tasks": []}) }.to_string();
    }
    if ask.contains("Split this task") { return json!({"steps": ["Collect the documents", "Book an appointment", "Pay the fee."]}).to_string(); }
    if ask.contains("Answer this question") {
        return if ask.contains("make something up") { json!({"answer": "The moon is made of cheese.", "quote": "cheese from the moon"}) }
            else if ask.contains("Who is silent") { json!({"answer": "", "quote": ""}) }
            else if ask.contains("Result: Distinction") { json!({"answer": "It is a distinction.", "quote": "Result: Distinction"}) }
            else { json!({"answer": "The document does not say that.", "quote": ""}) }.to_string();
    }
    if ask.contains("Write my reply") { return format!("Dear Prof. Kim,\n\nthank you for your message. {}I will send my CV by [date].\n\nKind regards,\n[your name]", if ask.contains("Thursday") { "Thursday suits me well. " } else { "" }); }
    "- It is about the main point of this text.\n- **Nothing** else is expected.".into()
}

fn serve(mut c: TcpStream, asked: &Mutex<Vec<Value>>) -> std::io::Result<()> {
    let (mut raw, mut buf) = (vec![], [0u8; 65536]);
    let start = loop {
        let n = c.read(&mut buf)?;
        if n == 0 { return Ok(()); }
        raw.extend_from_slice(&buf[..n]);
        if let Some(i) = raw.windows(4).position(|w| w == b"\r\n\r\n") { break i + 4; }
    };
    let head = String::from_utf8_lossy(&raw[..start]).to_string();
    let len: usize = head.lines().find_map(|l| l.strip_prefix("Content-Length: ").and_then(|v| v.trim().parse().ok())).unwrap_or(0);
    while raw.len() < start + len { let n = c.read(&mut buf)?; if n == 0 { break; } raw.extend_from_slice(&buf[..n]); }
    let body: Value = serde_json::from_slice(&raw[start..]).unwrap_or(Value::Null);
    let ok = "HTTP/1.0 200 OK\r\nContent-Type: application/json\r\n\r\n";
    match head.split_whitespace().nth(1).unwrap_or_default() {
        "/api/version" => write!(c, "{ok}{}", json!({"version": "0.0.0-test"})),
        "/api/tags" => write!(c, "{ok}{}", models()),
        "/api/ps" => write!(c, "{ok}{}", json!({"models": []})),
        "/api/show" => { let m = body["model"].as_str().unwrap_or_default(); write!(c, "{ok}{}", json!({"capabilities": if m.contains("embed") { json!(["embedding"]) } else if m.contains("qwen") { json!(["completion", "vision", "thinking"]) } else { json!(["completion", "vision"]) }})) }
        "/api/chat" if body["messages"].as_array().is_some_and(Vec::is_empty) => write!(c, "{ok}{}", json!({"done": true, "done_reason": "load"})),
        "/api/chat" => {
            let ask = body["messages"][1]["content"].as_str().unwrap_or_default().to_string();
            asked.lock().unwrap().push(body);
            if ask.contains("cause no memory") { return write!(c, "HTTP/1.0 500 Internal Server Error\r\n\r\n{}", json!({"error": "model requires more system memory (4.1 GiB) than is available (2.0 GiB)"})); }
            write!(c, "{ok}")?;
            let text: Vec<char> = answer(&ask).chars().collect();
            for (i, part) in text.chunks(text.len().div_ceil(6)).enumerate() {
                if i == 2 && ask.contains("cause a crash") { return Ok(()); }
                // Long enough to press Stop, and to see the text grow.
                std::thread::sleep(Duration::from_millis(if ask.contains("be slow") { 1_500 } else { 60 }));
                writeln!(c, "{}", json!({"message": {"role": "assistant", "content": part.iter().collect::<String>()}, "done": false}))?;
                c.flush()?;
            }
            writeln!(c, "{}", json!({"message": {"content": ""}, "done": true, "done_reason": "stop", "prompt_eval_count": 200, "eval_count": 60, "eval_duration": 6_000_000_000u64, "load_duration": 1_000_000}))
        }
        _ => write!(c, "HTTP/1.0 404 Not Found\r\n\r\n{}", json!({"error": "not found"})),
    }
}
