/**
 * Checks for a new Gleam release and, when there is one, bumps the
 * dependency and runs the checks. It doesn't commit or publish anything: the
 * daily maintenance automation runs it locally, then does any fixing, review,
 * PR and release itself.
 *
 * Exits with code 1 when the checks fail after a bump.
 */
import { $, CargoToml, semver } from "automation";

const rootDirPath = $.path(import.meta.dirname!).parentOrThrow();
const cargoToml = new CargoToml(rootDirPath.join("Cargo.toml"));
const currentTag = getGleamCargoTomlTag(cargoToml.text());
const currentVersion = tagToVersion(currentTag);

$.logStep("Getting latest version...");
const latestTag = await getLatestGleamTag();
const latestVersion = tagToVersion(latestTag);
if (semver.compare(semver.parse(currentVersion), semver.parse(latestVersion)) >= 0) {
  $.log("No new update found. Exiting.");
  Deno.exit(0);
}

$.log(`Found new version: ${currentVersion} -> ${latestVersion}`);
$.logStep("Updating Cargo.toml...");
const isPatchBump = semver.parse(currentVersion).major === semver.parse(latestVersion).major
  && semver.parse(currentVersion).minor === semver.parse(latestVersion).minor;
cargoToml.replaceAll(`tag = "${currentTag}"`, `tag = "${latestTag}"`);
// gleam-format is a git dependency, so cargo has to resolve it at the new tag
await $`cargo update -p gleam-format`;

// the plugin distributes Gleam's licence (see src/wasm_plugin.rs), so keep it in sync
$.logStep("Updating third_party/gleam/LICENCE...");
const licence = await $.request(`https://raw.githubusercontent.com/gleam-lang/gleam/${latestTag}/LICENCE`).text();
rootDirPath.join("third_party/gleam/LICENCE").writeTextSync(licence);

// a failing check is left for the maintenance automation to fix, and it also
// reviews every minor bump for formatting changes, so this only reports.
$.logStep("Running checks (test + clippy + wasm build)...");
const checks = await runChecks();
const summary = `Updated Gleam ${currentVersion} -> ${latestVersion} (${isPatchBump ? "patch" : "minor"}).`;
if (!checks.passed) {
  $.log(checks.output);
  $.logError("Error", `${summary} Checks failed.`);
  Deno.exit(1);
}
$.log(`${summary} Checks passed.`);

// the checks a release has to pass. clippy denies warnings like CI does, and
// the wasm release build is included because that is what actually ships.
// `inheritPiped` + `captureCombined` streams the output live while also
// capturing it for the summary at the end.
async function runChecks(): Promise<{ passed: boolean; output: string }> {
  const results = [
    await capture($`cargo test`),
    await capture($`cargo clippy --all-targets --all-features -- -D warnings`),
  ];
  const wasmBuild = await capture($`cargo build --target wasm32-unknown-unknown --features wasm --release`);
  results.push(wasmBuild);
  const failures = results.filter((r) => r.code !== 0).map((r) => r.combined);
  if (wasmBuild.code === 0) {
    const importError = checkWasmImports();
    if (importError != null) {
      failures.push(importError);
    }
  }
  return {
    passed: failures.length === 0,
    output: failures.join("\n\n"),
  };
}

// stand-ins in third_party/ stop applying when gleam moves past their version,
// and any new wasm-bindgen dependency adds JavaScript imports that dprint
// doesn't provide. Cargo only warns about unused patches, so inspect the Wasm.
function checkWasmImports(): string | undefined {
  const wasmPath = rootDirPath.join("target/wasm32-unknown-unknown/release/dprint_plugin_gleam.wasm");
  const module = new WebAssembly.Module(Deno.readFileSync(wasmPath.toString()));
  const imports = WebAssembly.Module.imports(module);
  if (imports.length === 0) {
    return undefined;
  }
  const list = imports.map((imp) => `${imp.module}.${imp.name}`).join(", ");
  return `Built Wasm module has unexpected imports: ${list}. `
    + "Check that the stand-ins in third_party/ still match gleam's dependencies.";
}

function capture(command: ReturnType<typeof $>) {
  return command
    .stdout("inheritPiped")
    .stderr("inheritPiped")
    .captureCombined()
    .noThrow();
}

function getGleamCargoTomlTag(text: string) {
  const match = text.match(/^gleam-format = \{ git = "https:\/\/github\.com\/gleam-lang\/gleam", tag = "([^"]+)"/m);
  const tag = match?.[1];
  if (tag == null) {
    throw new Error("Could not find the gleam-format tag in Cargo.toml.");
  }
  $.logLight("Found gleam-format tag in Cargo.toml:", tag);
  return tag;
}

// the Gleam compiler crates aren't published to crates.io, so its GitHub
// releases are the source of truth. The latest release is never a prerelease.
async function getLatestGleamTag() {
  const data = await $.request("https://api.github.com/repos/gleam-lang/gleam/releases/latest")
    .header(getGitHubHeaders())
    .json<{ tag_name?: string }>();
  const tag = data.tag_name;
  if (tag == null || semver.tryParse(tagToVersion(tag)) == null) {
    throw new Error(`Could not find the latest release of Gleam: ${JSON.stringify(data)}`);
  }
  $.logLight("Latest Gleam release:", tag);
  return tag;
}

// Gleam's tags look like v1.19.2
function tagToVersion(tag: string) {
  return tag.replace(/^v/, "");
}

// authenticates the requests to GitHub when there's a token, since
// unauthenticated ones get rate limited on the runners' shared IPs
function getGitHubHeaders(): Record<string, string> {
  const token = Deno.env.get("GITHUB_TOKEN");
  return token ? { authorization: `Bearer ${token}` } : {};
}
