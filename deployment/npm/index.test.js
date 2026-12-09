// @ts-check
const assert = require("assert");
const createFromBuffer = require("@dprint/formatter").createFromBuffer;
const getBuffer = require("./index").getBuffer;

const formatter = createFromBuffer(getBuffer());
const result = formatter.formatText({
  filePath: "file.gleam",
  fileText: "pub fn main(){io.println(\"hi\")}",
});

assert.strictEqual(result, "pub fn main() {\n  io.println(\"hi\")\n}\n");
