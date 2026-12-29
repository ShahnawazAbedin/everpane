//! Lets the user's own Microsoft Word turn one kind of document into another. A
//! separate, hidden Word does the work on temporary copies, so the original and any
//! Word window of the user are never touched. Macros stay off.

use crate::{Error, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use windows::core::{w, BSTR, GUID, HSTRING, PCWSTR};
use windows::Win32::System::Com::{CLSIDFromProgID, CoCreateInstance, CoInitializeEx, CoUninitialize, IDispatch, CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED, DISPATCH_FLAGS, DISPATCH_METHOD, DISPATCH_PROPERTYGET, DISPATCH_PROPERTYPUT, DISPPARAMS, EXCEPINFO};
use windows::Win32::System::Variant::VARIANT;
use windows_sys::Win32::Foundation::{CloseHandle, HWND, INVALID_HANDLE_VALUE, LPARAM};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, FindWindowExW, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_KEYDOWN, WM_KEYUP};

/// One document may take this long. Long scans need minutes.
const LIMIT: Duration = Duration::from_secs(300);
const PDF_HELPER: &str = "PDFREFLOW.EXE";
/// A window of Word that stays this long is a question.
const QUESTION: Duration = Duration::from_secs(20);

pub fn installed() -> bool { unsafe { CLSIDFromProgID(w!("Word.Application")) }.is_ok() }

#[derive(Clone, Copy, PartialEq)]
pub enum Make { Pdf, Docx }

/// Word's objects are reached by name, like from a script.
struct Obj(IDispatch);
impl Obj {
    fn run(&self, name: &str, kind: DISPATCH_FLAGS, args: Vec<VARIANT>) -> Result<VARIANT> {
        let wide = HSTRING::from(name);
        let (mut id, mut out, mut why) = (0i32, VARIANT::default(), EXCEPINFO::default());
        let mut args = args;
        args.reverse();
        let mut put = -3i32; // DISPID_PROPERTYPUT
        let setting = kind == DISPATCH_PROPERTYPUT;
        let p = DISPPARAMS { rgvarg: args.as_mut_ptr(), cArgs: args.len() as u32, rgdispidNamedArgs: if setting { &mut put } else { std::ptr::null_mut() }, cNamedArgs: setting as u32 };
        // SAFETY: all pointers belong to values that live until the call returns.
        unsafe {
            self.0.GetIDsOfNames(&GUID::zeroed(), &PCWSTR(wide.as_ptr()), 1, 0, &mut id).map_err(|_| Error::new("word", "This version of Word cannot do this."))?;
            self.0.Invoke(id, &GUID::zeroed(), 0, kind, &p, Some(&mut out), Some(&mut why), None).map_err(|_| {
                let said = std::mem::ManuallyDrop::take(&mut why.bstrDescription).to_string();
                // The first sentence says it. The rest is advice for someone sitting in Word.
                let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
                let first = said.split_once(". ").map_or(said.as_str(), |s| s.0).trim_end_matches('.');
                Error::new("word", if first.is_empty() { "Word could not convert this document. It may be damaged or protected.".to_string() } else { format!("Word could not convert this document. It may be damaged or protected. Word says: {first}.") })
            })?;
        }
        Ok(out)
    }
    fn get(&self, name: &str) -> Result<Obj> { IDispatch::try_from(&self.run(name, DISPATCH_PROPERTYGET, vec![])?).map(Obj).map_err(|_| Error::new("word", "Word did not answer as expected.")) }
    fn call(&self, name: &str, args: Vec<VARIANT>) -> Result<VARIANT> { self.run(name, DISPATCH_METHOD, args) }
    fn set(&self, name: &str, v: impl Into<VARIANT>) -> Result<()> { self.run(name, DISPATCH_PROPERTYPUT, vec![v.into()]).map(|_| ()) }
}
fn text(p: &Path) -> VARIANT { VARIANT::from(BSTR::from(p.to_string_lossy().as_ref())) }

fn work(jobs: &mpsc::Receiver<(PathBuf, PathBuf, Make)>, done: &mpsc::Sender<Result<()>>, caption: &str) -> Result<()> {
    // SAFETY: COM is started and ended on this thread, and every object is dropped before.
    unsafe {
        let class = CLSIDFromProgID(w!("Word.Application")).map_err(|_| Error::new("no_word", "Microsoft Word was not found on this PC."))?;
        let word = Obj(CoCreateInstance(&class, None, CLSCTX_LOCAL_SERVER).map_err(|e| Error::new("word", format!("Microsoft Word did not start (Windows code {:08X}). Open Word once yourself, then try again.", e.code().0)))?);
        let run = || -> Result<()> {
            word.set("Caption", caption)?;
            word.set("DisplayAlerts", 0)?;
            word.set("AutomationSecurity", 3)?;
            let _ = done.send(Ok(()));
            let docs = word.get("Documents")?;
            for (from, to, make) in jobs {
                let one = || -> Result<()> {
                    // name, no questions, read only, not in the recent list, and a wrong password instead of a question for one
                    let v = docs.call("Open", vec![text(&from), false.into(), true.into(), false.into(), "\u{1}".into()])?;
                    let doc = Obj(IDispatch::try_from(&v).map_err(|_| Error::new("word", "Word could not open this document."))?);
                    let r = match make {
                        Make::Pdf => doc.call("ExportAsFixedFormat", vec![text(&to), 17.into(), false.into(), 0.into(), 0.into(), 1.into(), 1.into(), 0.into(), true.into(), true.into(), 1.into()]),
                        Make::Docx => doc.call("SaveAs2", vec![text(&to), 16.into(), false.into(), "".into(), false.into()]),
                    };
                    let _ = doc.call("Close", vec![0.into()]);
                    r.map(|_| ())
                };
                if done.send(one()).is_err() { break; }
            }
            Ok(())
        };
        let r = run();
        let _ = word.call("Quit", vec![0.into()]);
        r
    }
}

pub struct Word { jobs: Option<mpsc::Sender<(PathBuf, PathBuf, Make)>>, done: mpsc::Receiver<Result<()>>, caption: String, pid: AtomicU32, helpers: Vec<u32>, ended: mpsc::Receiver<()> }

impl Word {
    pub fn start(cancel: &AtomicBool) -> Result<Word> {
        if !installed() { return Err(Error::new("no_word", "Microsoft Word was not found on this PC. Word files are converted by Word itself.")); }
        let caption = format!("Everpane {}", uuid::Uuid::new_v4());
        let (jobs, work_jobs) = mpsc::channel();
        let (said, done) = mpsc::channel();
        let (over, ended) = mpsc::channel();
        let (helpers, name) = (running(PDF_HELPER), caption.clone());
        std::thread::spawn(move || {
            // SAFETY: paired with CoUninitialize on the same thread.
            unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
            if let Err(e) = work(&work_jobs, &said, &name) { let _ = said.send(Err(e)); }
            unsafe { CoUninitialize(); }
            let _ = over.send(());
        });
        let w = Word { jobs: Some(jobs), done, caption, pid: AtomicU32::new(0), helpers, ended };
        w.wait(cancel, Duration::from_secs(60), "Microsoft Word did not start in time.")?;
        Ok(w)
    }

    /// `from` and `to` must be temporary files.
    pub fn convert(&self, from: &Path, to: &Path, make: Make, cancel: &AtomicBool) -> Result<()> {
        let gone = || Error::new("word", "Microsoft Word stopped working.");
        self.jobs.as_ref().ok_or_else(gone)?.send((from.into(), to.into(), make)).map_err(|_| gone())?;
        self.wait(cancel, LIMIT, "Word needed more than five minutes and was stopped.")?;
        if !to.exists() { return Err(Error::new("word", "Word did not create a file.")); }
        Ok(())
    }

    fn wait(&self, cancel: &AtomicBool, limit: Duration, late: &str) -> Result<()> {
        let (start, mut asked) = (Instant::now(), None::<Instant>);
        loop {
            match self.done.recv_timeout(Duration::from_millis(200)) {
                Ok(r) => return r,
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err(Error::new("word", "Microsoft Word stopped working.")),
                Err(_) => {}
            }
            if self.pid.load(Ordering::Relaxed) == 0 { if let Some(p) = owner_of(&self.caption) { self.pid.store(p, Ordering::Relaxed); } }
            // Before it opens a PDF, Word says in a window that the result may look different.
            // Everpane has said the same already, so only this notice of the helper that this
            // Word has started is confirmed.
            for p in running(PDF_HELPER).into_iter().filter(|p| !self.helpers.contains(p)) { confirm(p); }
            // A hidden Word that shows a window wants an answer that nobody can give. While it
            // reads a PDF it may show how far it is, so that takes longer to count as a question.
            let pid = self.pid.load(Ordering::Relaxed);
            if pid != 0 && asks(pid) { asked.get_or_insert_with(Instant::now); } else { asked = None; }
            let question = asked.is_some_and(|t| t.elapsed() > QUESTION);
            let stop = cancel.load(Ordering::Relaxed);
            if stop || question || start.elapsed() > limit {
                self.end();
                return Err(if stop { Error::new("cancelled", "Cancelled.") } else if question { Error::new("word", "Word asked something about this document that Everpane cannot answer. Open it in Word and save it there, then try again.") } else { Error::new("word", late) });
            }
        }
    }

    /// Ends only the Word that was started here, and its helper.
    fn end(&self) {
        for p in running(PDF_HELPER).into_iter().filter(|p| !self.helpers.contains(p)).chain(Some(self.pid.load(Ordering::Relaxed)).filter(|p| *p != 0)) {
            // SAFETY: a plain handle that is closed again.
            unsafe { let h = OpenProcess(PROCESS_TERMINATE, 0, p); if !h.is_null() { TerminateProcess(h, 1); CloseHandle(h); } }
        }
    }
}
impl Drop for Word {
    fn drop(&mut self) {
        self.jobs = None;
        // Word saves nothing on its way out, so a few seconds are enough.
        if self.ended.recv_timeout(Duration::from_secs(8)).is_err() { self.end(); }
    }
}

fn running(name: &str) -> Vec<u32> {
    let mut out = vec![];
    // SAFETY: the structure is prepared as Windows asks, and the handle is closed.
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if s == INVALID_HANDLE_VALUE { return out; }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(s, &mut e);
        while more != 0 {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            if String::from_utf16_lossy(&e.szExeFile[..n]).eq_ignore_ascii_case(name) { out.push(e.th32ProcessID); }
            more = Process32NextW(s, &mut e);
        }
        CloseHandle(s);
    }
    out
}

struct Look { pid: u32, class: &'static str, title: Option<String>, found: Option<(HWND, u32)> }
unsafe extern "system" fn look(h: HWND, l: LPARAM) -> i32 {
    // SAFETY: `l` points to the Look of the caller, who waits for EnumWindows.
    let (q, mut pid) = (unsafe { &mut *(l as *mut Look) }, 0u32);
    unsafe { GetWindowThreadProcessId(h, &mut pid) };
    if q.pid != 0 && pid != q.pid { return 1; }
    let mut b = [0u16; 200];
    let n = unsafe { GetClassNameW(h, b.as_mut_ptr(), 200) } as usize;
    if String::from_utf16_lossy(&b[..n]) != q.class { return 1; }
    if let Some(t) = &q.title {
        let n = unsafe { GetWindowTextW(h, b.as_mut_ptr(), 200) } as usize;
        if !String::from_utf16_lossy(&b[..n]).contains(t.as_str()) { return 1; }
    } else if unsafe { IsWindowVisible(h) } == 0 { return 1; }
    q.found = Some((h, pid));
    0
}
fn find(mut q: Look) -> Option<(HWND, u32)> { unsafe { EnumWindows(Some(look), &mut q as *mut Look as LPARAM); } q.found }
fn asks(pid: u32) -> bool { ["#32770", "NUIDialog", "bosa_sdm_msword"].into_iter().any(|class| find(Look { pid, class, title: None, found: None }).is_some()) }
fn owner_of(caption: &str) -> Option<u32> { find(Look { pid: 0, class: "OpusApp", title: Some(caption.into()), found: None }).map(|f| f.1) }
fn confirm(helper: u32) {
    let Some((h, _)) = find(Look { pid: helper, class: "NUIDialog", title: None, found: None }) else { return };
    let class: Vec<u16> = "NetUIHWND\0".encode_utf16().collect();
    // SAFETY: messages to a window handle; a window that is gone is no problem.
    unsafe {
        let inner = FindWindowExW(h, std::ptr::null_mut(), class.as_ptr(), std::ptr::null());
        if inner.is_null() { return; }
        PostMessageW(inner, WM_KEYDOWN, 13, 0x1C_0001);
        PostMessageW(inner, WM_KEYUP, 13, 0xC01C_0001u32 as i32 as isize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP, WS_VISIBLE};

    #[test]
    fn a_question_window_is_noticed() {
        let class: Vec<u16> = "#32770\0".encode_utf16().collect();
        let me = std::process::id();
        assert!(!asks(me));
        // Far outside every screen.
        let h = unsafe { CreateWindowExW(0, class.as_ptr(), std::ptr::null(), WS_POPUP | WS_VISIBLE, -9000, -9000, 40, 40, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null()) };
        assert!(!h.is_null() && asks(me) && !asks(4));
        unsafe { DestroyWindow(h) };
        assert!(!asks(me));
    }
}
