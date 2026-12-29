//! Puts files on the Windows clipboard, as Explorer does with Ctrl+C. They can
//! then be pasted into a mail, a chat or a folder.

use crate::{Error, Result};
use std::path::PathBuf;
use std::time::Duration;
use windows_sys::Win32::Foundation::{GlobalFree, HANDLE};
use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

const CF_HDROP: u32 = 15;

struct Opened;
impl Drop for Opened {
    // SAFETY: only made after OpenClipboard succeeded on this thread.
    fn drop(&mut self) { unsafe { CloseClipboard(); } }
}

/// Hands one block of memory to the clipboard, which owns it afterwards.
fn give(format: u32, bytes: &[u8]) -> bool {
    // SAFETY: the block has exactly the size that is written, and it is released
    // here if the clipboard did not take it.
    unsafe {
        let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
        if h.is_null() { return false; }
        let p = GlobalLock(h);
        if p.is_null() { GlobalFree(h); return false; }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p.cast::<u8>(), bytes.len());
        GlobalUnlock(h);
        if SetClipboardData(format, h as HANDLE).is_null() { GlobalFree(h); return false; }
        true
    }
}

/// The DROPFILES structure: offset of the names, a point, two flags, then the names.
fn drop_files(paths: &[PathBuf]) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    let mut b = vec![];
    for n in [20u32, 0, 0, 0, 1] { b.extend(n.to_le_bytes()); }
    for p in paths { b.extend(p.as_os_str().encode_wide().chain([0]).flat_map(u16::to_le_bytes)); }
    b.extend([0, 0]);
    b
}

pub fn copy_files(paths: &[PathBuf]) -> Result<()> {
    let busy = || Error::new("clipboard", "Another program is using the clipboard. Try again.");
    // SAFETY: plain calls; a missing window means this thread owns the clipboard.
    let open = (0..15).any(|i| { if i > 0 { std::thread::sleep(Duration::from_millis(20)); } unsafe { OpenClipboard(std::ptr::null_mut()) != 0 } });
    if !open { return Err(busy()); }
    let _open = Opened;
    // SAFETY: the clipboard is open, and the name ends with a zero.
    let effect = unsafe {
        if EmptyClipboard() == 0 { return Err(busy()); }
        RegisterClipboardFormatW("Preferred DropEffect\0".encode_utf16().collect::<Vec<_>>().as_ptr())
    };
    if !give(CF_HDROP, &drop_files(paths)) { return Err(busy()); }
    // 1 = copy. Pasting in Explorer must never move the stored file away.
    give(effect, &1u32.to_le_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::DataExchange::GetClipboardData;
    use windows_sys::Win32::System::StationsAndDesktops::{CreateWindowStationW, SetProcessWindowStation};

    /// Runs in a window station of its own, which has its own clipboard. What the
    /// user has copied is neither read nor replaced.
    #[test]
    fn files_can_be_pasted() {
        let paths = [PathBuf::from(r"C:\Data\Lebenslauf – Zoë.pdf"), PathBuf::from(r"C:\Data\Photo.jpg")];
        // SAFETY: the station belongs to this test process and ends with it.
        unsafe {
            let own = CreateWindowStationW(std::ptr::null(), 0, 0x37f, std::ptr::null());
            assert!(!own.is_null() && SetProcessWindowStation(own) != 0, "a separate clipboard is needed for this test");
        }
        copy_files(&paths).unwrap();
        // SAFETY: the block is read with the size known from what was written.
        unsafe {
            assert!(OpenClipboard(std::ptr::null_mut()) != 0);
            let _o = Opened;
            let h = GetClipboardData(CF_HDROP);
            assert!(!h.is_null());
            let want = drop_files(&paths);
            let got = std::slice::from_raw_parts(GlobalLock(h).cast::<u8>(), want.len()).to_vec();
            GlobalUnlock(h);
            assert_eq!(got, want);
        }
    }
}
