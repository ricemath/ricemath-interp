import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { InterpError, load, STATUS } from "../../wasm/js/interp.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { check_grid, check_values, find_interval } from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/i);
});
const path = process.env.RICEMATH_INTERP_WASM;
assert.ok(path, "RICEMATH_INTERP_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);

await test("grid functions dispatch f64 ranges in row order", (): void => {
  const range = [
    [0, 1],
    [2, 4],
  ];
  const flat = range.flat();
  wrapper.f64.checkGrid(flat, 2);
  assert.equal(check_grid("knots", range, 2), true);
  wrapper.f64.checkValues(flat);
  assert.equal(check_values("values", range, 4), true);
  for (const t of [-1, -0, 0.5, 1, 2, 4, 9, NaN]) {
    assert.ok(Object.is(find_interval(range, t), wrapper.f64.findInterval(flat, t)));
  }
  assert.throws((): number => wrapper.f64.findInterval([], 0), InterpError);
  assert.throws((): number => find_interval([], 0), /#NUM!.*x/);
});

await test("invalid inputs map to NUM and retain the input name", (): void => {
  assert.throws((): boolean => check_grid("knots", [[1, 1]], 2), /#NUM!.*knots/);
  assert.throws((): boolean => check_values("values", [[NaN]], 1), /#NUM!.*values/);
  assert.throws((): boolean => check_values("values", [[1]], 2), /#NUM!.*values/);
  for (const count of [-1, 0.5, Infinity, NaN, 16777217]) {
    assert.throws((): boolean => check_grid("x", [[0, 1]], count), /#NUM!.*min_points/);
    assert.throws((): boolean => check_values("v", [[1]], count), /#NUM!.*len/);
  }
});

await test("error factory receives mapped codes; other exceptions pass through", (): void => {
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  for (const status of [STATUS.INVALID_INPUT, STATUS.OUTSIDE_GRID, STATUS.OUT_OF_RANGE]) {
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new InterpError(status, "failure", { input: "t" });
        }),
      /#NUM!.*t/,
    );
  }
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new InterpError(STATUS.BAD_CALL, "bad_call");
      }),
    /#VALUE!/,
  );
  const original = new TypeError("original");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelStart = gate.indexOf("\nE_T0=$SECONDS\n");
const excelEnd = gate.indexOf("\nXLL_CC=", excelStart);
assert.ok(excelStart >= 0 && excelEnd > excelStart, "Excel gate section must exist");
const excelGate = gate.slice(excelStart, excelEnd);
const tools = await readFile(new URL("../../tools/gate_tools.sh", import.meta.url), "utf8");
const prerequisites = /GATE_TOOLS=\(([\s\S]*?)\)\n/.exec(gate)?.[1];
assert.ok(prerequisites, "gate prerequisite list must exist");
const preflight = /gate_check_all_tools\(\) \{[\s\S]*?\n\}/.exec(gate)?.[0];
assert.ok(preflight, "gate prerequisite function must exist");
await test("Excel prerequisites fail together before any step when PATH lacks tools", (): void => {
  const result = spawnSync(
    "/bin/bash",
    [
      "-eu",
      "-c",
      `
    fail() { printf '%s\\n' "$*" >&2; exit 1; }
    ${tools}
    ${preflight}
    export PATH=/nonexistent
    gate_check_all_tools tsc eslint prettier
    printf 'unexpected gate step\\n'
  `,
    ],
    { encoding: "utf8", env: { ...process.env, PATH: "/nonexistent" } },
  );
  assert.equal(result.status, 1, result.stderr);
  for (const tool of ["tsc", "eslint", "prettier"]) {
    assert.match(result.stderr, new RegExp(`MISSING TOOL: ${tool}`));
    assert.match(prerequisites, new RegExp(`\\b${tool}\\b`));
  }
  assert.equal(result.stdout, "");
  const preflightCall = gate.indexOf('gate_check_all_tools "${GATE_TOOLS[@]}"');
  assert.ok(
    preflightCall >= 0 && preflightCall < gate.indexOf('step "no scratch or build files tracked"'),
    "prerequisites must be checked before the first step",
  );
});

await test("gate rejects lint exceptions without a rule or reason and names the line", (): void => {
  const checker = excelGate.split("<<'PY_CHECK'\n")[1]?.split("\nPY_CHECK")[0];
  assert.ok(checker);
  const disable = ["eslint", "disable"].join("-");
  for (const comment of [`// ${disable}`, `// ${disable}-next-line no-console`]) {
    const result: SpawnSyncReturns<string> = spawnSync(
      "python3",
      [
        "-I",
        "-c",
        `
from unittest.mock import patch
class InputPath:
    suffix = '.ts'
    def read_text(self): return ${JSON.stringify(comment)}
    def __str__(self): return 'excel/src/bad.ts'
with patch('pathlib.Path.rglob', return_value=[InputPath()]):
    exec(${JSON.stringify(checker)})
`,
      ],
      { encoding: "utf8" },
    );
    assert.equal(result.status, 1);
    assert.match(result.stderr, /excel\/src\/bad.ts:1:/);
  }
});
