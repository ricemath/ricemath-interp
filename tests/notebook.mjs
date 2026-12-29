// Notebook regression tests run with the gate's Python package and C library.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const python = process.env.NOTEBOOK_PYTHON || 'python3';
function run(script, args = []) {
  return spawnSync(python, [script, ...args], { encoding: 'utf8', timeout: 20000 });
}
function succeeds(result) {
  assert.equal(result.status, 0, result.stderr || result.error?.message);
}

test('Given Markdown, when generated twice, then bytes match the stored notebook', () => {
  const dir = mkdtempSync(join(tmpdir(), 'interp-notebook-'));
  const first = join(dir, 'first.ipynb');
  const second = join(dir, 'second.ipynb');
  succeeds(run('tools/gen_notebook.py', ['--output', first]));
  succeeds(run('tools/gen_notebook.py', ['--output', second]));
  assert.deepEqual(readFileSync(first), readFileSync(second));
  assert.deepEqual(readFileSync(first), readFileSync('notebooks/first_steps.ipynb'));
});

test('Given the notebook, when checked, then stored outputs and guide results agree', () => {
  const result = run('tools/check_notebook.py');
  succeeds(result);
  assert.match(result.stdout, /10 guide values/);
});

test('Given a changed stored number, when checked, then failure names its cell', () => {
  const notebook = JSON.parse(readFileSync('notebooks/first_steps.ipynb', 'utf8'));
  const cell = notebook.cells.find((item) => item.source.join('').includes('spline_value ='));
  cell.outputs[0].data['text/plain'] = ['999.0'];
  const path = join(mkdtempSync(join(tmpdir(), 'interp-notebook-')), 'changed.ipynb');
  writeFileSync(path, JSON.stringify(notebook));
  const result = run('tools/check_notebook.py', ['--notebook', path]);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, new RegExp(`cell ${cell.id}`));
});
