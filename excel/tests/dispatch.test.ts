import assert from "node:assert/strict";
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
  assert.equal(wrapper.f64.checkGrid(flat, 2), undefined);
  assert.equal(check_grid("knots", range, 2), true);
  assert.equal(wrapper.f64.checkValues(flat), undefined);
  assert.equal(check_values("values", range, 4), true);
  for (const t of [-1, -0, 0.5, 1, 2, 4, 9, NaN]) {
    assert.ok(Object.is(find_interval(range, t), wrapper.f64.findInterval(flat, t)));
  }
  assert.equal(find_interval([], 0), wrapper.f64.findInterval([], 0));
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
