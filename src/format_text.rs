use std::path::Path;

use camino::Utf8Path;
use ecow::EcoString;

use crate::configuration::Configuration;

/// Error that occurred while formatting Gleam text.
#[derive(Debug, thiserror::Error)]
pub enum FormatError {
  /// The text could not be parsed or formatted by the Gleam formatter.
  #[error("{0}")]
  Gleam(String),
}

pub fn format_text(file_path: &Path, input_text: &str, _config: &Configuration) -> Result<Option<String>, FormatError> {
  let mut formatted = String::with_capacity(input_text.len());
  // the path is only used in error messages
  let path = Utf8Path::from_path(file_path).unwrap_or(Utf8Path::new("<stdin>"));
  gleam_format::pretty(&mut formatted, &EcoString::from(input_text), path)
    .map_err(|err| FormatError::Gleam(err.pretty_string()))?;

  Ok(if formatted == input_text { None } else { Some(formatted) })
}
