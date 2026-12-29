//! Small questions to Windows: how long and how much this program is using.

use serde::Serialize;
use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows_sys::Win32::System::SystemInformation::{GetSystemTimeAsFileTime, GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentThread, GetProcessTimes, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN};
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

fn ticks(f: FILETIME) -> u64 { (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64 }

fn times() -> [u64; 4] {
    let mut t = [FILETIME::default(); 4];
    let [a, b, c, d] = &mut t;
    // SAFETY: four valid, writable structures for the current process.
    unsafe { GetProcessTimes(GetCurrentProcess(), a, b, c, d); }
    t.map(ticks)
}

/// Milliseconds since Windows created this process.
pub fn process_age_ms() -> u64 {
    let mut now = FILETIME::default();
    // SAFETY: writes to one valid structure.
    unsafe { GetSystemTimeAsFileTime(&mut now) };
    ticks(now).saturating_sub(times()[0]) / 10_000
}

#[derive(Serialize)]
pub struct Usage { pub private_mb: f64, pub cpu_seconds: f64, pub running_seconds: u64 }

/// The Everpane process itself, without the separate WebView2 processes.
pub fn usage() -> Usage {
    let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    // SAFETY: the EX form begins with the plain one, and `cb` states its size.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), (&mut m as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(), m.cb) };
    let t = times();
    Usage { private_mb: m.PrivateUsage as f64 / 1_048_576.0, cpu_seconds: (t[2] + t[3]) as f64 / 1e7, running_seconds: process_age_ms() / 1000 }
}

/// Free bytes on the drive of this folder, if Windows can tell.
pub fn free_space(dir: &std::path::Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    let (w, mut free) = (dir.as_os_str().encode_wide().chain([0]).collect::<Vec<u16>>(), 0u64);
    // SAFETY: a NUL-terminated path and one valid number to write to.
    (unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) } != 0).then_some(free)
}

/// Memory that programs can still get without pushing others aside.
pub fn free_memory() -> Option<u64> {
    let mut m = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: one writable structure that states its size.
    (unsafe { GlobalMemoryStatusEx(&mut m) } != 0).then_some(m.ullAvailPhys)
}

/// The calling thread gives way to everything else, also when it uses the disk.
pub fn background_thread() {
    // SAFETY: changes the calling thread only.
    unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
}

pub fn windows_build() -> u32 {
    #[repr(C)]
    struct Info { size: u32, major: u32, minor: u32, build: u32, platform: u32, text: [u16; 128] }
    windows_link::link!("ntdll.dll" "system" fn RtlGetVersion(info: *mut Info) -> i32);
    let mut i = Info { size: std::mem::size_of::<Info>() as u32, major: 0, minor: 0, build: 0, platform: 0, text: [0; 128] };
    // SAFETY: the structure matches OSVERSIONINFOW and states its size.
    unsafe { RtlGetVersion(&mut i) };
    i.build
}

pub fn message(title: &str, text: &str) {
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    // SAFETY: both strings are live and NUL-terminated.
    unsafe { MessageBoxW(std::ptr::null_mut(), w(text).as_ptr(), w(title).as_ptr(), MB_OK | MB_ICONERROR) };
}

#[cfg(test)]
mod tests {
    #[test]
    fn numbers_are_plausible() {
        let u = super::usage();
        assert!(u.private_mb > 0.5 && u.private_mb < 20_000.0, "{}", u.private_mb);
        assert!(super::process_age_ms() < 3_600_000 && super::windows_build() > 10_000);
        assert!(super::free_memory().is_some_and(|b| b > 10 << 20));
        assert!(super::free_space(&std::env::temp_dir()).unwrap() > 0 && super::free_space(std::path::Path::new("Q:\\nowhere")).is_none());
    }
}
