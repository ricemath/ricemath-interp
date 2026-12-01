// Replay native ABI traces and prove that every returned number has identical bits.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { load, InterpError } from '../js/interp.js';

const module = await WebAssembly.compile(await readFile(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
const m = await load(module);
const storage = new DataView(new ArrayBuffer(8));
const bits = (x) => {
  storage.setFloat64(0, x);
  return storage.getBigUint64(0).toString(16).padStart(16, '0');
};
const number = (s) => {
  assert.match(s, /^[0-9a-f]{16}$/);
  storage.setBigUint64(0, BigInt(`0x${s}`));
  return storage.getFloat64(0);
};
const decode = (s) => s === '-' ? [] : s.split(',').map(number);
let count = 0, end, differences = 0, checks = 0;
const counts = { f64: 0, f32: 0 }, seen = { f64: new Set(), f32: new Set() };
for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
  assert.equal(end, undefined, 'END must be the last line');
  if (/^END \d+$/.test(line)) { end = Number(line.slice(4)); continue; }
  const fields = line.split('\t');
  assert.equal(fields.length, 10, 'trace columns');
  const [tag, type, file, caseName, name, code, args, status, results, input] = fields;
  assert.equal(tag, 'C');
  assert.ok(Object.hasOwn(counts, type), 'precision');
  assert.ok(m.functionNames.includes(name), 'function name');
  count++; counts[type]++; seen[type].add(name);
  try {
    let output, error;
    try { output = m[type].call(name, decode(args), Number(code)); }
    catch (e) { if (!(e instanceof InterpError)) throw e; error = e; }
    assert.equal(error?.status ?? 0, Number(status), 'status');
    if (error) {
      assert.equal(results, '-', 'error results');
      assert.equal(error.input, input === '-' ? '' : input, 'error input');
    } else {
      const expected = results === '-' ? [] : results.split(',');
      for (const hex of expected) assert.match(hex, /^[0-9a-f]{16}$/);
      assert.equal(output.length, expected.length, 'result count');
      assert.deepEqual(Array.from(output, bits), expected, 'result bits');
    }
  } catch (e) {
    if (++differences <= 20) console.error(`${type} ${file} ${caseName} ${name}: ${e.message}`);
  }
}
assert.equal(count, end, 'C count must match END');
assert.equal(m.functionNames.length, 17);
for (const type of ['f64', 'f32']) for (const name of m.functionNames.slice(2)) {
  assert.ok(seen[type].has(name), `${type}: missing ${name}`);
}
if (differences) { console.error(`${differences} replay differences`); process.exit(1); }
const equal = (a, b) => { assert.deepEqual(a, b); checks++; };
equal(m.f64.bilinear([0, 1], [0, 2], [2, 8, 1, 7], 0.5, 1), { value: 4.5, dx: -1, dy: 3 });
equal(Array.from(m.f64.pchipSlopes([0, 1, 2], [0, 1, 2])), [1, 1, 1]);
for (const type of ['f64', 'f32']) {
  const f = m[type], x = [0, 1, 3], y = [1, 3, 2], n = x.length;
  const d = f.cubicSplineSlopes(x, y, { kind: 'clamped', left: 0.5, right: -1 });
  equal(d, f.call('cubic_spline_slopes', [0.5, -1, n, ...x, ...y], 2));
  equal(Object.values(f.cubicEval(x, y, d, 0.5)), Array.from(f.call('cubic_eval', [0.5, n, ...x, ...y, ...d])));
  equal(f.cubicIntegral(x, y, d, 0.25, 2), f.call('cubic_integral', [0.25, 2, n, ...x, ...y, ...d])[0]);
  equal(f.linearValuesSorted(x, y, [0.5, 2]), f.call('linear_values_sorted', [n, ...x, ...y, 0.5, 2]));
  const gy = [0, 2], z = [2, 8, 1, 7, 3, 9], slopes = f.bicubicSlopes(x, gy, z);
  equal(Object.values(f.bicubic(x, gy, z, slopes, 0.5, 1)),
    Array.from(f.call('bicubic', [0.5, 1, n, gy.length, ...x, ...gy, ...z, ...slopes])));
}
assert.throws(() => m.f64.linearEval([0, 1, 3], [1, 3, 2], 4), e => e instanceof InterpError && e.status === 7); checks++;
assert.throws(() => m.f64.linearEval([0, 1], [1, 3], 0.5, 'middle'), e => e instanceof InterpError && e.status === 100); checks++;
const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]);
console.log(`wasm replay: ${count} calls with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
