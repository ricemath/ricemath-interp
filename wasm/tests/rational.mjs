// Check the rational interpolation functions on exact cubic data with the tolerances of tests/rational.rs
// (the repository has no reference file for this method), and test invalid input.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, InterpError, STATUS } from '../js/interp.js';

const m = await load(await readFile(process.argv[2]));
const f = m.f64;
const cubic = (t) => 1 + t * (-2 + t * (0.5 + t * 0.25));
const slope = (t) => -2 + t * (1 + t * 0.75);
const x = [0, 0.3, 1.1, 1.5, 2.6, 3.0, 4.2];
const y = x.map(cubic);
const w = f.floaterHormannWeights(x, 3);
assert.equal(w.length, x.length);
let checks = 0;
for (const t of [0.1, 0.77, 2.0, 3.9, 4.2, 5.0]) {
  const v = f.barycentricRationalEval(x, y, w, t, 'endPiece');
  assert.ok(Math.abs(v - cubic(t)) < 1e-9, `value at ${t}: ${v}`);
  assert.ok(Math.abs(f.barycentricRationalDerivative(x, y, w, t, 'endPiece') - slope(t)) < 1e-8, `slope at ${t}`);
  assert.equal(f.floaterHormann(x, y, 3, t, 'endPiece'), v);
  checks++;
}
x.forEach((p, i) => {
  assert.equal(f.barycentricRationalEval(x, y, w, p), y[i]);
  assert.ok(Math.abs(f.barycentricRationalDerivative(x, y, w, p) - slope(p)) < 1e-8);
  checks++;
});
// f32 module path.
const v32 = m.f32.floaterHormann([0, 1, 2, 3], [0, 1, 8, 27], 3, 1.5);
assert.ok(Math.abs(v32 - 3.375) < 1e-4);
// Invalid input: each call fails with the status of the Rust error; the module stays usable afterwards.
const fails = (status, call) => {
  assert.throws(call, (e) => e instanceof InterpError && e.status === status, `status ${status}`);
  checks++;
};
fails(STATUS.INVALID_INPUT, () => f.floaterHormannWeights([0, 1, 2], 3));
fails(STATUS.OUTSIDE_GRID, () => f.floaterHormann([0, 1, 2], [0, 1, 4], 2, 5));
fails(STATUS.NOT_INCREASING, () => f.floaterHormannWeights([0, 1, 1], 1));
fails(STATUS.TOO_FEW_POINTS, () => f.floaterHormannWeights([0], 0));
fails(STATUS.LENGTH_MISMATCH, () => f.barycentricRationalEval(x, y, w.slice(0, 3), 1));
assert.equal(f.floaterHormann([0, 1, 2], [0, 1, 4], 2, 1), 1);
console.log(`wasm rational: ${checks} checks passed`);
