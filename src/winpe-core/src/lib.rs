//! WinPERust core library.
//!
//! Owns Win10/11 micro-WinPE profiles, open-source GitHub & Rust tool catalogs,
//! surgical `en-US` / WOW64 / font / driver stripping rules, pre-flight PE32+
//! verification, SHA-256 verification, RAM/WIM sizing estimator, and atomic
//! WinPE build script/manifest staging.

pub mod build;
pub mod config;
pub mod doctor;
pub mod plan;
pub mod selftest;
pub mod sha256;
pub mod wizard;

pub fn tool_name() -> &'static str {
    "WinPERust"
}

pub fn tool_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn tool_author() -> &'static str {
    "Dr. Sohil Momin"
}

pub fn tool_website() -> &'static str {
    "https://drsamonline.github.com"
}

pub fn tool_website_display() -> &'static str {
    "drsamonline.github.com"
}
