//! Talks to Ollama on this computer, and starts it when it is not running. What
//! Everpane starts, it also ends: shortly after the last answer, and when it closes.
//! An Ollama that the user started is never stopped.

use crate::{email::signals::clip, perf, Error, Result};
use serde_json::{json, Value};
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::windows::{io::AsRawHandle, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PRIORITY_CLASS,
};
use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};

/// The port Ollama uses. The address is always this computer.
const PORT: u16 = 11434;
/// How long a model stays in memory after its last answer.
const REST: Duration = Duration::from_secs(120);
/// Tokens for question and answer together. More would need more memory.
const ROOM: u64 = 8192;
/// Ollama was seen to need 8 to 30 seconds, the longer the busier the PC is.
const START: Duration = Duration::from_secs(90);
/// Loading a model from a slow drive can take minutes without a sign of life.
const PATIENCE: Duration = Duration::from_secs(300);

/// Everything a started program starts as well ends together with this handle,
/// also if Everpane itself is ended the hard way.
struct Job(HANDLE);
// SAFETY: a job handle is not tied to the thread that made it.
unsafe impl Send for Job {}
impl Drop for Job { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }

struct Own { child: Child, _job: Job, until: Instant }
impl Drop for Own { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }

/// Starts a program without a window, so that the rest of the PC comes first.
fn quietly(program: &Path, args: &[&str], env: &[(&str, &str)]) -> Result<(Child, Job)> {
    let failed = || Error::new("ai_start", "Ollama could not be started.");
    let mut child = Command::new(program).args(args).envs(env.iter().copied()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS).spawn().map_err(|_| failed())?;
    // SAFETY: plain calls with a structure of the stated size and two live handles.
    let job = unsafe {
        let job = Job(CreateJobObjectW(std::ptr::null(), std::ptr::null()));
        let mut l = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        l.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_PRIORITY_CLASS;
        l.BasicLimitInformation.PriorityClass = BELOW_NORMAL_PRIORITY_CLASS;
        let ok = !job.0.is_null() && SetInformationJobObject(job.0, JobObjectExtendedLimitInformation, (&l as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(), std::mem::size_of_val(&l) as u32) != 0
            && AssignProcessToJobObject(job.0, child.as_raw_handle() as HANDLE) != 0;
        ok.then_some(job)
    };
    // Without the job nothing would guarantee that the program ends with Everpane.
    match job { Some(j) => Ok((child, j)), None => { let _ = child.kill(); let _ = child.wait(); Err(failed()) } }
}

/// An estimate: the file itself, and room for what the model works with.
fn need(size: u64) -> u64 { size + size / 10 + (600 << 20) }

fn installed() -> Option<PathBuf> {
    let at = |var: &str, rest: &str| std::env::var_os(var).map(|d| PathBuf::from(d).join(rest));
    [at("LOCALAPPDATA", r"Programs\Ollama\ollama.exe"), at("ProgramFiles", r"Ollama\ollama.exe")].into_iter().flatten()
        .chain(std::env::var_os("PATH").iter().flat_map(std::env::split_paths).filter(|d| d.is_absolute()).map(|d| d.join("ollama.exe")))
        .find(|p| p.is_file())
}

/// "qwen3.5:4b" is shown as "Qwen 3.5 4B".
fn nice(id: &str) -> String {
    let (base, tag) = id.rsplit('/').next().unwrap_or(id).split_once(':').unwrap_or((id, "latest"));
    let mut out: Vec<String> = vec![];
    for w in base.split(['-', '_']).filter(|w| !w.is_empty()) {
        let at = w.find(|c: char| c.is_ascii_digit()).filter(|i| *i >= 3).unwrap_or(w.len());
        let mut c = w[..at].chars();
        out.push(c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()));
        if at < w.len() { out.push(w[at..].into()); }
    }
    if tag != "latest" { out.push(tag.to_uppercase()); }
    out.join(" ")
}

pub struct Answer { pub text: String, pub cut: bool, pub overfull: bool, pub speed: f64, pub load: f64 }

pub struct Engine { port: u16, own: Mutex<Option<Own>> }

/// While this lives, the model is in use. Afterwards it rests, then it goes.
pub struct InUse(Arc<Engine>);
impl Drop for InUse { fn drop(&mut self) { if let Some(o) = self.0.own().as_mut() { o.until = Instant::now() + REST; } } }

impl Default for Engine { fn default() -> Self { Self::at(PORT) } }
impl Engine {
    pub fn at(port: u16) -> Engine { Engine { port, own: Mutex::new(None) } }
    fn own(&self) -> MutexGuard<'_, Option<Own>> { self.own.lock().unwrap_or_else(|p| p.into_inner()) }
    /// Ends what Everpane started. Does nothing to an Ollama of the user.
    pub fn stop(&self) { *self.own() = None; }

    /// One request. Each line of the answer is one JSON value.
    fn request(&self, path: &str, body: Option<&Value>, stop: &AtomicBool, patience: Duration, mut each: impl FnMut(Value) -> Result<()>) -> Result<()> {
        let quiet = |_| Error::new("ai_away", "Ollama does not answer.");
        let mut s = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], self.port)), Duration::from_millis(400)).map_err(quiet)?;
        s.set_read_timeout(Some(Duration::from_millis(150)))?;
        s.set_write_timeout(Some(Duration::from_secs(20)))?;
        let (method, body) = body.map_or(("GET", String::new()), |b| ("POST", b.to_string()));
        // Version 1.0 asks for an answer in one stream that ends when the connection does.
        s.write_all(format!("{method} {path} HTTP/1.0\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", self.port, body.len()).as_bytes()).map_err(quiet)?;
        let (mut got, mut status, mut part, mut last) = (Vec::<u8>::new(), None::<u16>, [0u8; 16384], Instant::now());
        let mut line = |l: &[u8], status: u16| -> Result<()> {
            if l.iter().all(u8::is_ascii_whitespace) { return Ok(()); }
            let v: Value = serde_json::from_slice(l).map_err(|_| Error::new("ai_away", "Something else than Ollama answered."))?;
            match v["error"].as_str() { Some(e) => Err(explain(e)), None if status >= 400 => Err(explain(&format!("status {status}"))), None => each(v) }
        };
        loop {
            if stop.load(Ordering::Relaxed) { return Err(Error::new("cancelled", "Stopped.")); }
            let n = match s.read(&mut part) {
                Ok(n) => n,
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => { if last.elapsed() > patience { return Err(Error::new("ai_slow", "The model gave no answer for too long.")); } continue; }
                Err(_) if status.is_some() => return Err(ended()),
                Err(e) => return Err(quiet(e)),
            };
            last = Instant::now();
            got.extend_from_slice(&part[..n]);
            if status.is_none() {
                if let Some(i) = got.windows(4).position(|w| w == b"\r\n\r\n") {
                    status = String::from_utf8_lossy(&got[..i]).split_whitespace().nth(1).and_then(|s| s.parse().ok());
                    if status.is_none() { return Err(Error::new("ai_away", "Something else than Ollama answered.")); }
                    got.drain(..i + 4);
                }
            }
            if let Some(st) = status { while let Some(i) = got.iter().position(|b| *b == b'\n') { let l: Vec<u8> = got.drain(..=i).collect(); line(&l, st)?; } }
            if got.len() > 32 << 20 { return Err(Error::new("ai_away", "The answer was too long.")); }
            if n == 0 { return match status { Some(st) => line(&got, st), None => Err(Error::new("ai_away", "Ollama does not answer.")) }; }
        }
    }
    fn one(&self, path: &str, body: Option<&Value>, stop: &AtomicBool) -> Result<Value> {
        let mut out = Value::Null;
        self.request(path, body, stop, Duration::from_secs(20), |v| { out = v; Ok(()) })?;
        Ok(out)
    }
    fn answers(&self) -> bool { self.one("/api/version", None, &AtomicBool::new(false)).is_ok_and(|v| v["version"].is_string()) }

    /// Makes sure that Ollama runs. `starting` is told if that takes a moment.
    pub fn ready(self: &Arc<Self>, stop: &AtomicBool, starting: &dyn Fn()) -> Result<InUse> {
        let hold = |e: &Arc<Engine>| { if let Some(o) = e.own().as_mut() { o.until = Instant::now() + Duration::from_secs(86_400); } InUse(e.clone()) };
        if self.answers() { return Ok(hold(self)); }
        let program = installed().ok_or_else(|| Error::new("no_ollama", "Ollama is not installed on this PC."))?;
        starting();
        self.stop();
        let host = format!("127.0.0.1:{}", self.port);
        // Reachable from this PC only, no models on foreign servers, one model at a
        // time, and no tidying of the user's models.
        let (child, job) = quietly(&program, &["serve"], &[("OLLAMA_HOST", &host), ("OLLAMA_MAX_LOADED_MODELS", "1"), ("OLLAMA_NUM_PARALLEL", "1"), ("OLLAMA_NOPRUNE", "1"), ("OLLAMA_NO_CLOUD", "1")])?;
        *self.own() = Some(Own { child, _job: job, until: Instant::now() + Duration::from_secs(86_400) });
        let using = InUse(self.clone());
        let e = self.clone();
        std::thread::spawn(move || loop {
            {
                let mut o = e.own();
                match o.as_ref() { None => return, Some(x) if Instant::now() >= x.until => { *o = None; return; } _ => {} }
            }
            std::thread::sleep(Duration::from_secs(5));
        });
        let began = Instant::now();
        while !self.answers() {
            let over = self.own().as_mut().is_none_or(|o| !matches!(o.child.try_wait(), Ok(None)));
            if stop.load(Ordering::Relaxed) { self.stop(); return Err(Error::new("cancelled", "Stopped.")); }
            if over || began.elapsed() > START { self.stop(); return Err(Error::new("ai_start", "Ollama could not be started. Open Ollama once from the Start menu and try again.")); }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(using)
    }

    /// Models that work on this PC. Those that run on the servers of a company are left out.
    pub fn models(&self, stop: &AtomicBool) -> Result<Vec<Value>> {
        let all = self.one("/api/tags", None, stop)?;
        let away = |v: &Value| ["remote_host", "remote_model"].iter().any(|k| v[*k].as_str().is_some_and(|s| !s.is_empty()));
        let mut out = vec![];
        for m in all["models"].as_array().into_iter().flatten() {
            let Some(id) = m["model"].as_str().or(m["name"].as_str()) else { continue };
            if away(m) || id.ends_with("cloud") { continue; }
            let info = self.one("/api/show", Some(&json!({"model": id})), stop)?;
            let can = |what: &str| info["capabilities"].as_array().is_some_and(|c| c.iter().any(|x| x == what));
            if away(&info) || !can("completion") { continue; }
            out.push(json!({"id": id, "name": nice(id), "size": m["size"].as_i64().unwrap_or(0), "need": need(m["size"].as_u64().unwrap_or(0)), "see": can("vision"), "think": can("thinking")}));
        }
        out.sort_by_key(|m| m["size"].as_i64());
        Ok(out)
    }

    /// Checks memory and the model, and starts Ollama if needed.
    pub fn prepare(self: &Arc<Self>, model: &Value, force: bool, stop: &AtomicBool, starting: &dyn Fn()) -> Result<InUse> {
        let id = model["id"].as_str().unwrap_or_default();
        let runs = self.answers();
        let loaded = runs && self.one("/api/ps", None, stop)?["models"].as_array().is_some_and(|l| l.iter().any(|m| m["model"] == id || m["name"] == id));
        if !loaded && !force {
            let (need, free) = (need(model["size"].as_u64().unwrap_or(0)), perf::free_memory());
            if free.is_some_and(|f| f < need) {
                let gb = |b: u64| format!("{:.1} GB", b as f64 / (1u64 << 30) as f64);
                return Err(Error::new("memory", format!("{} needs about {} of free memory, and {} is free now. Windows would have to move other programs aside, and the PC could become slow for a while.", model["name"].as_str().unwrap_or("The model"), gb(need), gb(free.unwrap_or(0)))));
            }
        }
        let using = self.ready(stop, starting)?;
        // Asked every time, so that a model which moved to a server is never used.
        if !self.models(stop)?.iter().any(|m| m["id"] == id) { return Err(Error::new("no_model", "The chosen model is no longer in Ollama on this PC. Choose another one under Integrations.")); }
        Ok(using)
    }

    /// Lets the model write. `tell` gets the phase and the text so far.
    #[allow(clippy::too_many_arguments)]
    pub fn chat(&self, model: &Value, messages: Value, form: Option<Value>, length: u32, warmth: f64, stop: &AtomicBool, tell: &dyn Fn(&str, &str)) -> Result<Answer> {
        let rest = format!("{}s", REST.as_secs());
        tell("loading", "");
        // An empty question only loads the model. That tells loading and reading apart.
        self.request("/api/chat", Some(&json!({"model": model["id"], "messages": [], "keep_alive": rest, "options": {"num_ctx": ROOM}})), stop, PATIENCE, |_| Ok(()))?;
        tell("reading", "");
        let mut body = json!({"model": model["id"], "messages": messages, "stream": true, "keep_alive": rest, "options": {"num_ctx": ROOM, "num_predict": length, "temperature": warmth}});
        // Thinking aloud first would take minutes on a laptop.
        if model["think"] == true { body["think"] = json!(false); }
        if let Some(f) = form { body["format"] = f; }
        let (mut text, mut end, mut told) = (String::new(), None::<Value>, None::<Instant>);
        self.request("/api/chat", Some(&body), stop, PATIENCE, |v| {
            text += v["message"]["content"].as_str().unwrap_or_default();
            if v["done"] == true { end = Some(v); } else if told.is_none_or(|t| t.elapsed() > Duration::from_millis(120)) && !text.is_empty() { told = Some(Instant::now()); tell("writing", &text); }
            Ok(())
        })?;
        let end = end.ok_or_else(ended)?;
        let n = |k: &str| end[k].as_f64().unwrap_or(0.0);
        Ok(Answer { text, cut: end["done_reason"] == "length", overfull: n("prompt_eval_count") + f64::from(length) > ROOM as f64, speed: if n("eval_duration") > 0.0 { n("eval_count") * 1e9 / n("eval_duration") } else { 0.0 }, load: n("load_duration") / 1e9 })
    }
}

fn ended() -> Error { Error::new("ai_ended", "The model stopped before it had finished. Often this means too little free memory.") }
fn explain(e: &str) -> Error {
    let l = e.to_lowercase();
    if l.contains("system memory") || l.contains("out of memory") { Error::new("memory_short", "The model did not fit into the free memory. Close other programs and try again, or choose a smaller model.") }
    else if l.contains("not found") { Error::new("no_model", "The chosen model is no longer in Ollama on this PC. Choose another one under Integrations.") }
    else { Error::new("ai_error", format!("Ollama reports: {}", clip(e, 200))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_readable() {
        for (id, name) in [("qwen3.5:4b", "Qwen 3.5 4B"), ("gemma3:4b", "Gemma 3 4B"), ("deepseek-r1:7b", "Deepseek R1 7B"), ("hf.co/some/Phi-4:latest", "Phi 4"), ("llama3.2", "Llama 3.2")] { assert_eq!(nice(id), name); }
    }

    #[test]
    fn a_started_program_ends_with_its_handle_and_gives_way() {
        use windows_sys::Win32::System::Threading::GetPriorityClass;
        let cmd = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join(r"System32\cmd.exe");
        let (mut child, job) = quietly(&cmd, &["/c", "ping -n 60 127.0.0.1"], &[]).unwrap();
        assert!(matches!(child.try_wait(), Ok(None)));
        // SAFETY: the handle belongs to the living child.
        assert_eq!(unsafe { GetPriorityClass(child.as_raw_handle() as HANDLE) }, BELOW_NORMAL_PRIORITY_CLASS);
        drop(job);
        let t = Instant::now();
        while matches!(child.try_wait(), Ok(None)) { assert!(t.elapsed() < Duration::from_secs(5), "it must end"); std::thread::sleep(Duration::from_millis(20)); }
        assert_eq!(quietly(Path::new(r"C:\nowhere\ollama.exe"), &[], &[]).err().unwrap().code, "ai_start");
    }

    #[test]
    fn nobody_there_is_noticed_fast() {
        let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let t = Instant::now();
        assert!(!Engine::at(free).answers() && t.elapsed() < Duration::from_secs(2));
    }
}
