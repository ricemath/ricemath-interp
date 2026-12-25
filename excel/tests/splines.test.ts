import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/interp.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as s from "../src/splines.ts";

// Replays the reference files of tests/ (read in place) through the worksheet functions,
// with the tolerances of tests/bspline.rs and tests/smoothing.rs.
const path = process.env.RICEMATH_INTERP_WASM;
assert.ok(path, "RICEMATH_INTERP_WASM must name the wasm module");
setEngine(await load(await readFile(path)));
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));

const rows = async (name: string): Promise<string[][]> =>
  (await readFile(new URL(`../../tests/${name}`, import.meta.url), "utf8"))
    .trim()
    .split("\n")
    .filter((line) => !line.startsWith("#"))
    .map((line) => line.split("\t"));
const list = (text: string | undefined): number[] => (!text ? [] : text.split(";").map(Number));
const pair = (text: string | undefined): [number[], number[]] => {
  const [a, b] = (text ?? "").split("|");
  return [list(a), list(b)];
};
const row = (v: number[]): number[][] => [v];
const col = (r: number[][]): number[] => r.map((cells) => cells[0] ?? NaN);
const maxAbs = (v: number[]): number => v.reduce((m, q) => Math.max(m, Math.abs(q)), 0);
function within(got: number, want: number, scale: number, kEps: number, what: string): void {
  assert.ok(
    Math.abs(got - want) <= kEps * 2 ** -52 * Math.max(scale, 1),
    `${what}: got ${String(got)} want ${String(want)}`,
  );
}

await test("Given the B-spline reference rows, when replayed, then each result is within the Rust tolerance", async (): Promise<void> => {
  let checked = 0;
  for (const r of await rows("bspline_data/bspline.tsv")) {
    const k = Number(r[1]);
    const knots = list(r[2]);
    if (r[0] === "basis") {
      const out = s.bspline_basis(row(knots), k, Number(r[4]))[0] ?? [];
      const want = list(r[6]);
      const full = want.map(() => 0);
      out.slice(1).forEach((v, m) => (full[(out[0] ?? 0) - k + m] = v));
      want.forEach((w, j) => {
        within(full[j] ?? NaN, w, 1, 16, "basis");
      });
    } else if (r[0] === "value") {
      const c = list(r[3]);
      const order = Number(r[5]);
      const got = s.bspline_derivative(row(knots), row(c), k, Number(r[4]), order);
      within(got, Number(r[6]), maxAbs(c) * 16 ** order, 256, "value");
    } else if (r[0] === "integral") {
      const c = list(r[3]);
      const [a = 0, b = 0] = list(r[4]);
      within(
        s.bspline_integral(row(knots), row(c), k, a, b),
        Number(r[6]),
        maxAbs(c),
        256,
        "integral",
      );
    } else if (r[0] === "interp") {
      const [x, y] = [list(r[3]), list(r[4])];
      const [left, right] = pair(r[5]);
      const end = r[2] === "nak" ? 0 : r[2] === "natural" ? 1 : 2;
      const out = col(s.bspline_interpolate_end(row(x), row(y), k, end, row(left), row(right)));
      const nc = end === 0 ? x.length : x.length + Math.max(k, 1) - 1;
      const [t, c] = [out.slice(0, out.length - nc), out.slice(out.length - nc)];
      const [q, want] = pair(r[6]);
      q.forEach((p, j) => {
        within(s.bspline_value(row(t), row(c), k, p), want[j] ?? NaN, 9, 4096, "interp");
      });
    } else if (r[0] === "lsq") {
      const c = col(s.bspline_least_squares(row(knots), row(list(r[3])), row(list(r[4])), k));
      const [q, want] = pair(r[6]);
      q.forEach((p, j) => {
        within(s.bspline_value(row(knots), row(c), k, p), want[j] ?? NaN, 2, 1e6, "lsq");
      });
    } else continue;
    checked++;
  }
  assert.ok(checked > 300, `${String(checked)} rows`);
});

await test("Given the smoothing reference rows, when replayed, then each result is within the Rust tolerance", async (): Promise<void> => {
  let checked = 0;
  for (const r of await rows("smoothing_data/smoothing.tsv")) {
    const [x, y, w] = [list(r[2]), list(r[3]), list(r[4])];
    const n = x.length;
    const sc = maxAbs(y);
    if (r[0] === "lam") {
      const out = col(s.smoothing_spline_lambda(row(x), row(y), Number(r[5]), row(w)));
      list(r[6]).forEach((e, i) => {
        within(out[i] ?? NaN, e, sc, 4096, "fit");
      });
      within(out[2 * n + 1] ?? NaN, Number(r[7]), n, 4096, "edf");
      within(out[2 * n + 2] ?? NaN, Number(r[8]), sc * sc * n, 4096, "sse");
      assert.equal(out[2 * n], Number(r[5]));
    } else if (r[0] === "sse") {
      const target = Number(r[5]);
      const out = col(s.smoothing_spline_sse(row(x), row(y), target, row(w)));
      assert.ok(Math.abs((out[2 * n] ?? NaN) - Number(r[6])) <= 1e-7 * Number(r[6]));
      assert.ok(Math.abs((out[2 * n + 2] ?? NaN) - target) <= 1e-9 * target);
      list(r[7]).forEach((e, i) => {
        assert.ok(Math.abs((out[i] ?? NaN) - e) <= 1e-7 * Math.max(sc, 1));
      });
    } else if (r[0] === "gcv") {
      const out = col(s.smoothing_spline_gcv(row(x), row(y), row(w)));
      if (r[10] !== "1") continue;
      assert.ok(Math.abs((out[2 * n] ?? NaN) - Number(r[5])) <= 1e-4 * Number(r[5]));
      list(r[6]).forEach((e, i) => {
        assert.ok(Math.abs((out[i] ?? NaN) - e) <= 1e-4 * Math.max(sc, 1));
      });
    } else continue;
    checked++;
  }
  assert.ok(checked > 20, `${String(checked)} rows`);
});

await test("Given invalid input, when a function is called, then it throws an Excel error that names the input", (): void => {
  const knots = row([0, 0, 0, 0, 1, 1, 1, 1]);
  const coefficients = row([1, 2, 3, 4]);
  assert.throws((): number => s.bspline_value(knots, coefficients, 3, 2), /#NUM!/);
  assert.throws((): number => s.bspline_value(knots, coefficients, 8, 0.5), /#NUM!/);
  assert.throws((): number => s.bspline_value(knots, coefficients, 0.5, 0.5), /#NUM!.*k/);
  assert.throws(
    (): number[][] =>
      s.smoothing_spline_gcv(row([0, 1, 2, 3]), row([0, 1, 0, 1]), row([1, 0, 1, 1])),
    /#NUM!/,
  );
  assert.throws(
    (): number[][] => s.bspline_interpolate_end(row([0, 1, 2, 3]), row([0, 1, 0, 1]), 3, 7, [], []),
    /#VALUE!/,
  );
  assert.equal(s.bspline_value(knots, coefficients, 3, 0.5), 2.5);
});
