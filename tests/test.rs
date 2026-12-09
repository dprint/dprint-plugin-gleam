extern crate dprint_development;
extern crate dprint_plugin_gleam;

use std::path::PathBuf;
use std::sync::Arc;

use dprint_core::configuration::*;
use dprint_development::*;
use dprint_plugin_gleam::configuration::Configuration;
use dprint_plugin_gleam::configuration::resolve_config;
use dprint_plugin_gleam::*;

#[test]
fn test_specs() {
  let global_config = GlobalConfiguration::default();

  run_specs(
    &PathBuf::from("./tests/specs"),
    &ParseSpecOptions {
      default_file_name: "file.gleam",
    },
    &RunSpecsOptions {
      fix_failures: false,
      format_twice: true,
    },
    {
      let global_config = global_config.clone();
      Arc::new(move |file_path, file_text, _range, spec_config| {
        let spec_config: ConfigKeyMap = serde_json::from_value(spec_config.clone().into()).unwrap();
        let config_result = resolve_config(spec_config, &global_config);
        ensure_no_diagnostics(&config_result.diagnostics);

        format_text(file_path, file_text, &config_result.config).map_err(|err| err.into())
      })
    },
    Arc::new(move |_file_path, _file_text, _spec_config| panic!("Plugin does not support dprint-core tracing.")),
  )
}

#[test]
fn should_fail_on_parse_error() {
  let err = format_text(&PathBuf::from("./file.gleam"), "pub fn main( {\n", &default_config()).unwrap_err();
  let message = err.to_string();
  assert!(message.contains("Syntax error"), "{message}");
  assert!(message.contains("file.gleam:1:14"), "{message}");
}

#[test]
fn should_format_crlf_to_lf() {
  let file_path = PathBuf::from("./file.gleam");
  let result = format_text(
    &file_path,
    "pub fn main() {\r\n  \"a\r\nb\"\r\n}\r\n",
    &default_config(),
  )
  .unwrap();
  // the Gleam lexer reads a CRLF in a string as LF too, so the value doesn't change
  assert_eq!(result.unwrap(), "pub fn main() {\n  \"a\nb\"\n}\n");
}

#[test]
fn should_report_unknown_properties() {
  let mut config = ConfigKeyMap::new();
  config.insert("lineWidth".to_string(), ConfigKeyValue::from_i32(100));
  let result = resolve_config(config, &GlobalConfiguration::default());
  assert_eq!(result.diagnostics.len(), 1);
  assert_eq!(result.diagnostics[0].property_name, "lineWidth");
}

#[test]
fn should_have_no_schema_properties() {
  let schema: serde_json::Value = serde_json::from_str(include_str!("../deployment/schema.json")).unwrap();
  assert!(schema["properties"].as_object().unwrap().is_empty());
  let config = serde_json::to_value(default_config()).unwrap();
  assert!(config.as_object().unwrap().is_empty());
}

fn default_config() -> Configuration {
  resolve_config(Default::default(), &GlobalConfiguration::default()).config
}
