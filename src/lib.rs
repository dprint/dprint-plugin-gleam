pub mod configuration;
mod format_text;

pub use format_text::FormatError;
pub use format_text::format_text;

#[cfg(feature = "wasm")]
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod wasm_plugin;

// gleam-core depends on getrandom (see Cargo.toml), but formatting never asks
// for random bytes
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
getrandom::register_custom_getrandom!(unsupported_getrandom);

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn unsupported_getrandom(_buf: &mut [u8]) -> Result<(), getrandom::Error> {
  Err(getrandom::Error::UNSUPPORTED)
}
