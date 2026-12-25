import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/interp.js";
import { setEngine } from "../src/engine.ts";
import { fd_weights, interpolate_u } from "../src/uncertainty.ts";

const path = process.env.RICEMATH_INTERP_WASM;
assert.ok(path, "RICEMATH_INTERP_WASM must name the wasm module");
setEngine(await load(await readFile(path)));
const list = (s: string): number[] => s.split(";").map(Number);

await test("Given the 100 exact reference cases, when FD_WEIGHTS runs, then each weight is within 1e-12 of the largest weight", async (): Promise<void> => {
  const text = await readFile(
    new URL("../../tests/fd_weights_data/fd_weights.tsv", import.meta.url),
    "utf8",
  );
  const rows = text
    .trim()
    .split("\n")
    .filter((l): boolean => !l.startsWith("#"));
  assert.equal(rows.length, 100);
  for (const row of rows) {
    const f = row.split("\t");
    const want = list(f[4] ?? "");
    const got = fd_weights(Number(f[1]), [list(f[2] ?? "")], Number(f[3]));
    assert.equal(got.length, 1);
    const scale = Math.max(...want.map(Math.abs));
    want.forEach((w, i): void => {
      assert.ok(Math.abs((got[0]?.[i] ?? NaN) - w) <= 1e-12 * scale, `case ${f[0] ?? ""}`);
    });
  }
});

await test("Given exact linear data, when INTERPOLATE_U runs, then the value is exact and the uncertainty is positive", (): void => {
  const x = [[0, 1, 2, 3, 4]];
  const y = [[1, 3, 5, 7, 9]];
  const u = [[0.1, 0.1, 0.1, 0.1, 0.1]];
  for (const method of [0, 1, 2, 3]) {
    const r = interpolate_u(x, y, u, 1.5, method);
    assert.equal(r.length, 1);
    assert.equal(r[0]?.length, 2);
    assert.ok(Math.abs((r[0][0] ?? NaN) - 4) < 1e-12, `value ${String(method)}`);
    assert.ok((r[0][1] ?? 0) > 0 && (r[0][1] ?? 1) < 0.15, `uncertainty ${String(method)}`);
  }
  assert.ok(Math.abs((interpolate_u(x, y, u, 1.5, 0)[0]?.[1] ?? 0) - Math.sqrt(0.02) / 2) < 1e-15);
});

await test("Given invalid input, when the functions run, then the Excel error is raised", (): void => {
  assert.throws((): number[][] => fd_weights(0, [[-1, 0, 1]], 3), /#NUM!/);
  assert.throws((): number[][] => fd_weights(0, [[-1, 0, 1]], 0.5), /#NUM!/);
  const x = [[0, 1, 2]];
  assert.throws((): number[][] => interpolate_u(x, x, [[0.1, 0.1]], 1, 0), /#NUM!/);
  assert.throws((): number[][] => interpolate_u(x, x, x, 5, 0), /#NUM!/);
  assert.throws((): number[][] => interpolate_u(x, x, x, 1, 4), /#VALUE!/);
});
