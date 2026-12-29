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

test('Given optional matplotlib present or absent, when generated, then bytes stay equal', () => {
  succeeds(run('-c', [String.raw`
import sys
from types import ModuleType, SimpleNamespace
sys.path.insert(0, "tools")
from gen_notebook import SOURCE, build
sys.modules["matplotlib"] = None
absent = build(SOURCE)
calls = []
matplotlib = ModuleType("matplotlib")
pyplot = ModuleType("matplotlib.pyplot")
axes = SimpleNamespace(
    plot=lambda *args: calls.append("plot"),
    set_xlabel=lambda label: None,
    set_ylabel=lambda label: None,
)
pyplot.subplots = lambda: (object(), axes)
pyplot.close = lambda figure: calls.append("close")
matplotlib.pyplot = pyplot
sys.modules["matplotlib"] = matplotlib
sys.modules["matplotlib.pyplot"] = pyplot
assert build(SOURCE) == absent
assert calls == ["plot", "close"]
`]));
});

test('Given printed text and a final expression, when run, then both outputs survive', () => {
  succeeds(run('-c', [String.raw`
import sys
sys.path.insert(0, "tools")
from gen_notebook import execute, parse
namespace = {}
outputs = execute('%pip install ignored\nx = 6\nprint("hello")\nx * 7\n', namespace, 1, "sample")
assert outputs[0]["text"] == ["hello\n"]
assert outputs[1]["data"]["text/plain"] == ["42"]
assert execute("x = x + 1\nNone\n", namespace, 2, "next") == []
assert namespace["x"] == 7
try:
    parse("\x60\x60\x60python\nx = 1\n")
except ValueError:
    pass
else:
    raise AssertionError("unclosed fence accepted")
`]));
});

test('Given output numbers, when compared, then relative tolerance and wording are enforced', () => {
  succeeds(run('-c', [String.raw`
import sys
sys.path.insert(0, "tools")
from check_notebook import compare_text
compare_text("value: 1 m", "value: 1.0000000000005 m")
compare_text("value: 1e-20 m", "value: 1.0000000000005e-20 m")
for stored, actual in (
    ("1", "1.000000000002"),
    ("0", "1e-300"),
    ("1 m", "1 s"),
    ("1 2", "1"),
):
    try:
        compare_text(stored, actual)
    except ValueError:
        pass
    else:
        raise AssertionError((stored, actual))
`]));
});

test('Given missing or image outputs, when checked, then failure names its cell', () => {
  for (const image of [false, true]) {
    const notebook = JSON.parse(readFileSync('notebooks/first_steps.ipynb', 'utf8'));
    const cell = notebook.cells.find((item) => item.outputs?.[0]?.data);
    if (image) cell.outputs[0].data['image/png'] = ['unexpected'];
    else cell.outputs = [];
    const path = join(mkdtempSync(join(tmpdir(), 'interp-notebook-')), 'changed.ipynb');
    writeFileSync(path, JSON.stringify(notebook));
    const result = run('tools/check_notebook.py', ['--notebook', path]);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, new RegExp(`cell ${cell.id}`));
  }
});
