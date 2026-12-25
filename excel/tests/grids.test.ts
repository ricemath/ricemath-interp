import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/interp.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.env.RICEMATH_INTERP_WASM;
assert.ok(path, "RICEMATH_INTERP_WASM must name the wasm module");
setEngine(await load(await readFile(path)));
async function rows(name: string): Promise<string[][]> {
  const text = await readFile(new URL(`../../tests/${name}`, import.meta.url), "utf8");
  return text
    .split("\n")
    .filter((line): boolean => line !== "" && !line.startsWith("#"))
    .map((line): string[] => line.split("\t"));
}
const list = (s: string): number[] => s.split(";").map(Number);
const cell = (v: number[]): number[][] => [v];
const near = (a: number, b: number, tol: number, label: string): void => {
  assert.ok(Math.abs(a - b) <= tol, `${label}: ${String(a)} want ${String(b)}`);
};

await test("Given the common grid file, when replayed through the Excel functions, then values match", async (): Promise<void> => {
  let n = 0;
  for (const [kind = "", axesText = "", zText = "", pText = "", wantText = ""] of await rows(
    "ndgrid_data/ndgrid.tsv",
  )) {
    const axes = axesText.split("|").map(list);
    const z = list(zText);
    const p = list(pText);
    const want = list(wantText);
    const tol = 1 + 16 * Math.max(...z.map(Math.abs));
    const lengths = cell(axes.map((a): number => a.length));
    const knots = cell(axes.flat());
    if (kind === "linear") {
      const r = f.linear_nd_grad(lengths, knots, cell(z), cell(p))[0] ?? [];
      r.forEach((v, k): void => {
        near(v, want[k] ?? NaN, (k === 0 ? 1e-13 : 8e-13) * tol, "linear");
      });
      near(f.linear_nd(lengths, knots, cell(z), cell(p)), want[0] ?? NaN, 1e-13 * tol, "nd");
    } else if (kind === "nearest") {
      assert.equal(f.nearest_nd(lengths, knots, cell(z), cell(p)), want[0]);
    } else {
      const [x = [], y = [], w = []] = axes;
      const s = f.tricubic_slopes(cell(x), cell(y), cell(w), cell(z));
      const r = f.tricubic(cell(x), cell(y), cell(w), cell(z), s, cell(p))[0] ?? [];
      r.forEach((v, k): void => {
        near(v, want[k] ?? NaN, 1e-11 * tol, "tricubic");
      });
    }
    n++;
  }
  assert.equal(n, 34);
});

await test("Given the common scattered file, when replayed, then values match", async (): Promise<void> => {
  const kernels: Record<string, number> = { thin_plate: 0, cubic: 1, gaussian: 2, multiquadric: 3 };
  let n = 0;
  for (const [
    kind = "",
    name = "",
    dimText = "",
    shapeText = "",
    extra = "",
    ptsText = "",
    yText = "",
    qText = "",
    wantText = "",
  ] of await rows("scattered_data/scattered.tsv")) {
    const dim = Number(dimText);
    const pts = ptsText.split("|").map(list);
    const y = list(yText).map((v): number[] => [v]);
    const want = Number(wantText);
    if (kind === "rbf") {
      const shape = Number(shapeText);
      const k = kernels[name] ?? -1;
      const fit = f.rbf_fit(k, dim, pts, y, shape, Number(extra));
      const tol = (fit[0]?.[0] ?? 0) > 1e10 ? 1e-6 : 1e-8;
      const v = f.rbf_value(k, dim, pts, fit.slice(1), cell(list(qText)), shape);
      assert.ok(Math.abs(v - want) / (1 + Math.abs(want)) < tol, `rbf ${name}`);
    } else {
      near(
        f.idw_value(dim, pts, y, cell(list(qText)), Number(extra)),
        want,
        1e-13 * (1 + Math.abs(want)),
        "idw",
      );
    }
    n++;
  }
  assert.equal(n, 99);
});

await test("Given invalid input, when called, then the worksheet error names the input", (): void => {
  const a = [[0, 1]];
  const z = [[0, 3, 2, 5, 1, 4, 3, 6]];
  const p = [[0.5, 0.5, 0.5]];
  assert.throws(
    (): number => f.linear_nd([[2, 2, 2]], [[0, 1, 0, 1, 0, 1]], z, [[2, 0.5, 0.5]]),
    /#NUM!/,
  );
  assert.throws((): number => f.linear_nd([[2, 2, 2]], [[0, 1, 0, 1, 0, 1]], z, p, 3), /#VALUE!/);
  assert.throws((): number => f.linear_nd([[2, 2]], [[0, 1, 0, 1, 0, 1]], z, p), /#NUM!.*knots/);
  assert.throws((): number[][] => f.linear3(a, a, a, z, [[0.5, 0.5]]), /#NUM!.*p/);
  assert.throws(
    (): number[][] =>
      f.rbf_fit(
        0,
        2,
        [
          [0, 0],
          [1, 0],
          [0, 1],
          [0, 0],
        ],
        [[1], [2], [3], [4]],
      ),
    /#VALUE!/,
  );
  assert.throws((): number => f.idw_value(1, [[0], [1]], [[1], [2]], [[0.5]], 0), /#NUM!.*power/);
});
