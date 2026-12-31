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
