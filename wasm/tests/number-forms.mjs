// Number-form coverage and conversion boundaries for the JavaScript package.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { coverage, examples } from './number-form-coverage.mjs';
import { load, InterpError } from '../js/interp.js';

const root = new URL('../../', import.meta.url);
const m = await load(await readFile(process.argv[2]));
const invalid = (error) => error instanceof InterpError && error.code === 'invalid_input';

test('Given rounded ratio forms, When passed 2^53 + 1, Then each rejects precision loss', () => {
  const big = 2n ** 53n + 1n;
  assert.throws(() => m.f64.checkGridRatio([0n, big], 2), invalid);
  assert.throws(() => m.f64.checkValuesRatio([big]), invalid);
  assert.throws(() => m.f64.findIntervalRatio([0n, 1n], big), invalid);
});

test('Given the shared list, When coverage runs, Then every form is bound or explained', async () => {
  const text = await readFile(new URL('docs/number-forms.tsv', root), 'utf8');
  const [header, ...lines] = text.trimEnd().split('\n');
  const keys = header.split('\t');
  const page = await readFile(new URL('wasm/js/README.md', root), 'utf8');
  for (const line of lines) {
    const row = Object.fromEntries(line.split('\t').map((v, i) => [keys[i], v]));
    for (const form of ['f32', 'ratio', 'integer']) {
      if (row[form] === '-') continue;
      const entry = coverage[`${row.module}.${row.function}.${form}`];
      assert.ok(entry, `${row.function} ${form}: no coverage`);
      if (entry.method) {
        const namespace = form === 'f32' ? m.f32 : m.f64;
        assert.equal(typeof namespace[entry.method], 'function', entry.method);
      } else {
        assert.ok(entry.reason && page.includes(entry.reason), `${row.function} ${form}: no page reason`);
        assert.ok(page.includes('`' + row.function + '`'), `${row.function}: not named on page`);
      }
    }
  }
});

test('Given exact inputs, When each example runs, Then ratios and integers agree with plain calls', () => {
  const x = [0n, 1n, 3n];
  for (const suffix of ['Ratio', 'I64']) {
    assert.equal(m.f64['checkGrid' + suffix](x, 2), m.f64.checkGrid([0, 1, 3], 2));
    assert.equal(m.f64['checkValues' + suffix]([20n, 18n, 21n]), m.f64.checkValues([20, 18, 21]));
    assert.equal(m.f64['findInterval' + suffix]([0n, 1n, 2n], 1n), m.f64.findInterval([0, 1, 2], 1));
  }
  assert.equal(m.f64.checkValuesRatio([20n, { num: 37n, den: 2n }, 21n]), undefined);
  assert.equal(m.f64.findIntervalRatio([0n, 1n, 2n], { num: 1n, den: 2n }), 0);
  assert.equal(m.f64.findIntervalRatio([0n, 1n, 2n], { num: -1n, den: -2n }), 0);
});

test('Given invalid exact inputs, When converted, Then zero denominators and out-of-range parts fail', () => {
  const malformed = [2n ** 63n, -(2n ** 63n) - 1n, 1, null, {},
    { num: 1n, den: 0n }, { num: 1n, den: 2n ** 63n },
    { num: -(2n ** 63n) - 1n, den: 1n }, { num: 1, den: 2n }];
  for (const value of malformed) {
    assert.throws(() => m.f64.checkGridRatio([0n, value], 2), invalid);
    assert.throws(() => m.f64.checkValuesRatio([value]), invalid);
    assert.throws(() => m.f64.findIntervalRatio([0n, 1n], value), invalid);
  }
  for (const suffix of ['Ratio', 'I64']) {
    assert.equal(m.f64.checkValuesRatio([-(2n ** 63n)]), undefined);
    assert.throws(() => m.f64['checkValues' + suffix]([2n ** 63n - 1n]), invalid);
    assert.throws(() => m.f64['checkValues' + suffix]([2n ** 53n + 1n]), invalid);
  }
  assert.throws(() => m.f64.checkValuesI64([{ num: 1n, den: 2n }]), invalid);
  assert.equal(m.f64.checkValuesRatio([{ num: 2n ** 53n + 1n, den: 3n }]), undefined);
  assert.equal(m.f64.checkValuesRatio([{ num: 0n, den: -1n }]), undefined);
  assert.equal(m.f64.findInterval([0, 1], 0.5), 0, 'failure does not poison the next call');
});

test('Given a value above f32 range, When using single precision, Then it fails', () => {
  assert.throws(() => m.f32.checkValues([Number.MAX_VALUE]), InterpError);
  assert.equal(m.f64.checkValues([Number.MAX_VALUE]), undefined);
});

// Inspect the converted arguments through the generated adapter to distinguish one rounding from two.
test('Given ratios near binary64 midpoints, When converted, Then rounding is once with ties to even', async () => {
  const { ratioForms } = await import('../js/number-forms.js');
  let converted;
  const probe = ratioForms({
    checkValues: (values) => { converted = values[0]; },
    checkGrid: () => {}, findInterval: () => 0,
  }, (reason) => { throw new Error(reason); });
  probe.checkValuesRatio([{ num: 2n ** 53n + 1n, den: 2n ** 53n }]);
  assert.equal(converted, 1);
  probe.checkValuesRatio([{ num: 2n ** 53n + 3n, den: 2n ** 53n }]);
  assert.equal(converted, 1 + 2 ** -51);
  probe.checkValuesRatio([{ num: 2n ** 53n + 1n, den: 2n ** 53n - 1n }]);
  assert.equal(converted, 1 + 2 ** -52);
  probe.checkValuesRatio([{ num: 1n, den: -(2n ** 63n) }]);
  assert.equal(converted, -(2 ** -63));
});

// Check all shared examples, including arrays and structures, through the existing f32 namespace.
test('Given each single precision form, When its shared example runs, Then it agrees with the plain function', () => {
  const rounded = (value) => {
    if (typeof value === 'number') return Math.fround(value);
    if (Array.isArray(value)) return value.map(rounded);
    return value;
  };
  const flatten = (value) => {
    if (typeof value === 'number') return [value];
    if (value === undefined || typeof value === 'boolean') return [];
    return Object.values(value).flatMap(flatten);
  };
  for (const [method, args] of Object.entries(examples)) {
    const actual = flatten(m.f32[method](...args));
    // GCV bounds depend on precision, so compare its native single precision ABI call.
    const expected = method === 'smoothingSplineGcv'
      ? Array.from(m.f32.call('smoothing_spline_gcv', [args[0].length, args[2].length, ...args[0], ...args[1], ...args[2]]))
      : flatten(m.f64[method](...args.map(rounded)));
    assert.equal(actual.length, expected.length, method);
    for (let i = 0; i < actual.length; i++) {
      assert.equal(actual[i], Math.fround(actual[i]), `${method}: single precision result`);
      const scale = Math.max(1, Math.abs(expected[i]));
      assert.ok(Math.abs(actual[i] - expected[i]) <= 64 * 2 ** -23 * scale,
        `${method}[${i}]: ${actual[i]} versus ${expected[i]}`);
    }
  }
  assert.equal(Object.keys(examples).length,
    Object.entries(coverage).filter(([key, entry]) => key.endsWith('.f32') && entry.method).length);
});
