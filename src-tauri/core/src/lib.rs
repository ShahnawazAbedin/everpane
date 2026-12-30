//! Everpane core: all business rules, storage, mail and image processing.
//! It has no dependency on Tauri, so everything here is testable on its own.

pub mod ai;
pub mod api;
pub mod backup;
mod clip;
mod convert;
pub mod dates;
pub mod db;
pub mod docs;
mod earlier;
pub mod email;
pub mod entity;
pub mod files;
pub mod gmail;
pub mod image;
mod pages;
pub mod perf;
pub mod secrets;
pub mod services;
mod shrink;

use serde::Serialize;

/// An error that is safe to show to the user. `code` lets the interface react.
#[derive(Debug, Clone, Serialize)]
pub struct Error {
    pub code: &'static str,
    pub message: String,
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new("invalid", message)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        let text = e.to_string();
        if matches!(e, rusqlite::Error::QueryReturnedNoRows) {
            Self::new("not_found", "This item no longer exists.")
        } else if text.contains("UNIQUE constraint") {
            Self::new("duplicate", format!("This already exists. ({text})"))
        } else if text.contains("constraint") {
            Self::new("invalid", format!("The value was not accepted. ({text})"))
        } else {
            Self::new("database", format!("Database problem: {text}"))
        }
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        use std::io::ErrorKind::*;
        let message = match e.kind() {
            NotFound => "The file or folder was not found.".to_string(),
            PermissionDenied => "Windows denied access to this file or folder.".to_string(),
            _ if e.raw_os_error() == Some(32) => {
                "The file is open in another program. Close it and try again.".to_string()
            }
            _ if e.raw_os_error() == Some(112) => "The disk is full.".to_string(),
            _ => format!("File problem: {e}"),
        };
        Self::new("file", message)
    }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Self::new("invalid", format!("Unexpected data: {e}"))
    }
}
