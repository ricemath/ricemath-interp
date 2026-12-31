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
    path = Path(folder) / 'gaps.txt'
    lost = {('go', 'linear_value'), ('java', 'cubic_value')}
    m.write_gaps(path, lost, [])
    assert m.read_gaps(path) == lost
    remaining = {('java', 'cubic_value')}
    assert m.check(remaining, [], m.read_gaps(path)) == ['go: linear_value is there: run --write']
    m.write_gaps(path, remaining, [])
    assert m.check(remaining, [], m.read_gaps(path)) == []
    m.write_gaps(path, lost, [])
    assert m.read_gaps(path) == remaining
    assert m.check(lost, [], m.read_gaps(path)) == ['go: linear_value is absent']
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
