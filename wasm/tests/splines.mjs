// Replay the B-spline and smoothing-spline reference files of tests/ (read in place) through the module,
// with the tolerances of tests/bspline.rs and tests/smoothing.rs, and test invalid input.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, InterpError, STATUS } from '../js/interp.js';

const f = (await load(await readFile(process.argv[2]))).f64;
const rows = async (name) => (await readFile(new URL(`../../tests/${name}`, import.meta.url), 'utf8'))
  .trim().split('\n').filter((l) => !l.startsWith('#')).map((l) => l.split('\t'));
const list = (s) => (s === '' ? [] : s.split(';').map(Number));
const pair = (s) => s.split('|').map(list);
const maxAbs = (v) => v.reduce((m, q) => Math.max(m, Math.abs(q)), 0);
const within = (got, want, scale, kEps, what) =>
  assert.ok(Math.abs(got - want) <= kEps * 2 ** -52 * Math.max(scale, 1), `${what}: got ${got} want ${want}`);
let checks = 0;

for (const r of await rows('bspline_data/bspline.tsv')) {
  const k = Number(r[1]);
  if (r[0] === 'basis') {
    const { span, values } = f.bsplineBasis(list(r[2]), k, Number(r[4]));
    const want = list(r[6]), full = want.map(() => 0);
    values.forEach((v, m) => { full[span - k + m] = v; });
    want.forEach((w, j) => within(full[j], w, 1, 16, 'basis'));
  } else if (r[0] === 'value') {
    const c = list(r[3]), order = Number(r[5]);
    within(f.bsplineDerivative(list(r[2]), c, k, Number(r[4]), order), Number(r[6]), maxAbs(c) * 16 ** order, 256, 'value');
  } else if (r[0] === 'integral') {
    const c = list(r[3]), [a, b] = list(r[4]);
    within(f.bsplineIntegral(list(r[2]), c, k, a, b), Number(r[6]), maxAbs(c), 256, 'integral');
  } else if (r[0] === 'interp') {
    const [x, y] = [list(r[3]), list(r[4])], [left, right] = pair(r[5]), [q, want] = pair(r[6]);
    const end = r[2] === 'nak' ? 'notAKnot' : r[2] === 'natural' ? 'natural' : { kind: 'clamped', left, right };
    const { t, c } = f.bsplineInterpolateEnd(x, y, k, end);
    q.forEach((p, j) => within(f.bsplineValue(t, c, k, p), want[j], 9, 4096, 'interp'));
  } else if (r[0] === 'lsq') {
    const knots = list(r[2]), [q, want] = pair(r[6]);
    const c = f.bsplineLeastSquares(knots, list(r[3]), list(r[4]), k);
    q.forEach((p, j) => within(f.bsplineValue(knots, c, k, p), want[j], 2, 1e6, 'lsq'));
  } else continue;
  checks++;
}

for (const r of await rows('smoothing_data/smoothing.tsv')) {
  const [x, y, w] = [list(r[2]), list(r[3]), list(r[4])];
  const sc = maxAbs(y);
  if (r[0] === 'lam') {
    const res = f.smoothingSplineLambda(x, y, Number(r[5]), w);
    list(r[6]).forEach((e, i) => within(res.fit[i], e, sc, 4096, 'fit'));
    within(res.edf, Number(r[7]), x.length, 4096, 'edf');
    within(res.sse, Number(r[8]), sc * sc * x.length, 4096, 'sse');
    assert.equal(res.lambda, Number(r[5]));
  } else if (r[0] === 'sse') {
    const target = Number(r[5]), want = Number(r[6]), res = f.smoothingSplineSse(x, y, target, w);
    assert.ok(Math.abs(res.lambda - want) <= 1e-7 * want && Math.abs(res.sse - target) <= 1e-9 * target);
    list(r[7]).forEach((e, i) => assert.ok(Math.abs(res.fit[i] - e) <= 1e-7 * Math.max(sc, 1)));
  } else if (r[0] === 'gcv') {
    const res = f.smoothingSplineGcv(x, y, w);
    if (r[10] !== '1') continue;
    assert.ok(Math.abs(res.lambda - Number(r[5])) <= 1e-4 * Number(r[5]));
    list(r[6]).forEach((e, i) => assert.ok(Math.abs(res.fit[i] - e) <= 1e-4 * Math.max(sc, 1)));
  } else continue;
  checks++;
}

// Invalid input: each call fails with the status of the Rust error; the module stays usable afterwards.
const fails = (status, call) => {
  assert.throws(call, (e) => e instanceof InterpError && e.status === status, `status ${status}`);
  checks++;
};
const t = [0, 0, 0, 0, 1, 1, 1, 1], c = [1, 2, 3, 4];
fails(STATUS.OUTSIDE_GRID, () => f.bsplineValue(t, c, 3, 2));
fails(STATUS.INVALID_INPUT, () => f.bsplineValue(t, c, 8, 0.5));
fails(STATUS.LENGTH_MISMATCH, () => f.bsplineValue(t, c.slice(0, 3), 3, 0.5));
fails(STATUS.OUTSIDE_GRID, () => f.bsplineIntegral(t, c, 3, 0, 2));
fails(STATUS.NOT_INCREASING, () => f.bsplineInterpolate([0, 1, 1, 2], [0, 1, 2, 3], 3));
fails(STATUS.INVALID_INPUT, () => f.smoothingSplineLambda([0, 1, 2, 3], [0, 1, 0, 1], -1));
fails(STATUS.TOO_FEW_POINTS, () => f.smoothingSplineLambda([0, 1], [0, 1], 1));
fails(STATUS.INVALID_INPUT, () => f.smoothingSplineGcv([0, 1, 2, 3], [0, 1, 0, 1], [1, 0, 1, 1]));
fails(STATUS.BAD_CALL, () => f.bsplineInterpolateEnd([0, 1, 2, 3], [0, 1, 0, 1], 3, 'periodic'));
assert.equal(f.bsplineValue(t, c, 3, 0.5), 2.5);
console.log(`wasm splines: ${checks} reference rows and invalid-input checks passed`);
