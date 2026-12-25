import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/interp.js";
import { setEngine } from "../src/engine.ts";
import {
  akima_u_xq,
  covariance_between_cubic,
  covariance_between_linear,
  cubic_u_cov,
  cubic_u_xq,
  derivative_at,
  derivative_at_u,
  derivative_sampled,
  derivative_sampled_u,
  fd_stencil_uniform,
  fd_weights,
  fd_weights_all_orders,
  influence_weights_cubic,
  influence_weights_linear,
  interpolate_u,
  linear_u_cov,
  linear_u_xq,
  noise_gain,
  pchip_u_xq,
} from "../src/uncertainty.ts";

const path = process.env.RICEMATH_INTERP_WASM;
assert.ok(path, "RICEMATH_INTERP_WASM must name the wasm module");
setEngine(await load(await readFile(path)));
const list = (s: string): number[] => s.split(";").map(Number);
const near = (a: number | undefined, b: number, tol: number, what: string): void => {
  assert.ok(Math.abs((a ?? NaN) - b) <= tol, `${what}: got ${String(a)}, want ${String(b)}`);
};

const clean = (m: number[][]): number[][] => m.map((r): number[] => r.map((v): number => v + 0));

const x = [[0, 1, 2.5, 4, 5]];
const y = [[1, 3, 2, 5, 4]];
const u = [[0.1, 0.2, 0.1, 0.3, 0.1]];
const cov = [
  [0.01, 0, 0, 0, 0],
  [0, 0.04, 0, 0, 0],
  [0, 0, 0.01, 0, 0],
  [0, 0, 0, 0.09, 0],
  [0, 0, 0, 0, 0.01],
];

await test("Given the reference weights, when INFLUENCE_WEIGHTS_LINEAR and INFLUENCE_WEIGHTS_CUBIC run, then each weight is within 1e-9", async (): Promise<void> => {
  const text = await readFile(
    new URL("../../tests/uncertain_data/weights.tsv", import.meta.url),
    "utf8",
  );
  let rows = 0;
  for (const line of text.trim().split("\n")) {
    if (line.startsWith("#")) continue;
    const f = line.split("\t");
    const name = f[0] ?? "";
    const nodes = [list(f[2] ?? "")];
    const xq = Number(f[3]);
    const want = list(f[4] ?? "");
    let got: number[][] | undefined;
    if (name === "linear") got = influence_weights_linear(nodes, xq);
    if (name === "not_a_knot") got = influence_weights_cubic(nodes, xq);
    if (name === "natural") got = influence_weights_cubic(nodes, xq, 1);
    if (got === undefined) continue;
    rows += 1;
    assert.equal(got[0]?.length, want.length);
    want.forEach((w, i): void => {
      near(got[0]?.[i], w, 1e-9 * (1 + Math.abs(w)), `${name} ${String(i)}`);
    });
  }
  assert.ok(rows >= 30, `rows ${String(rows)}`);
});

await test("Given the reference stencils, when FD_WEIGHTS_ALL_ORDERS runs, then each row is the row of FD_WEIGHTS of that order", async (): Promise<void> => {
  const text = await readFile(
    new URL("../../tests/fd_weights_data/fd_weights.tsv", import.meta.url),
    "utf8",
  );
  let checked = 0;
  for (const line of text.trim().split("\n")) {
    if (line.startsWith("#")) continue;
    const f = line.split("\t");
    const nodes = [list(f[2] ?? "")];
    const order = Number(f[3]);
    const want = list(f[4] ?? "");
    const all = fd_weights_all_orders(Number(f[1]), nodes, order);
    assert.equal(all.length, order + 1);
    const scale = Math.max(...want.map(Math.abs));
    want.forEach((w, i): void => {
      near(all[order]?.[i], w, 1e-12 * scale, `case ${f[0] ?? ""}`);
    });
    assert.deepEqual(all[order], fd_weights(Number(f[1]), nodes, order)[0]);
    checked += 1;
  }
  assert.equal(checked, 100);
  assert.deepEqual(clean(fd_weights_all_orders(0, [[-1, 0, 1]], 2)), [
    [0, 1, 0],
    [-0.5, 0, 0.5],
    [1, -2, 1],
  ]);
});

await test("Given standard stencils, when FD_STENCIL_UNIFORM runs, then the weights are the known ones", (): void => {
  assert.deepEqual(clean(fd_stencil_uniform(2, 2, 0)), [[1, -2, 1]]);
  assert.deepEqual(clean(fd_stencil_uniform(1, 2, 0)), [[-0.5, 0, 0.5]]);
  assert.deepEqual(clean(fd_stencil_uniform(1, 1, 1)), [[-1, 1]]);
  assert.deepEqual(clean(fd_stencil_uniform(1, 1, 2)), [[-1, 1]]);
});

await test("Given samples of a quadratic, when DERIVATIVE_SAMPLED runs, then each derivative is exact and the uncertainty is positive", (): void => {
  const xs = [[0, 1, 2, 3, 4, 5]];
  const ys = [xs[0]?.map((v): number => v * v) ?? []];
  const d = derivative_sampled(xs, ys, 1, 3);
  assert.equal(d.length, 1);
  xs[0]?.forEach((v, i): void => {
    near(d[0]?.[i], 2 * v, 1e-12, `node ${String(v)}`);
  });
  const d2 = derivative_sampled(xs, ys, 2, 4);
  d2[0]?.forEach((v): void => {
    near(v, 2, 1e-11, "second derivative");
  });
  const r = derivative_sampled_u(xs, ys, [[0.1, 0.1, 0.1, 0.1, 0.1, 0.1]], 1, 3);
  assert.equal(r.length, 2);
  assert.deepEqual(r[0], d[0]);
  assert.ok(r[1]?.every((v): boolean => v > 0 && v < 1));
});

await test("Given samples of a quadratic, when DERIVATIVE_AT and DERIVATIVE_AT_U run, then the derivative is exact", (): void => {
  const xs = [[0, 1, 2, 3, 4, 5]];
  const ys = [xs[0]?.map((v): number => v * v) ?? []];
  near(derivative_at(xs, ys, 2.5, 1, 3), 5, 1e-12, "derivative");
  const r = derivative_at_u(xs, ys, [[0.1, 0.1, 0.1, 0.1, 0.1, 0.1]], 2.5, 1, 3);
  near(r[0]?.[0], 5, 1e-12, "value");
  assert.ok((r[0]?.[1] ?? 0) > 0);
  assert.throws((): number => derivative_at(xs, ys, 9, 1, 3), /#NUM!/);
  assert.throws((): number[][] => derivative_at_u(xs, ys, [[0.1]], 2.5, 1, 3), /#NUM!/);
});

await test("Given weights, when NOISE_GAIN runs, then it is the square root of the sum of squares", (): void => {
  assert.equal(noise_gain([[3, 4]]), 5);
  const w = influence_weights_linear(x, 1.75);
  near(noise_gain(w), Math.sqrt(0.5), 1e-15, "gain at the middle of a piece");
});

await test("Given the same data, when the covariance and query-uncertainty forms run, then they agree with INTERPOLATE_U", (): void => {
  const xq = 1.75;
  const methods = [
    [0, (): number[][] => linear_u_cov(x, y, cov, xq)],
    [1, (): number[][] => cubic_u_cov(x, y, cov, xq)],
    [0, (): number[][] => linear_u_xq(x, y, u, xq, 0)],
    [1, (): number[][] => cubic_u_xq(x, y, u, xq, 0)],
    [2, (): number[][] => pchip_u_xq(x, y, u, xq, 0)],
    [3, (): number[][] => akima_u_xq(x, y, u, xq, 0)],
  ] as const;
  for (const [method, run] of methods) {
    const want = interpolate_u(x, y, u, xq, method)[0] ?? [];
    const got = run()[0] ?? [];
    near(got[0], want[0] ?? NaN, 1e-12, `value ${String(method)}`);
    near(got[1], want[1] ?? NaN, 1e-12, `uncertainty ${String(method)}`);
  }
  for (const f of [linear_u_xq, cubic_u_xq, pchip_u_xq, akima_u_xq]) {
    const base = f(x, y, u, xq, 0)[0]?.[1] ?? NaN;
    const more = f(x, y, u, xq, 0.5)[0]?.[1] ?? NaN;
    assert.ok(more > base, "a query uncertainty adds to the result uncertainty");
  }
  const natural = cubic_u_cov(x, y, cov, xq, 1)[0] ?? [];
  assert.ok((natural[1] ?? 0) > 0);
});

await test("Given two query points, when COVARIANCE_BETWEEN_* runs, then the covariance of a point with itself is the variance", (): void => {
  const lin = linear_u_xq(x, y, u, 1.75, 0)[0]?.[1] ?? NaN;
  near(covariance_between_linear(x, u, 1.75, 1.75), lin * lin, 1e-15, "linear variance");
  const cub = cubic_u_xq(x, y, u, 1.75, 0)[0]?.[1] ?? NaN;
  near(covariance_between_cubic(x, u, 1.75, 1.75), cub * cub, 1e-15, "cubic variance");
  const nat = cubic_u_xq(x, y, u, 1.75, 0, 1)[0]?.[1] ?? NaN;
  near(covariance_between_cubic(x, u, 1.75, 1.75, 1), nat * nat, 1e-15, "natural variance");
  near(covariance_between_linear(x, u, 0.5, 4.5), 0, 1e-15, "far points share no node");
});

await test("Given invalid input, when the new functions run, then the Excel error is raised", (): void => {
  assert.throws((): number[][] => influence_weights_linear(x, 9), /#NUM!/);
  assert.throws((): number[][] => influence_weights_cubic(x, 9), /#NUM!/);
  assert.throws((): number[][] => influence_weights_cubic(x, 1, 2), /#VALUE!/);
  assert.throws((): number[][] => fd_weights_all_orders(0, [[-1, 0, 1]], 3), /#NUM!/);
  assert.throws((): number[][] => fd_stencil_uniform(1, 1, 3), /#VALUE!/);
  assert.throws((): number[][] => fd_stencil_uniform(0, 1, 0), /#NUM!/);
  assert.throws((): number[][] => derivative_sampled(x, y, 1, 9), /#NUM!/);
  assert.throws((): number[][] => derivative_sampled_u(x, y, [[0.1]], 1, 3), /#NUM!/);
  assert.throws((): number[][] => linear_u_cov(x, y, [[1, 2]], 1), /#NUM!/);
  assert.throws((): number[][] => cubic_u_cov(x, y, cov, 9), /#NUM!/);
  assert.throws((): number[][] => linear_u_xq(x, y, u, 1, -1), /#NUM!/);
  assert.throws((): number[][] => pchip_u_xq(x, y, u, 9, 0), /#NUM!/);
  assert.throws((): number[][] => akima_u_xq(x, y, u, 1, Number.NaN), /#NUM!/);
  assert.throws((): number => covariance_between_linear(x, u, 9, 1), /#NUM!/);
  assert.throws((): number => covariance_between_cubic(x, [[0.1]], 1, 1), /#NUM!/);
});
