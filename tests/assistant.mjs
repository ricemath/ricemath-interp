/** Assistant catalog criteria through the public Python package and checker. */
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const root = fileURLToPath(new URL('../', import.meta.url));
function python(args, extra = {}) {
  return spawnSync('python3', args, {
    cwd: root,
    encoding: 'utf8',
    timeout: 20000,
    env: { ...process.env, PYTHONPATH: `${root}python`, ...extra },
  });
}
test('missing public function and false example and failed search are detected', () => {
  const result = python(['tools/check_assistant.py', 'pyrmathinterp', '--self-test']);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /assistant: good, \d+ functions, \d+ questions/);
});
test('every plain question finds its function and every example gives its stored result', () => {
  const result = python(['tools/check_assistant.py', 'pyrmathinterp']);
  assert.equal(result.status, 0, result.stderr);
});
test('package resource equals the documentation catalog', () => {
  const result = python(['-c', 'from importlib.resources import files; import sys; sys.stdout.buffer.write(files("pyrmathinterp").joinpath("assistant.json").read_bytes())']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, readFileSync(`${root}docs/assistant/functions.json`, 'utf8'));
});
test('catalog groups cover the questions and records expose their documented fields', () => {
  const data = JSON.parse(readFileSync(`${root}docs/assistant/functions.json`, 'utf8'));
  const questions = readFileSync(`${root}docs/assistant/questions.tsv`, 'utf8').trim().split('\n');
  const entries = new Map(data.functions.map((entry) => [entry.function, entry]));
  const asked = new Set(questions.map((line) => entries.get(line.split('\t')[1]).group));
  assert.deepEqual([...asked].sort(), data.groups.map((group) => group.id).sort());
  assert.deepEqual(Object.keys(entries.get('bilinear').example.result), ['value', 'dx', 'dy']);
  assert.deepEqual(Object.keys(entries.get('rbf_fit').example.result), ['coefficients', 'condition']);
  assert.deepEqual(Object.keys(entries.get('smoothing_spline_lambda').example.result), ['fit', 'slopes', 'lam', 'edf', 'sse']);
  assert.ok(entries.get('derivative_at').forms.includes('derivative_at_u_f32'));
});
