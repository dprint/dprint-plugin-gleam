# @dprint/gleam

npm distribution of [dprint-plugin-gleam](https://github.com/dprint/dprint-plugin-gleam) which is an adapter plugin for the [Gleam](https://gleam.run) compiler's formatter.

Use this with [@dprint/formatter](https://github.com/dprint/js-formatter) or just use @dprint/formatter and download the [dprint-plugin-gleam Wasm file](https://github.com/dprint/dprint-plugin-gleam/releases).

## Example

```ts
import { createFromBuffer } from "@dprint/formatter";
import { getBuffer } from "@dprint/gleam";

const formatter = createFromBuffer(getBuffer());

console.log(formatter.formatText({
  filePath: "main.gleam",
  fileText: "pub fn main(){io.println(\"hi\")}",
}));
```
