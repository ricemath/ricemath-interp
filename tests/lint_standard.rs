//! Given the repository, the policy and isolated mutation checks must pass.
mod common;

/// Tells whether a tool of the repository checks can run here.
fn tool_available(tool: &str) -> bool {
    std::process::Command::new(tool)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok()
}

#[test]
fn given_repository_when_lint_self_test_runs_then_policy_and_mutations_pass() {
    if !tool_available("python3") {
        eprintln!("skipped: python3 is not installed");
        return;
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: ok,"));
}

const ORACLE_PROPERTIES: &str = r"
import ast
import inspect
import itertools
import pathlib
import sys
from fractions import Fraction as F

# Exercise exact and built-in float routes without optional oracle packages.
source = ast.parse(pathlib.Path(sys.argv[1]).read_text())
functions = [node for node in source.body if isinstance(node, ast.FunctionDef)]
future = ast.ImportFrom(module='__future__', names=[ast.alias(name='annotations')], level=0)
module = ast.fix_missing_locations(ast.Module(body=[future, *functions], type_ignores=[]))
ns = {'Fraction': F, 'pairwise': itertools.pairwise}
exec(compile(module, sys.argv[1], 'exec'), ns)

# Bind every oracle call in both source files to catch missed signature updates.
for name in ('tools/oracle/methods.py', 'tools/oracle/gen_fixtures.py'):
    for node in ast.walk(ast.parse(pathlib.Path(name).read_text())):
        if not isinstance(node, ast.Call):
            continue
        if isinstance(node.func, ast.Name) and name.endswith('methods.py'):
            callee = node.func.id
        elif (isinstance(node.func, ast.Attribute)
              and isinstance(node.func.value, ast.Name)
              and node.func.value.id == 'methods'):
            callee = node.func.attr
        else:
            continue
        if callee in ns:
            try:
                inspect.signature(ns[callee]).bind(
                    *[None for _ in node.args], **{kw.arg: None for kw in node.keywords})
            except TypeError as error:
                raise AssertionError(f'{name}:{node.lineno}: {callee}: {error}') from error

for count in (2, 3, 5):
    x = [F(i * i) for i in range(count)]
    for slope in (F(0), F(2), F(-3)):
        y = [slope * t + 1 for t in x]
        expected = [slope] * count
        assert ns['pchip'](x, y, F) == expected
        for modified in (False, True):
            assert ns['akima'](x, y, F, modified=modified) == expected
        for end in (('natural',), ('clamped', slope, slope), ('second', F(0), F(0)),
                    ('not_a_knot',)):
            assert ns['spline_exact'](x, y, end) == expected
            assert ns['spline_float'](x, y, end, F) == expected

x = [F(i) for i in range(5)]
y = [t**3 - 2*t + 1 for t in x]
d = [3*t*t - 2 for t in x]
curve = (x, y, d)
assert ns['spline_exact'](x, y, ('not_a_knot',)) == d
assert ns['spline_float'](x, y, ('not_a_knot',), F) == d
for t in (F(-1), F(0), F(1, 2), F(2), F(4), F(5)):
    i = ns['find_interval'](x, t)
    assert ns['hermite_local'](curve, i, t, T=F) == (t**3-2*t+1, 3*t*t-2, 6*t)
for a, b in ((F(0), F(4)), (F(1, 2), F(7, 2)), (F(-1), F(5)),
             (F(2), F(2)), (F(7, 2), F(1, 2)), (F(1, 4), F(3, 4))):
    expected = (b**4/4 - b*b + b) - (a**4/4 - a*a + a)
    assert ns['hermite_integral'](curve, a, b, T=F) == expected
    line = [2*t+1 for t in x]
    assert ns['linear_integral'](x, line, a, b, F) == b*b+b-(a*a+a)
for count in (3, 5):
    knots = x[:count]
    values = [F(1)] * count
    assert ns['periodic_exact'](knots, values) == [F(0)] * count
    assert ns['periodic_float'](knots, values, F) == [F(0)] * count

# Tensor products reproduce bilinear surfaces, including outside the grid.
y = [F(0), F(1), F(3)]
z = [a*b + 2*a - b for a in x for b in y]
def slopes(knots, values):
    return ns['spline_exact'](knots, values, ('not_a_knot',))
derivatives = ns['bicubic_slopes'](x, y, z, slopes, F)
for a, b in ((F(1, 2), F(2)), (F(-1), F(4)), (F(4), F(3))):
    expected = (a*b + 2*a - b, b+2, a-1)
    assert ns['bilinear'](x, y, z, a, b) == expected
    assert ns['bicubic_eval']((x, y), z, derivatives, point=(a, b), T=F) == expected
print('oracle properties and caller signatures: ok')
";

#[test]
fn given_oracle_inputs_when_methods_run_then_exact_properties_and_callers_hold() {
    if !tool_available("python3") {
        eprintln!("skipped: python3 is not installed");
        return;
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", ORACLE_PROPERTIES, "tools/oracle/methods.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
