//! A stand-in for `getrandom` 0.2, pulled in through `hexpm` and `ring` with the
//! `wasm32_unknown_unknown_js` feature.
//!
//! Formatting never asks for random bytes, and `getrandom`'s `js` feature takes
//! precedence over its `custom` feature, pulling in `wasm-bindgen` imports that
//! dprint doesn't provide.

use std::fmt;

/// Placeholder for `getrandom::Error`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Error;

impl Error {
  /// Error returned because randomness is unsupported.
  pub const UNSUPPORTED: Self = Self;
}

impl fmt::Display for Error {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("getrandom is unsupported")
  }
}

impl std::error::Error for Error {}

/// Always fails with [`Error::UNSUPPORTED`].
pub fn getrandom(_dest: &mut [u8]) -> Result<(), Error> {
  Err(Error::UNSUPPORTED)
}
