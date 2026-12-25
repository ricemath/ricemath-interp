import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/interp.js";
import { setEngine } from "../src/engine.ts";
import * as basic from "../src/functions.ts";
import * as derivatives from "../src/uncertainty.ts";
import * as rational from "../src/rational.ts";
import * as aaa from "../src/rational_aaa.ts";
import * as splines from "../src/splines.ts";
import { bits, decode, fixtures, traces } from "./lib/fixtures.ts";
import type { Trace } from "./lib/fixtures.ts";
const custom = { ...basic, ...splines, ...rational, ...aaa, ...derivatives };
type Argument = number | string | number[][];
type Binding = (...args: Argument[]) => number | boolean | number[][];
const bindings = custom as unknown as Record<string, Binding | undefined>;
function binding(name: string): Binding {
  const fn = bindings[name];
  assert.ok(typeof fn === "function", `missing custom function: ${name}`);
  return fn;
}
function invoke(row: Trace): number[] {
  const a = row.args.slice();
  const take = (n: number): number[][] => [a.splice(0, n)];
  const scalar = (): number => a.splice(0, 1)[0] ?? NaN;
  const fn = binding(row.name);
  let args: Argument[];
  if (row.name === "check_grid") {
    const minimum = scalar();
    args = ["x", [a], minimum];
  } else if (row.name === "check_values") args = ["v", [a], a.length];
  else if (row.name === "find_interval") {
    const t = scalar();
    args = [[a], t];
  } else if (["bilinear", "bicubic", "bicubic_slopes"].includes(row.name)) {
    const p = row.name === "bicubic_slopes" ? [] : [scalar(), scalar()];
    const nx = scalar(),
      ny = scalar();
    args = [take(nx), take(ny)];
    args.push(row.name === "bicubic" ? take(nx * ny) : take(a.length));
    if (row.name === "bicubic") args.push([a]);
    if (p.length) args.push([p], row.code);
  } else {
    const prefix =
      row.name === "cubic_spline_slopes" || row.name.endsWith("integral")
        ? [scalar(), scalar()]
        : row.name.endsWith("eval")
          ? [scalar()]
          : [];
    const n = scalar();
    args = [take(n), take(row.name.endsWith("slopes") ? a.length : n)];
    if (["cubic_eval", "cubic_integral", "cubic_values_sorted"].includes(row.name))
      args.push(take(row.name === "cubic_values_sorted" ? n : a.length));
    if (row.name === "cubic_spline_slopes") args.push(row.code, ...prefix);
    else if (!row.name.endsWith("slopes"))
      args.push(...prefix, ...(row.name.endsWith("sorted") ? [[a]] : []), row.code);
  }
  const value = fn(...args);
  return typeof value === "boolean" ? [] : typeof value === "number" ? [value] : value.flat();
}
const rows = await traces();
const path = process.env.RICEMATH_INTERP_WASM;
assert.ok(path, "RICEMATH_INTERP_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);
await test("every f64 wrapper member has a custom function", (): void => {
  // aaaWorkLen sizes a buffer for the wrapper: a worksheet has no buffers.
  // docs/excel.md names these members as not offered in the add-in (a cell holds one value); the rest
  // of the derivative and uncertainty members are served by FD_WEIGHTS and INTERPOLATE_U.
  const notOffered = new Set([
    "fdWeightsAllOrders",
    "fdStencilUniform",
    "derivativeSampled",
    "derivativeAt",
    "derivativeSampledU",
    "derivativeAtU",
    "noiseGain",
    "influenceWeightsLinear",
    "influenceWeightsCubic",
    "linearUCov",
    "linearUXq",
    "covarianceBetweenLinear",
    "cubicUCov",
    "cubicUXq",
    "covarianceBetweenCubic",
    "pchipUXq",
    "akimaUXq",
    "linearU",
    "cubicU",
    "pchipU",
    "akimaU",
    "fdWeights",
  ]);
  for (const member of Object.keys(wrapper.f64).filter(
    (name): boolean => name !== "call" && name !== "aaaWorkLen",
  )) {
    if (notOffered.has(member)) continue;
    binding(member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`));
  }
  assert.ok(typeof custom.fd_weights === "function" && typeof custom.interpolate_u === "function");
  assert.throws((): Binding => binding("missing_member"), /missing_member/);
});
await test("every native f64 trace gives equal bits or the mapped Excel error", (): void => {
  const seen = new Set<string>();
  let replayed = 0,
    unbound = 0;
  for (const row of rows) {
    if (!bindings[row.name]) {
      unbound++;
      continue;
    }
    const label = `${row.file} ${row.caseName} ${row.name}`;
    if (row.status)
      assert.throws(
        (): number[] => invoke(row),
        new RegExp(`${row.status <= 8 ? "#NUM!" : "#VALUE!"}.*${row.input}`),
        label,
      );
    else assert.deepEqual(invoke(row).map(bits), row.results.map(bits), label);
    seen.add(row.name);
    replayed++;
  }
  console.log(`Excel replay: ${String(replayed)} f64 lines, ${String(unbound)} unbound lines`);
  // The 13 spline functions have no native trace; excel/tests/splines.test.ts replays their reference files.
  for (const name of wrapper.functionNames.slice(2, 17))
    assert.ok(seen.has(name), `missing replay: ${name}`);
  assert.equal(unbound, 0);
});
await test("fixture reader covers all eight generated tables and absent bit fields", async (): Promise<void> => {
  assert.deepEqual(decode("-"), []);
  for (const name of ["slopes", "points", "integrals", "grid2d"])
    for (const suffix of ["", "_f32"]) {
      const table = await fixtures(name + suffix);
      const header = table.shift();
      assert.ok(header && table.length);
      for (const row of table) assert.equal(row.length, header.length);
    }
});
await test("enum and point checks reject malformed Excel inputs", (): void => {
  const x = [[0, 1]];
  for (const value of [-1, 0.5, NaN, Infinity, 4]) {
    assert.throws((): number[][] => custom.cubic_spline_slopes(x, x, value), /#VALUE!/);
    assert.throws((): number => custom.linear_integral(x, x, 0, 1, value), /#VALUE!/);
  }
  for (const p of [[], [[0]], [[0, 0, 0]]])
    assert.throws((): number[][] => custom.bilinear(x, x, [[0, 1, 1, 2]], p), /#NUM!.*p/);
});
