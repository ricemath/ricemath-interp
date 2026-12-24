// Example of docs/wasm.md. Usage: node wasm/js/example.mjs <path of the .wasm file>
import { readFileSync } from "node:fs";
import { InterpError, load } from "./interp.js";

const m = await load(readFileSync(process.argv[2]));
const x = [0, 1, 2, 4];
const y = [1, 3, 2, 5];
const list = (values, digits) => Array.from(values, (v) => v.toPrecision(digits)).join(" ");

const d = m.f64.cubicSplineSlopes(x, y);
console.log(`cubic spline slopes: ${list(d, 15)}`);
const p = m.f64.cubicEval(x, y, d, 3);
console.log(`cubic at t = 3 (value, d1, d2): ${list([p.value, p.d1, p.d2], 15)}`);
console.log(`cubic integral from 0 to 4: ${list([m.f64.cubicIntegral(x, y, d, 0, 4)], 15)}`);
console.log(`f32 pchip slopes: ${list(m.f32.pchipSlopes(x, y), 6)}`);
console.log(`linear values: ${list(m.f64.linearValuesSorted(x, y, [0.5, 1.5, 3]), 15)}`);
const g = m.f64.bilinear([0, 1], [0, 2], [2, 8, 1, 7], 0.5, 1);
console.log(`bilinear (value, dx, dy): ${list([g.value, g.dx, g.dy], 15)}`);
const sp = m.f64.bsplineInterpolate([0, 1, 2, 3], [0, 1, 0, 1], 3);
console.log(`b-spline value at 1.5: ${list([m.f64.bsplineValue(sp.t, sp.c, 3, 1.5)], 15)}`);
const sm = m.f64.smoothingSplineLambda([0, 1, 2, 3, 4], [0, 1, 0, 1, 0], 0.5);
console.log(`smoothing spline fit: ${list(sm.fit, 6)}`);
try {
  m.f64.cubicEval(x, y, d, 5, "error");
  process.exitCode = 1;
} catch (error) {
  if (!(error instanceof InterpError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input="${error.input}" reason="${error.reason}"`);
}
