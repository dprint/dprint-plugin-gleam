use serde::Deserialize;
use serde::Serialize;

/// Resolved configuration.
///
/// The Gleam formatter has no options, so this is empty. It always indents
/// with two spaces, uses a line width of 80 and outputs LF newlines.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Configuration {}
