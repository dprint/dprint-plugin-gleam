# dprint-plugin-gleam

[![npm version](https://img.shields.io/npm/v/@dprint/gleam.svg)](https://www.npmjs.com/package/@dprint/gleam) [![CI](https://github.com/dprint/dprint-plugin-gleam/workflows/CI/badge.svg)](https://github.com/dprint/dprint-plugin-gleam/actions?query=workflow%3ACI)

Wrapper for the [Gleam](https://gleam.run) compiler's formatter for use as a formatting plugin in [dprint](https://github.com/dprint/dprint). It formats Gleam (`.gleam`) files exactly like `gleam format` does, since it's the formatter from the Gleam compiler (the `gleam-format` crate) compiled to Wasm.

## Install

[Install](https://dprint.dev/install/) and [setup](https://dprint.dev/setup/) dprint.

Then in your project's directory with a dprint.json file, run:

```shellsession
dprint add gleam
```

Note: You do not need Gleam installed globally as dprint will run the formatter from the .wasm file in a sandboxed environment.

## Configuration

There's nothing to configure, since `gleam format` has no formatting options. The `"gleam"` key in your dprint.json is only there for consistency with other plugins, and any property in it is reported as unknown:

```jsonc
{
  "gleam": {},
  "plugins": [
    // ...etc...
  ],
}
```

The global configuration doesn't apply either. Like `gleam format`, the plugin always indents with two spaces, uses a line width of 80, and outputs LF newlines, so a file with CRLF newlines is formatted to LF regardless of `newLineKind`. Range formatting isn't supported, so a request to format part of a file leaves it as it is.

A file that doesn't parse is an error with the same message `gleam format` gives.

## JS Formatting API

- [JS Formatter](https://github.com/dprint/js-formatter) - Browser/Deno and Node
- [npm package](https://www.npmjs.com/package/@dprint/gleam)

## Versioning

This repo automatically upgrades to the latest release of Gleam once a day. You can check which version of Gleam is being used by looking at the `gleam-format` tag in the Cargo.toml file in this repo:

https://github.com/dprint/dprint-plugin-gleam/blob/main/Cargo.toml

At the moment, the version of this plugin does not reflect the version of Gleam.

## Credits

- [Gleam](https://gleam.run) by the Gleam contributors, under the Apache-2.0 license.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details. See [third_party](third_party) for the license of the Gleam code it includes.
