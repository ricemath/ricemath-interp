import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/interp.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as s from "../src/splines.ts";

const path = process.env.RICEMATH_INTERP_WASM;
assert.ok(path, "RICEMATH_INTERP_WASM must name the wasm module");
setEngine(await load(await readFile(path)));
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));

type Range = number[][];
const list = (text: string): number[] => (text === "" ? [] : text.split(";").map(Number));
const col = (v: number[]): Range => v.map((x): number[] => [x]);
const maxAbs = (v: number[]): number => v.reduce((a, b) => Math.max(a, Math.abs(b)), 0);
async function rows(name: string): Promise<string[][]> {
  const text = await readFile(new URL(`../../tests/${name}`, import.meta.url), "utf8");
  return text
    .trim()
    .split("\n")
    .filter((l) => !l.startsWith("#"))
    .map((l) => l.split("\t"));
}
function within(got: number, want: number, scale: number, k: number): void {
  assert.ok(
    Math.abs(got - want) <= k * 2 ** -52 * Math.max(scale, 1),
    `got ${String(got)} want ${String(want)}`,
  );
}

await test("Given the B-spline reference rows, when the custom functions run, then values agree with the Rust tolerances", async (): Promise<void> => {
  let checked = 0;
  for (const r of await rows("bspline_data/bspline.tsv")) {
    const k = Number(r[1]);
    if (r[0] === "value") {
      const c = list(r[3] ?? "");
      const order = Number(r[5]);
      const got = s.bspline_derivative(col(list(r[2] ?? "")), col(c), k, Number(r[4]), order, 0);
      within(got, Number(r[6]), maxAbs(c) * 16 ** order, 256);
      checked++;
    } else if (r[0] === "integral") {
      const c = list(r[3] ?? "");
      const [a = 0, b = 0] = list(r[4] ?? "");
      within(
        s.bspline_integral(col(list(r[2] ?? "")), col(c), k, a, b),
        Number(r[6]),
        maxAbs(c),
        256,
      );
      checked++;
    } else if (r[0] === "lsq") {
      const knots = list(r[2] ?? "");
      const [qs = "", ws = ""] = (r[6] ?? "").split("|");
      const c = s.bspline_least_squares(
        col(knots),
        col(list(r[3] ?? "")),
        col(list(r[4] ?? "")),
        k,
      );
      const want = list(ws);
      list(qs).forEach((q, j) => {
        within(s.bspline_value(col(knots), c, k, q), want[j] ?? NaN, 2, 1e6);
        checked++;
      });
    }
  }
  assert.ok(checked > 100);
});

await test("Given the smoothing reference rows, when SMOOTHING_SPLINE_LAMBDA runs, then fit, edf and sse agree", async (): Promise<void> => {
  let checked = 0;
  for (const r of await rows("smoothing_data/smoothing.tsv")) {
    if (r[0] !== "lam") continue;
    const x = list(r[2] ?? ""),
      y = list(r[3] ?? ""),
      w = list(r[4] ?? "");
    const out = s.smoothing_spline_lambda(col(x), col(y), Number(r[5]), col(w)).flat();
    const sc = maxAbs(y);
    list(r[6] ?? "").forEach((e, i) => {
      within(out[3 + i] ?? NaN, e, sc, 4096);
    });
    within(out[1] ?? NaN, Number(r[7]), x.length, 4096);
    within(out[2] ?? NaN, Number(r[8]), sc * sc * x.length, 4096);
    checked++;
  }
  assert.ok(checked > 0);
});

await test("Given invalid input, when a spline function runs, then it throws an Excel error", (): void => {
  assert.throws((): number => s.bspline_value(col([0, 0, 1, 1]), col([1, 2]), 1, 2), /#NUM!/);
  assert.throws(
    (): Range =>
      s.smoothing_spline_lambda(col([0, 1, 2, 3]), col([0, 1, 0, 1]), -1, col([1, 1, 1, 1])),
    /#NUM!/,
  );
  assert.throws(
    (): Range => s.bspline_interpolate_end(col([0, 1, 2]), col([0, 1, 0]), 3, 7, [[0]], [[0]]),
    /#VALUE!/,
  );
  const t = s.bspline_interpolate(col([0, 1, 2, 3]), col([0, 1, 0, 1]), 3).flat();
  assert.equal(t.length, 12);
  assert.equal(
    s
      .bspline_basis(col([0, 0, 1, 1]), 1, 0.25)
      .flat()
      .join(" "),
    "1 0.75 0.25",
  );
});
