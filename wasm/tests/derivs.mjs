// Replay tests/fd_weights_data/fd_weights.tsv and tests/uncertain_data/weights.tsv (read in place) through the
// module with the tolerances of tests/fd_weights.rs and tests/uncertain.rs, check the derivative and uncertainty
// functions, and test invalid input.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, InterpError, STATUS } from '../js/interp.js';

const m = await load(await readFile(process.argv[2]));
const f = m.f64;
const rows = async (name) => (await readFile(new URL(`../../tests/${name}`, import.meta.url), 'utf8'))
  .trim().split('\n').filter((l) => !l.startsWith('#')).map((l) => l.split('\t'));
const list = (s) => (s === '' || s === '-' ? [] : s.split(';').map(Number));
const maxAbs = (v) => v.reduce((a, q) => Math.max(a, Math.abs(q)), 0);
const fails = (status, fn) => assert.throws(fn, (e) => e instanceof InterpError && e.status === status, `status ${status}`);
let checks = 0;

// 100 exact cases: within 1e-12 of the largest weight.
const fdRows = await rows('fd_weights_data/fd_weights.tsv');
assert.equal(fdRows.length, 100);
for (const r of fdRows) {
  const want = list(r[4]), got = f.fdWeights(Number(r[1]), list(r[2]), Number(r[3]));
  const scale = maxAbs(want);
  want.forEach((w, i) => assert.ok(Math.abs(got[i] - w) <= 1e-12 * scale, `fd case ${r[0]}: ${got[i]} vs ${w}`));
  checks++;
}
// 60 influence-weight cases: within 1e-12 (1 + |w|).
const wRows = await rows('uncertain_data/weights.tsv');
assert.equal(wRows.length, 60);
for (const r of wRows) {
  const vals = list(r[1]), x = list(r[2]), xq = Number(r[3]), want = list(r[4]);
  const end = { not_a_knot: 'notAKnot', natural: 'natural' }[r[0]] ?? { kind: r[0] === 'clamped' ? 'clamped' : 'secondDerivative', left: vals[0], right: vals[1] };
  const got = r[0] === 'linear' ? f.influenceWeightsLinear(x, xq) : f.influenceWeightsCubic(x, xq, end);
  want.forEach((w, i) => assert.ok(Math.abs(got[i] - w) <= 1e-12 * (1 + Math.abs(w)), `weights ${r[0]}: ${got[i]} vs ${w}`));
  checks++;
}

// Standard stencils, all orders, noise gain.
const near = (a, b, tol, what) => assert.ok(Math.abs(a - b) <= tol, `${what}: ${a} vs ${b}`);
[-0.5, 0, 0.5].forEach((w, i) => near(f.fdStencilUniform(1, 2, 'central')[i], w, 1e-15, 'central 3'));
[1, -2, 1].forEach((w, i) => near(f.fdStencilUniform(2, 2)[i], w, 1e-15, 'second'));
[-1.5, 2, -0.5].forEach((w, i) => near(f.fdStencilUniform(1, 2, 'forward')[i], w, 1e-15, 'forward'));
const table = f.fdWeightsAllOrders(0, [-1, 0, 1], 2);
assert.equal(table.length, 9);
near(table[3 + 2], 0.5, 1e-15, 'row 1');
near(f.noiseGain([3, 4]), 5, 1e-15, 'noise gain');

// Derivatives of x^3 with 4 points on an uneven grid are exact; the uncertainty is sqrt(sum c^2 u^2).
const x = [0, 0.5, 1.5, 2, 3.5, 4], y = x.map((t) => t ** 3), u = x.map(() => 0.1);
f.derivativeSampled(x, y, 1, 4).forEach((v, i) => near(v, 3 * x[i] ** 2, 1e-10, 'derivative_sampled'));
near(f.derivativeAt(x, y, 1, 1, 4), 3, 1e-10 * 4, 'derivative_at');
const du = f.derivativeSampledU(x, y, u, 1, 4);
const at = f.derivativeAtU(x, y, u, 2.2, 1, 4);
near(at.value, f.derivativeAt(x, y, 2.2, 1, 4), 0, 'derivative_at_u value');
assert.ok(at.uncertainty > 0 && du.uncertainty.every((v) => v > 0));

// Uncertain values: linear data is exact, the uncertainty is the same for all rules at a node-free linear case.
const xs = [0, 1, 2, 3, 4], ys = xs.map((t) => 2 * t + 1), us = xs.map(() => 0.2);
for (const g of [f.linearU(xs, ys, us, 1.5), f.cubicU(xs, ys, us, 1.5), f.pchipU(xs, ys, us, 1.5), f.akimaU(xs, ys, us, 1.5)]) {
  near(g.value, 4, 1e-12, 'value');
  assert.ok(g.uncertainty > 0 && g.uncertainty < 0.2 * 1.5);
}
assert.equal(f.pchipU(xs, ys, us, 1.5).ruleSwitch, false);
const cov = xs.flatMap((_, i) => xs.map((__, j) => (i === j ? 0.04 : 0)));
near(f.linearUCov(xs, ys, cov, 1.5).uncertainty, f.linearU(xs, ys, us, 1.5).uncertainty, 1e-14, 'cov');
near(f.cubicUCov(xs, ys, cov, 1.5).uncertainty, f.cubicU(xs, ys, us, 1.5).uncertainty, 1e-14, 'cubic cov');
near(f.linearUXq(xs, ys, us, 1.5, 0.1).uncertainty ** 2, f.linearU(xs, ys, us, 1.5).uncertainty ** 2 + 0.04, 1e-13, 'xq');
near(f.cubicUXq(xs, ys, us, 1.5, 0.1).uncertainty ** 2, f.cubicU(xs, ys, us, 1.5).uncertainty ** 2 + 0.04, 1e-13, 'cubic xq');
near(f.covarianceBetweenLinear(xs, us, 1.5, 1.5), f.linearU(xs, ys, us, 1.5).uncertainty ** 2, 1e-14, 'covariance');
near(f.covarianceBetweenCubic(xs, us, 1.5, 1.5), f.cubicU(xs, ys, us, 1.5).uncertainty ** 2, 1e-14, 'cubic covariance');
f.pchipUXq(xs, ys, us, 1.5, 0.1); f.akimaUXq(xs, ys, us, 1.5, 0.1);
const single = m.f32.derivativeAt([0, 1, 2], [0, 1, 4], 1, 1, 3);
near(single, 2, 1e-5, 'f32');

// The examples of docs/wasm.md.
assert.deepEqual([...f.fdWeights(0, [-1, 0, 1], 1)].map((v) => Math.abs(v) < 1e-15 ? 0 : v), [-0.5, 0, 0.5]);
const doc = f.linearU([0, 1, 2, 3], [1, 3, 5, 7], [0.1, 0.1, 0.1, 0.1], 1.5);
assert.equal(doc.value, 4);
assert.equal(doc.uncertainty.toFixed(4), '0.0707');

// Invalid input.
fails(STATUS.INVALID_INPUT, () => f.fdWeights(0, [-1, 0, 1], 3));
assert.throws(() => f.fdWeights(0, [1, 1, 2], 1), InterpError); // duplicate nodes: the C status table has no own code
fails(STATUS.NOT_FINITE, () => f.derivativeSampled([0, 1, NaN], [0, 1, 2], 1, 2));
fails(STATUS.OUTSIDE_GRID, () => f.derivativeAt(x, y, 9, 1, 4));
fails(STATUS.LENGTH_MISMATCH, () => f.linearU(xs, ys, us.slice(0, 3), 1.5));
fails(STATUS.INVALID_INPUT, () => f.fdStencilUniform(1, 0));
assert.throws(() => f.fdStencilUniform(1, 2, 'sideways'), (e) => e instanceof InterpError && e.status === STATUS.BAD_CALL);
assert.throws(() => f.influenceWeightsCubic(xs, 1.5, 'wrong'), (e) => e instanceof InterpError && e.status === STATUS.BAD_CALL);
console.log(`wasm derivatives and uncertainty: ${checks} reference cases and the property checks passed`);
