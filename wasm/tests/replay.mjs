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
// All 17 ABI names, in call-number order; coverage below checks every one, including the two grid helpers.
const FUNCTIONS = ['check_grid', 'check_values', 'find_interval', 'linear_eval', 'linear_integral', 'cubic_eval',
  'cubic_integral', 'cubic_spline_slopes', 'periodic_spline_slopes', 'pchip_slopes', 'akima_slopes', 'makima_slopes',
  'linear_values_sorted', 'cubic_values_sorted', 'bilinear', 'bicubic_slopes', 'bicubic'];
// The 9 grid names and then the 13 spline names that follow are replayed from the reference files by wasm/tests/splines.mjs.
const GRIDS = ['linear_nd', 'linear_nd_grad', 'linear3', 'nearest_nd', 'tricubic_slopes', 'tricubic', 'rbf_fit',
  'rbf_value', 'idw_value'];
const SPLINES = ['bspline_basis', 'bspline_basis_derivs', 'bspline_value', 'bspline_derivative', 'bspline_integral',
  'bspline_insert_knot', 'bspline_interpolate_knots', 'bspline_interpolate', 'bspline_interpolate_end',
  'bspline_least_squares', 'smoothing_spline_lambda', 'smoothing_spline_sse', 'smoothing_spline_gcv'];
const RATIONAL = ['floater_hormann_weights', 'barycentric_rational_eval', 'barycentric_rational_derivative', 'floater_hormann'];

// The 22 derivative and uncertainty names are replayed from the reference files by wasm/tests/derivs.mjs.
const AAA = ['aaa_work_len', 'aaa_fit', 'aaa_eval'];
const DERIVS = ['fd_weights', 'fd_weights_all_orders', 'fd_stencil_uniform', 'derivative_sampled', 'derivative_at',
  'derivative_sampled_u', 'derivative_at_u', 'noise_gain', 'influence_weights_linear', 'influence_weights_cubic',
  'linear_u', 'linear_u_cov', 'linear_u_xq', 'covariance_between_linear', 'cubic_u', 'cubic_u_cov', 'cubic_u_xq',
  'covariance_between_cubic', 'pchip_u', 'pchip_u_xq', 'akima_u', 'akima_u_xq'];
assert.deepEqual([...m.functionNames], [...FUNCTIONS, ...GRIDS, ...SPLINES, ...RATIONAL, ...DERIVS, ...AAA], 'function names');
// Every status and error kind with its name, read from the module's own name table.
const STATUS_NAMES = new Map([[0, 'ok'], [1, 'too_few_points'], [2, 'not_increasing'], [3, 'not_finite'],
  [4, 'length_mismatch'], [5, 'buffer_too_short'], [6, 'invalid_input'], [7, 'outside_grid'], [8, 'out_of_range'],
  [9, 'null_pointer'], [10, 'panic'], [11, 'unknown_error'], [100, 'bad_call']]);
const cString = (address) => {
  const bytes = new Uint8Array(m.exports.memory.buffer, address);
  return new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
};
for (const [status, name] of STATUS_NAMES) {
  assert.equal(cString(m.exports.rm_interp_wasm_status_name(status)), name, `status name ${status}`);
}
// Null and length probes (D5.16). The wasm ABI takes one packed argument array, so a null pointer
// cannot be expressed: null_pointer is unreachable. An empty array or mismatched lengths reach the
// module and must come back as an InterpError with the C kind name. A missing array argument fails in
// the JavaScript wrapper before the module is called (finding F3-W1 in docs/sverif/report.md): the
// probe records that it is a TypeError and that the module stays usable.
const probeFailures = [];
const probe = (label, kind, f) => {
  try { f(); probeFailures.push(`${label}: no error, want ${kind}`); }
  catch (e) {
    const got = e instanceof InterpError ? e.code : `${e?.constructor?.name}`;
    if (got !== kind) probeFailures.push(`${label}: ${got} (${e.message}), want ${kind}`);
  }
};
for (const type of ['f64', 'f32']) {
  const f = m[type], x = [0, 1, 2, 3, 4], y = [1, 2, 0, 2, 1], d = [0, 0, 0, 0, 0];
  const gx = [0, 1], gy = [0, 2], z = [2, 8, 1, 7], s = new Array(12).fill(0);
  const calls = {
    cubicSplineSlopes: (x, y) => f.cubicSplineSlopes(x, y),
    periodicSplineSlopes: (x, y) => f.periodicSplineSlopes(x, y),
    pchipSlopes: (x, y) => f.pchipSlopes(x, y),
    akimaSlopes: (x, y) => f.akimaSlopes(x, y),
    makimaSlopes: (x, y) => f.makimaSlopes(x, y),
    linearEval: (x, y) => f.linearEval(x, y, 0.5),
    linearIntegral: (x, y) => f.linearIntegral(x, y, 0.5, 1),
    cubicEval: (x, y, dd = d) => f.cubicEval(x, y, dd, 0.5),
    cubicIntegral: (x, y, dd = d) => f.cubicIntegral(x, y, dd, 0.5, 1),
    linearValuesSorted: (x, y) => f.linearValuesSorted(x, y, [0.5]),
    cubicValuesSorted: (x, y, dd = d) => f.cubicValuesSorted(x, y, dd, [0.5]),
  };
  for (const [name, call] of Object.entries(calls)) {
    probe(`${type} ${name} empty`, 'too_few_points', () => call([], [], []));
    probe(`${type} ${name} missing y`, 'TypeError', () => call(x, undefined));
    // The *ValuesSorted wrappers pack x, y (and d) and t with only n = x.length, so the module reads
    // the trailing values as t: a mismatched y length cannot be expressed and is not reported
    // (finding F3-W2 in docs/sverif/report.md). Only the other wrappers are probed for it.
    if (name.endsWith('ValuesSorted')) continue;
    probe(`${type} ${name} short y`, 'length_mismatch', () => call(x, y.slice(0, 4)));
    probe(`${type} ${name} long y`, 'length_mismatch', () => call(x, [...y, 1]));
  }
  for (const name of ['cubicEval', 'cubicIntegral', 'cubicValuesSorted']) {
    probe(`${type} ${name} empty slopes`, 'length_mismatch', () => calls[name](x, y, []));
    probe(`${type} ${name} missing slopes`, 'TypeError', () => calls[name](x, y, null));
  }
  assert.deepEqual(Array.from(f.linearValuesSorted(x, y, [])), [], `${type} empty t is valid`);
  probe(`${type} checkGrid empty`, 'too_few_points', () => f.checkGrid([], 2));
  probe(`${type} findInterval empty`, 'too_few_points', () => f.findInterval([], 0.5));
  probe(`${type} bilinear empty`, 'too_few_points', () => f.bilinear([], [], [], 0.5, 1));
  probe(`${type} bilinear short z`, 'length_mismatch', () => f.bilinear(gx, gy, z.slice(0, 3), 0.5, 1));
  probe(`${type} bicubicSlopes empty`, 'too_few_points', () => f.bicubicSlopes([], [], []));
  probe(`${type} bicubicSlopes short z`, 'length_mismatch', () => f.bicubicSlopes(gx, gy, z.slice(0, 3)));
  probe(`${type} bicubic empty slopes`, 'length_mismatch', () => f.bicubic(gx, gy, z, [], 0.5, 1));
  probe(`${type} bicubic short slopes`, 'length_mismatch', () => f.bicubic(gx, gy, z, s.slice(1), 0.5, 1));
  probe(`${type} bicubic missing z`, 'TypeError', () => f.bicubic(gx, gy, undefined, s, 0.5, 1));
  probe(`${type} raw call missing args`, 'TypeError', () => f.call('pchip_slopes', undefined));
  probe(`${type} raw call empty args`, 'bad_call', () => f.call('pchip_slopes', []));
  // The module stays usable after every failed call.
  assert.deepEqual(Array.from(f.pchipSlopes([0, 1, 2], [0, 1, 2])), [1, 1, 1], `${type} usable after probes`);
}
assert.deepEqual(probeFailures, [], 'null and length probes');
let count = 0, end, differences = 0, checks = 0;
const counts = { f64: 0, f32: 0 }, seen = { f64: new Set(), f32: new Set() };
const statuses = { f64: new Set(), f32: new Set() };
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
    statuses[type].add(Number(status));
    if (error) {
      assert.equal(error.code, STATUS_NAMES.get(Number(status)), 'status name');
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
assert.equal(m.functionNames.length, 46 + DERIVS.length);
for (const type of ['f64', 'f32']) {
  for (const name of FUNCTIONS) assert.ok(seen[type].has(name), `${type}: missing ${name}`);
  // Statuses 5 (buffer_too_short), 9, 10 and 11 cannot come from a well-formed call; their names are checked above.
  for (const status of [0, 1, 2, 3, 4, 6, 7, 8, 100]) {
    assert.ok(statuses[type].has(status), `${type}: no trace with status ${STATUS_NAMES.get(status)}`);
  }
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
