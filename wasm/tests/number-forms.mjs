// Number-form coverage and conversion boundaries for the JavaScript package.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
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
  const coverage = JSON.parse(await readFile(new URL('wasm/tests/number-forms.json', root), 'utf8'));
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
