// Replay the common reference files of grids in 3 and more dimensions and of scattered points
// through the WebAssembly module, with the tolerances of the Rust tests, and test invalid input.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, InterpError } from '../js/interp.js';

const m = await load(await readFile(process.argv[2]));
const f = m.f64;
const rows = async (name) => (await readFile(new URL(`../../tests/${name}`, import.meta.url), 'utf8'))
  .split('\n').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'));
const list = (s) => s.split(';').map(Number);
const maxAbs = (z) => Math.max(...z.map(Math.abs));
const KERNELS = { thin_plate: 'thinPlate', cubic: 'cubic', gaussian: 'gaussian', multiquadric: 'multiquadric' };
const counts = {};
for (const [kind, axesText, zText, pText, wantText] of await rows('ndgrid_data/ndgrid.tsv')) {
  const axes = axesText.split('|').map(list), z = list(zText), p = list(pText), want = list(wantText);
  const tol = 1 + 16 * maxAbs(z);
  counts[kind] = (counts[kind] ?? 0) + 1;
  if (kind === 'linear') {
    const r = f.linearNdGrad(axes, z, p);
    assert.ok(Math.abs(r.value - want[0]) <= 1e-13 * tol, `linear value ${r.value} want ${want[0]}`);
    r.grad.forEach((g, k) => assert.ok(Math.abs(g - want[1 + k]) <= 8e-13 * tol, 'linear gradient'));
    assert.equal(f.linearNd(axes, z, p), r.value);
    if (axes.length === 3) {
      const t = f.linear3(axes[0], axes[1], axes[2], z, p);
      assert.deepEqual([t.value, t.dx, t.dy, t.dw], [r.value, ...r.grad]);
    }
  } else if (kind === 'nearest') {
    assert.equal(f.nearestNd(axes, z, p), want[0]);
  } else {
    const slopes = f.tricubicSlopes(axes[0], axes[1], axes[2], z);
    const t = f.tricubic(axes[0], axes[1], axes[2], z, slopes, p);
    [t.value, t.dx, t.dy, t.dw].forEach((v, k) => assert.ok(Math.abs(v - want[k]) <= 1e-11 * tol, 'tricubic'));
  }
}
assert.ok(counts.linear >= 10 && counts.nearest >= 10 && counts.cubic3 === 4, JSON.stringify(counts));
let rbf = 0, idw = 0;
for (const [kind, kernel, dimText, shapeText, extra, ptsText, yText, qText, wantText] of await rows('scattered_data/scattered.tsv')) {
  const dim = Number(dimText), pts = ptsText.split('|').flatMap(list), y = list(yText), q = list(qText), want = Number(wantText);
  if (kind === 'rbf') {
    const shape = Number(shapeText);
    const fit = f.rbfFit(KERNELS[kernel], dim, pts, y, shape, Number(extra));
    const tol = fit.condition > 1e10 ? 1e-6 : 1e-8;
    const v = f.rbfValue(KERNELS[kernel], dim, pts, fit.coef, q, shape);
    assert.ok(Math.abs(v - want) / (1 + Math.abs(want)) < tol, `rbf ${kernel} ${v} want ${want}`);
    rbf++;
  } else {
    const v = f.idwValue(dim, pts, y, q, Number(extra));
    assert.ok(Math.abs(v - want) <= 1e-13 * (1 + Math.abs(want)), `idw ${v} want ${want}`);
    idw++;
  }
}
assert.deepEqual([rbf, idw], [72, 27]);
// Invalid input: each failure is an InterpError with the status of the core error.
const a = [0, 1], z8 = [0, 3, 2, 5, 1, 4, 3, 6];
const fails = (call, status) => assert.throws(call, (e) => e instanceof InterpError && e.status === status);
fails(() => f.linearNd([a, a, a], z8, [0.5, NaN, 0.5]), 6);
fails(() => f.linearNd([a, a, a], z8.slice(0, 7), [0.5, 0.5, 0.5]), 4);
fails(() => f.linearNd([a, a, a], z8, [2, 0.5, 0.5]), 7);
fails(() => f.linearNd([], z8, []), 6);
fails(() => f.linearNd([a, a, a], z8, [0.5, 0.5, 0.5], 'middle'), 100);
fails(() => f.tricubicSlopes(a, a, a, z8.slice(0, 7)), 4);
fails(() => f.rbfFit('thinPlate', 2, [0, 0, 1, 0, 0, 1, 0, 0], [1, 2, 3, 4]), 11);
fails(() => f.rbfFit('thinPlate', 4, [0, 0, 1, 0], [1, 2]), 6);
fails(() => f.idwValue(1, [0, 1], [10, 20], [0.5], 0), 6);
assert.deepEqual([f.linear3(a, a, a, z8, [2, 0.5, 0.5], 'edge')].map((r) => [r.value, r.dx, r.dy, r.dw])[0], [3.5, 0, 2, 3]);
assert.equal(f.idwValue(1, [0, 1], [10, 20], [0.5], 2), 15);
assert.equal(m.f32.linearNd([a, a, a], z8, [0.5, 0.5, 0.5]), 3);
console.log(`wasm grids: ${counts.linear + counts.nearest + counts.cubic3} grid rows, ${rbf + idw} scattered rows, 9 invalid inputs`);
