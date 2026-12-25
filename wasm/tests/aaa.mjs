// Replay tests/aaa_data/aaa.tsv with the tolerance of the Rust test, and test invalid input.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, InterpError, STATUS } from '../js/interp.js';

const m = await load(await readFile(process.argv[2]));
const f = m.f64;
const list = (s) => s.split(';').map(Number);
const bounds = { rational33: 1e-12, exp: 1e-14 };
let rows = 0;
const text = await readFile(new URL('../../tests/aaa_data/aaa.tsv', import.meta.url), 'utf8');
for (const line of text.split('\n')) {
  if (line === '' || line.startsWith('#')) continue;
  const c = line.split('\t');
  const [z, fv, q, e] = [list(c[3]), list(c[4]), list(c[5]), list(c[6])];
  const fit = f.aaaFit(z, fv, Number(c[1]), Number(c[2]));
  assert.equal(fit.length % 3, 0);
  const bound = bounds[c[0]] ?? 1e-8;
  q.forEach((x, i) => {
    const v = f.aaaEval(fit, x);
    assert.ok(Math.abs(v - e[i]) / Math.max(1, Math.abs(e[i])) < bound, `${c[0]} at ${x}: ${v} ${e[i]}`);
  });
  rows++;
}
assert.ok(rows >= 3);
assert.equal(f.aaaWorkLen(10, 3), 10 + 30 + 18 + 3);
assert.equal(f.aaaEval([1, 5, 1], 3), 5);
// The example of docs/wasm.md.
const ez = [0, 1, 2, 3, 4, 5];
const ef = ez.map((v) => 1 / (v + 1));
assert.equal(f.aaaEval(f.aaaFit(ez, ef, 1e-12, 5), 2.5).toFixed(6), '0.285714');
const fails = (status, call) => assert.throws(call, (e) => e instanceof InterpError && e.status === status, `status ${status}`);
fails(STATUS.INVALID_INPUT, () => f.aaaFit([0, 1, 1], [0, 1, 2], 1e-8, 2));
fails(STATUS.INVALID_INPUT, () => f.aaaFit([0, 1, 2], [0, 1, 2], 1e-8, 61));
fails(STATUS.TOO_FEW_POINTS, () => f.aaaFit([0], [0], 1e-8, 1));
fails(STATUS.INVALID_INPUT, () => f.aaaEval([1, 5], 3));
assert.equal(f.aaaEval([1, 5, 1], 3), 5);
console.log(`wasm aaa: ${rows} reference rows passed`);
