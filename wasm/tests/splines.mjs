// Replay the common B-spline and smoothing spline reference files (tests/bspline_data, tests/smoothing_data)
// through the WebAssembly module, with the tolerances of the Rust tests, and test invalid input.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, InterpError } from '../js/interp.js';

const m = await load(await readFile(process.argv[2]));
const f = m.f64;
const rows = async (name) => (await readFile(new URL(`../../tests/${name}`, import.meta.url), 'utf8'))
  .trim().split('\n').filter((l) => !l.startsWith('#')).map((l) => l.split('\t'));
const list = (s) => (s === '' ? [] : s.split(';').map(Number));
const pair = (s) => s.split('|').map(list);
const maxAbs = (v) => v.reduce((a, b) => Math.max(a, Math.abs(b)), 0);
const EPS = 2 ** -52;
let checks = 0;
const within = (got, want, scale, k, what) => {
  checks++;
  assert.ok(Math.abs(got - want) <= k * EPS * Math.max(scale, 1), `${what}: got ${got} want ${want}`);
};

for (const r of await rows('bspline_data/bspline.tsv')) {
  const k = Number(r[1]);
  if (r[0] === 'basis') {
    const want = list(r[6]);
    const { index, values } = f.bsplineBasis(list(r[2]), k, Number(r[4]));
    const full = new Array(want.length).fill(0);
    values.forEach((v, j) => { full[index - k + j] = v; });
    want.forEach((w, j) => within(full[j], w, 1, 16, 'basis'));
  } else if (r[0] === 'value') {
    const c = list(r[3]), order = Number(r[5]);
    within(f.bsplineDerivative(list(r[2]), c, k, Number(r[4]), order), Number(r[6]), maxAbs(c) * 16 ** order, 256, 'value');
  } else if (r[0] === 'integral') {
    const c = list(r[3]), [a, b] = list(r[4]);
    within(f.bsplineIntegral(list(r[2]), c, k, a, b), Number(r[6]), maxAbs(c), 256, 'integral');
  } else if (r[0] === 'interp') {
    const x = list(r[3]), y = list(r[4]);
    const [left, right] = pair(r[5]), [q, want] = pair(r[6]);
    const end = r[2] === 'nak' ? 'notAKnot' : r[2] === 'natural' ? 'natural' : { kind: 'clamped', left, right };
    const { t, c } = f.bsplineInterpolateEnd(x, y, k, end);
    q.forEach((p, j) => within(f.bsplineValue(t, c, k, p), want[j], 9, 4096, 'interp'));
  } else if (r[0] === 'lsq') {
    const knots = list(r[2]), [q, want] = pair(r[6]);
    const c = f.bsplineLeastSquares(knots, list(r[3]), list(r[4]), k);
    q.forEach((p, j) => within(f.bsplineValue(knots, c, k, p), want[j], 2, 1e6, 'lsq'));
  }
}

for (const r of await rows('smoothing_data/smoothing.tsv')) {
  const x = list(r[2]), y = list(r[3]), w = list(r[4]);
  const sc = maxAbs(y), n = x.length;
  if (r[0] === 'lam') {
    const s = f.smoothingSplineLambda(x, y, Number(r[5]), w);
    list(r[6]).forEach((e, i) => within(s.fit[i], e, sc, 4096, 'fit'));
    within(s.edf, Number(r[7]), n, 4096, 'edf');
    within(s.sse, Number(r[8]), sc * sc * n, 4096, 'sse');
    assert.equal(s.lambda, Number(r[5]));
  } else if (r[0] === 'sse') {
    const target = Number(r[5]), want = Number(r[6]);
    const s = f.smoothingSplineSse(x, y, target, w);
    assert.ok(Math.abs(s.lambda - want) <= 1e-7 * want && Math.abs(s.sse - target) <= 1e-9 * target, 'sse lambda');
    list(r[7]).forEach((e, i) => assert.ok(Math.abs(s.fit[i] - e) <= 1e-7 * Math.max(sc, 1), 'sse fit'));
    checks++;
  } else if (r[0] === 'gcv') {
    const s = f.smoothingSplineGcv(x, y, w);
    if (r[10] === '1') {
      const want = Number(r[5]);
      assert.ok(Math.abs(s.lambda - want) <= 1e-4 * want, 'gcv lambda');
      list(r[6]).forEach((e, i) => assert.ok(Math.abs(s.fit[i] - e) <= 1e-4 * Math.max(sc, 1), 'gcv fit'));
      checks++;
    }
  }
}

// Invalid input comes back as an InterpError; the module stays usable.
const t = [0, 0, 1, 1];
assert.throws(() => f.bsplineValue(t, [1, 2], 1, 2), (e) => e instanceof InterpError);
assert.throws(() => f.bsplineInterpolateEnd([0, 1, 2], [0, 1, 0], 2, 'natural'), (e) => e instanceof InterpError);
assert.throws(() => f.smoothingSplineLambda([0, 1, 2, 3], [0, 1, 0, 1], -1), (e) => e instanceof InterpError && e.code === 'invalid_input');
assert.throws(() => f.smoothingSplineLambda([0, 1], [0, 1], 1), (e) => e instanceof InterpError && e.code === 'too_few_points');
assert.equal(f.bsplineValue(t, [1, 2], 1, 0.5), 1.5);
assert.ok(checks > 300, `only ${checks} checks`);
console.log(`splines: ${checks} checks`);
