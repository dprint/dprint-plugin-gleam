//! A stand-in for the `reqwest` crate, which gleam-core only uses in
//! `Error::http_reqwest_error` and formatting never calls.
//!
//! On `wasm32-unknown-unknown`, `reqwest` pulls in `wasm-bindgen`, `js-sys` and
//! `web-sys`, adding JavaScript imports that dprint doesn't provide and stopping
//! the plugin from loading.

use std::fmt;

/// Placeholder for `reqwest::Error`.
#[derive(Debug)]
pub struct Error(());

impl fmt::Display for Error {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("reqwest is unsupported")
  }
}

impl std::error::Error for Error {}
