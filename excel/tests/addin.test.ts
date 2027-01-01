import assert from "node:assert/strict";
import type { SpawnSyncReturns } from "node:child_process";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import * as basic from "../src/functions.ts";
import * as derivatives from "../src/uncertainty.ts";
import * as rational from "../src/rational.ts";
import * as aaa from "../src/rational_aaa.ts";
import * as splines from "../src/splines.ts";

const functions = { ...basic, ...splines, ...rational, ...aaa, ...derivatives };

const wasmPath = process.env.RICEMATH_INTERP_WASM;
assert.ok(wasmPath);
const root = new URL("../../", import.meta.url);
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "interp-addin-"));
  cpSync(new URL("excel", root), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): SpawnSyncReturns<string> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
    cwd: dir,
  });
}
await test("Given JSDoc, when checked, then metadata matches every exported function", (): void => {
  const dir = sandbox();
  const result = run(dir, "functions-json", "--check");
  assert.equal(result.status, 0, result.stderr);
  const metadata = JSON.parse(
    readFileSync(join(dir, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string; parameters: { type: string; dimensionality: string }[] }[];
  };
  assert.equal(metadata.functions.length, 64);
  assert.deepEqual(
    metadata.functions[0]?.parameters.map((p) => [p.type, p.dimensionality]),
    [
      ["string", "scalar"],
      ["number", "matrix"],
      ["number", "scalar"],
    ],
  );
  const path = join(dir, "excel/src/functions.ts");
  const original = readFileSync(path, "utf8");
  writeFileSync(path, original.replace("Grid name for errors", "Changed grid name for errors"));
  const changed = run(dir, "functions-json", "--check");
  assert.notEqual(changed.status, 0);
  assert.match(changed.stderr, /CHECK_GRID.*line/);
  writeFileSync(
    path,
    original.replace("@param name Grid name for errors (text, no unit).", "@param name"),
  );
  assert.match(run(dir, "functions-json").stderr, /CHECK_GRID.*param name/);
  writeFileSync(path, original.replace("Check finite, strictly increasing knots.", ""));
  assert.match(run(dir, "functions-json").stderr, /CHECK_GRID.*description/);
});
await test("Given a manifest, when checked, then bad namespace, resource and XML fail", (): void => {
  const dir = sandbox();
  const path = join(dir, "excel/manifest.xml");
  const original = readFileSync(path, "utf8");
  assert.equal(run(dir, "check-manifest").status, 0);
  for (const [before, after] of [
    ['DefaultValue="INTERP"', 'DefaultValue="WRONG"'],
    ["/excel/src/functions.html", "/missing.html"],
    ["</OfficeApp>", "</Broken>"],
    ["0.1.2.0", "0.2.0.0"],
    ["c032b0b5-e4cc-4a32-904d-e933b428ef3b", "invalid"],
    ["https://localhost:3000", "http://localhost:3000"],
  ] as const) {
    writeFileSync(path, original.replace(before, after));
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Given metadata, when registered, then the map holds exactly its ids", async (): Promise<void> => {
  const associated: string[] = [];
  let ready: (() => Promise<void>) | undefined;
  Object.assign(globalThis, {
    Office: {
      onReady: (fn: () => Promise<void>): void => {
        ready = fn;
      },
    },
    CustomFunctions: {
      associate: (id: string, fn: unknown): void => {
        assert.equal(fn, functions[id.toLowerCase() as keyof typeof functions]);
        associated.push(id);
      },
      Error: class extends Error {},
      ErrorCode: { invalidNumber: "num", notAvailable: "na", invalidValue: "value" },
    },
    fetch: (): Promise<Response> => Promise.resolve(new Response(readFileSync(wasmPath))),
  });
  await import("../src/register.ts");
  assert.ok(ready);
  await ready();
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  assert.deepEqual(associated.sort(), metadata.functions.map((f) => f.id).sort());
});

await test("Given build inputs, when built, then every runtime asset exists", (): void => {
  const dir = sandbox();
  cpSync(new URL("wasm/js", root), join(dir, "wasm/js"), { recursive: true });
  const result = run(dir, "build", join(dir, "dist"));
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /SKIPPED:.*wasm/);
  for (const path of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/interp.js",
    "wasm/js/number-forms.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    assert.ok(readFileSync(join(dir, "dist", path)).length, path);
  }
  mkdirSync(join(dir, "target/wasm"), { recursive: true });
  cpSync(wasmPath, join(dir, "target/wasm/ricemath_interp_wasm.wasm"), {
    recursive: true,
  });
  assert.equal(run(dir, "build", join(dir, "dist")).status, 0);
  assert.deepEqual(
    readFileSync(join(dir, "dist/excel/src/ricemath_interp_wasm.wasm")),
    readFileSync(wasmPath),
  );
});
