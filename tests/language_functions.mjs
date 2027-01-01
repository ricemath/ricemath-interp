/** Regression checks for the C names and language parity checker. */
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

function python(source) {
  const result = spawnSync('python3', ['-I', '-c', `
import importlib.util
from pathlib import Path
import tempfile
spec = importlib.util.spec_from_file_location('coverage', 'tools/check_language_functions.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
${source}`], { encoding: 'utf8' });
  assert.equal(result.status, 0, result.stderr || result.stdout);
}

test('self-test names a removed function and its language', () => {
  python(`
all_names = ['linear_value', 'cubic_value_f32']
have = {'go': {'linearvalue'}, 'java': {'cubicvaluefloat32'}}
assert m.self_test(all_names, have) == []
for language, there in have.items():
    name = next(n for n in all_names if m.spellings(n) & there)
    errors = m.check(m.absent(all_names, {language: there - m.spellings(name)}), [], set())
    assert f'{language}: {name} is absent' in errors, errors
`);
});

test('a completed gap fails until --write removes it and cannot be added again', () => {
  python(`
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / 'language_gaps'
    lost = {('go', 'linear_value'), ('java', 'cubic_value'), ('java', 'linear_value')}
    m.write_gaps(path, lost, [])
    assert sorted(p.name for p in path.iterdir()) == ['go.txt', 'java.txt']
    assert m.read_gaps(path) == lost
    assert (path / 'java.txt').read_text().startswith(m.HEAD)
    remaining = {('java', 'cubic_value'), ('java', 'linear_value')}
    assert m.check(remaining, [], m.read_gaps(path)) == ['go: linear_value is there: run --write']
    java = (path / 'java.txt').read_bytes()
    m.write_gaps(path, remaining, [])
    assert sorted(p.name for p in path.iterdir()) == ['java.txt']
    assert (path / 'java.txt').read_bytes() == java
    assert m.check(remaining, [], m.read_gaps(path)) == []
    m.write_gaps(path, lost, [])
    assert m.read_gaps(path) == remaining
    assert m.check(lost, [], m.read_gaps(path)) == ['go: linear_value is absent']
`);
});

test('a wrong file name and an old list file are errors', () => {
  python(`
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / 'language_gaps'
    path.mkdir()
    (path / 'klingon.txt').write_text('x\\n')
    try:
        m.read_gaps(path)
        raise AssertionError('no error')
    except SystemExit as e:
        assert 'klingon.txt' in str(e) and '--write' in str(e)
    (path / 'klingon.txt').unlink()
    (Path(folder) / 'language_gaps.txt').write_text('a: go\\n')
    try:
        m.read_gaps(path)
        raise AssertionError('no error')
    except SystemExit as e:
        assert 'language_gaps.txt' in str(e) and 'git rm' in str(e) and '--write' in str(e)
`);
});

test('two branches that finish one function in two languages merge without a conflict', (t) => {
  if (spawnSync('git', ['--version']).status !== 0) { t.skip('no git'); return; }
  python(`
import subprocess
def git(*a):
    subprocess.run(['git', '-c', 'user.name=t', '-c', 'user.email=t@example.invalid', *a],
                   cwd=root, check=True, capture_output=True)
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    path = root / 'language_gaps'
    m.write_gaps(path, {('go', 'f'), ('java', 'f'), ('go', 'g')}, [])
    git('init', '-q')
    git('add', '-A')
    git('commit', '-q', '-m', 'base')
    base = subprocess.run(['git', 'branch', '--show-current'], cwd=root, capture_output=True, text=True).stdout.strip()
    git('checkout', '-q', '-b', 'a')
    m.write_gaps(path, {('java', 'f'), ('go', 'g')}, [])
    git('commit', '-q', '-am', 'go f')
    git('checkout', '-q', base)
    git('checkout', '-q', '-b', 'b')
    m.write_gaps(path, {('go', 'f'), ('go', 'g')}, [])
    git('commit', '-q', '-am', 'java f')
    git('merge', '-q', 'a')
    assert m.read_gaps(path) == {('go', 'g')}
`);
});

test('exceptions reject deferred work and obsolete reasons', () => {
  python(`
lost = {('go', 'linear_value_f32')}
assert m.check(lost, [('go', '*_f32', 'the name is LinearValueFloat32')], set()) == []
assert any('this is no reason' in e for e in m.check(lost, [('go', '*', 'later')], set()))
assert any('not necessary' in e for e in m.check(set(), [('go', '*', 'the name is Value')], set()))
`);
});

test('exports report header omissions and undeclared public symbols in both directions', () => {
  python(`
import subprocess
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    headers = root / 'capi' / 'include'
    headers.mkdir(parents=True)
    header = headers / 'ricemath_interp.h'
    source = root / 'sample.c'
    library = root / 'sample.so'
    source.write_text('int rm_interp_linear_eval(void) { return 0; }\\n')
    subprocess.run(['cc', '-shared', '-fPIC', str(source), '-o', str(library)], check=True)
    header.write_text('int rm_interp_linear_eval(void);\\n')
    assert m.exports(root, str(library)) == []
    header.write_text('int rm_interp_cubic_eval(void);\\n')
    assert m.exports(root, str(library)) == [
        'rm_interp_cubic_eval is in the header and not in the library',
        'rm_interp_linear_eval is in the library and not in the header',
    ]
    assert m.exports(root, str(root / 'absent.so'))[0].startswith('nm failed')
`);
});

test('headers ignore comments and helpers; language scans ignore tests and build output', () => {
  python(`
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    headers = root / 'capi' / 'include'
    headers.mkdir(parents=True)
    (headers / 'ricemath_interp.h').write_text('''
/* int rm_interp_fake(void); */
// int rm_interp_another_fake(void);
#define ignored rm_interp_macro()
int rm_interp_linear_eval(void);
int rm_interp_cubic_eval_f32(void);
const char *rm_interp_status_name(int status);
''')
    assert m.c_names(root) == {'rm_interp_linear_eval', 'rm_interp_cubic_eval_f32', 'rm_interp_status_name'}
    assert m.functions(root) == ['cubic_eval_f32', 'linear_eval']
    go = root / 'go'
    go.mkdir()
    (go / 'api.go').write_text('func LinearEval() {}')
    (go / 'api_test.go').write_text('CubicEvalF32')
    (go / 'build').mkdir()
    (go / 'build' / 'generated.go').write_text('CubicEvalFloat32')
    assert m.absent(m.functions(root), {'go': m.names(root, 'go')}) == {('go', 'cubic_eval_f32')}
    assert 'valuefloat32uncertain' in m.spellings('value_f32_u')
`);
});

test('the last nine language gaps have explicit reasons and stay closed', () => {
  python(`
items = {
    'ada': ('linear_eval', 'linear_integral'),
    'csharp': ('bspline_work_len', 'rbf_tail_len', 'smoothing_spline_work_len'),
    'excel-xll': ('rbf_tail_len', 'version'),
    'perl': ('rbf_tail_len',),
    'r': ('rbf_tail_len',),
}
rows = m.exceptions(m.ROOT)
gaps = m.read_gaps(m.ROOT / m.GAPS)
all_names = m.functions(m.ROOT)
have = {x: m.names(m.ROOT, x) for x in items}
lost = m.absent(all_names, have)
for language, functions in items.items():
    for name in functions:
        matches = [r for r in rows if r[:2] == (language, name)]
        assert len(matches) == 1, (language, name, matches)
        assert not m.BAD_REASON.search(matches[0][2]), matches[0]
        assert (language, name) not in gaps, (language, name)
        assert (language, name) in lost, (language, name)
        without = [r for r in rows if r[:2] != (language, name)]
        assert f'{language}: {name} is absent' in m.check(lost, without, gaps)
assert m.check(lost, [r for r in rows if r[0] in items], gaps & lost) == []
`);
});

test('f32 namespace requires both the single precision factory and dispatch', () => {
  python(`
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    path = root / 'wasm' / 'js' / 'interp.js'
    path.parent.mkdir(parents=True)
    source = '''
    f32: functions(e, functionNames, text, true),
    const status = single ? e.rm_interp_wasm_call_f32(number, code) : e.rm_interp_wasm_call(number, code);
    linearEval(x, y, t) { return call("linear_eval", [x, y, t]); },
'''
    path.write_text(source)
    assert 'linearevalf32' in m.names(root, 'wasm')
    for changed in (
        source.replace('text, true', 'text, false'),
        source.replace('e.rm_interp_wasm_call_f32', 'e.double_dispatch'),
        source.replace('    linearEval(', '    otherMethod('),
    ):
        path.write_text(changed)
        assert 'linearevalf32' not in m.names(root, 'wasm')
`);
});
