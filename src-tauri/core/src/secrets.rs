//! Secrets live in Windows Credential Manager only. They are never written to
//! the database, settings, logs or backups, and never reach the interface.

use crate::{Error, Result};
use windows_sys::Win32::Foundation::{GetLastError, ERROR_NOT_FOUND};
use windows_sys::Win32::Security::Credentials::{CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC};

/// Windows allows 2,560 bytes per generic credential.
const MAX: usize = 2_560;

fn own(name: &str) -> String { format!("Everpane/{name}") }
/// The same entry as LifeOS named it, up to version 0.4.0.
fn old(name: &str) -> String { format!("LifeOS/{name}") }
fn wide(target: &str) -> Vec<u16> { target.encode_utf16().chain([0]).collect() }
fn failed(action: &str) -> Error {
    // SAFETY: reads the calling thread's last error code.
    Error::new("credentials", format!("Windows Credential Manager could not {action} the sign-in (error {}).", unsafe { GetLastError() }))
}

pub fn set(name: &str, value: &str) -> Result<()> { write(&own(name), value) }
pub fn get(name: &str) -> Result<Option<String>> { read(&own(name)) }
pub fn delete(name: &str) -> Result<()> { erase(&own(name)) }
pub fn earlier(name: &str) -> Result<Option<String>> { read(&old(name)) }
#[cfg(test)]
pub fn set_earlier(name: &str, value: &str) -> Result<()> { write(&old(name), value) }
#[cfg(test)]
pub fn delete_earlier(name: &str) -> Result<()> { erase(&old(name)) }

fn write(target: &str, value: &str) -> Result<()> {
    if value.len() > MAX {
        return Err(Error::new("credentials", "The sign-in data is too long for Windows Credential Manager."));
    }
    let (mut t, mut user, mut blob) = (wide(target), "Everpane\0".encode_utf16().collect::<Vec<_>>(), value.as_bytes().to_vec());
    let c = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: t.as_mut_ptr(),
        UserName: user.as_mut_ptr(),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // SAFETY: every pointer refers to a live, NUL-terminated or sized buffer above.
    let ok = unsafe { CredWriteW(&c, 0) };
    blob.fill(0);
    if ok == 0 { Err(failed("save")) } else { Ok(()) }
}

fn read(target: &str) -> Result<Option<String>> {
    let t = wide(target);
    let mut p: *mut CREDENTIALW = std::ptr::null_mut();
    // SAFETY: on success Windows returns one allocation, copied and then freed here.
    unsafe {
        if CredReadW(t.as_ptr(), CRED_TYPE_GENERIC, 0, &mut p) == 0 {
            return if GetLastError() == ERROR_NOT_FOUND { Ok(None) } else { Err(failed("read")) };
        }
        let c = &*p;
        let bytes = if c.CredentialBlobSize == 0 { vec![] } else { std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize).to_vec() };
        CredFree(p.cast());
        String::from_utf8(bytes).map(Some).map_err(|_| Error::new("credentials", "The saved sign-in is damaged."))
    }
}

fn erase(target: &str) -> Result<()> {
    let t = wide(target);
    // SAFETY: `t` is a live NUL-terminated string.
    unsafe {
        if CredDeleteW(t.as_ptr(), CRED_TYPE_GENERIC, 0) == 0 && GetLastError() != ERROR_NOT_FOUND {
            return Err(failed("remove"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn saves_reads_replaces_and_removes() {
        let n = format!("self-test-{}", crate::db::new_id());
        assert_eq!(super::get(&n).unwrap(), None);
        super::set(&n, "first-ünï").unwrap();
        super::set(&n, "second").unwrap();
        assert_eq!(super::get(&n).unwrap().as_deref(), Some("second"));
        assert!(super::set(&n, &"x".repeat(3000)).is_err());
        super::delete(&n).unwrap();
        super::delete(&n).unwrap();
        assert_eq!(super::get(&n).unwrap(), None);
    }
}
