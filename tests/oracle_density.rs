//! Oracle density sampling and output protection, checked without optional numerical packages.
mod common;

use std::process::Command;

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
fn density_sampling_and_output_policy() {
    if !tool_available("python3") {
        eprintln!("skipped: python3 is not installed");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-c", DENSITY_CHECKS])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 must run the standard-library oracle checks");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

const DENSITY_CHECKS: &str = r"
from __future__ import annotations
import argparse
import ast
import contextlib
import io
from fractions import Fraction
from itertools import pairwise
from pathlib import Path

root = Path.cwd()
source = root / 'tools/oracle/gen_fixtures.py'
names = {'densify', 'integral_samples', 'slope_cases', 'queries',
         'output_directory', 'grid_error', 'values_error', 'fr', '_TwoDCase', 'stencil_values'}
tree = ast.parse(source.read_text())
selected = [n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))
            and n.name in names]
ns = dict(globals(), FIX=root / 'tests/fixtures', pathlib=__import__('pathlib'),
          math=__import__('math'))
exec(compile(ast.Module(body=selected, type_ignores=[]), str(source), 'exec'), ns)

# Given base samples, when density increases, then originals and intermediate points remain.
points = [(Fraction(-5),), (Fraction(7),), (Fraction(19),)]
assert ns['densify'](points, 1) == points
for density in (2, 3, 10):
    dense = ns['densify'](points, density)
    assert len(dense) == (len(points) - 1) * density + 1
    assert set(points) <= set(dense)
    assert len(set(dense)) == len(dense)
    assert all(points[0][0] <= p[0] <= points[-1][0] for p in dense)

# Given query and integral families, when refined, then their original rows remain.
x = [-5.0, -2.0, 7.0, 19.0]
base, outside = ns['queries'](x)
dense, dense_outside = ns['queries'](x, 10)
assert dense[:len(base)] == base
assert dense_outside[:len(outside)] == outside
assert len(dense) >= 5 * len(base)
pairs = [(Fraction(-5), Fraction(19)), (Fraction(19), Fraction(-5))]
assert ns['integral_samples'](pairs, 1) == pairs
dense_pairs = ns['integral_samples'](pairs, 10)
assert len(dense_pairs) == 10 * len(pairs)
assert dense_pairs[:len(pairs)] == pairs
assert all(a != b for a, b in dense_pairs)

# Given slope stencils, when refined, then original knots remain in every new case.
c = dict(case='sample', x=x, y=[-3., 2., -1., 4.], d=None, clamp=None, second=None)
assert ns['slope_cases'](c, 1) == [c]
stencils = ns['slope_cases'](c, 10)
assert len(stencils) == 10
assert stencils[0] == c
assert len({tuple(s['x']) for s in stencils}) == 10
for stencil in stencils:
    assert all(a < b for a, b in pairwise(stencil['x']))
    assert len(stencil['x']) == len(stencil['y'])
    assert set(x) <= set(stencil['x'])
    assert stencil['x'][0] == x[0] and stencil['x'][-1] == x[-1]
bad = dict(c, x=[0., 0.])
assert ns['slope_cases'](bad, 10) == [bad]

# Given 2-D outside queries, when refined, then they remain outside both-axis bounds.
case = ns['_TwoDCase']('f64', None, 'bilinear', {}, 10)
case.X = [Fraction(-5), Fraction(7)]
case.Y = [Fraction(-2), Fraction(19)]
pts = [(Fraction(-6), Fraction(3)), (Fraction(7), Fraction(20))]
dense_pts, errors = case._sample_points(pts, pts)
assert set(pts) <= set(dense_pts)
assert len(errors) == 10 * len(pts)
assert all(a < -5 or a > 7 or b < -2 or b > 19 for a, b in errors)

# Given invalid CLI values or protected paths, then validation exits before writing.
parser = argparse.ArgumentParser()
validate = ns['output_directory']
assert validate(parser, 1, None) == root / 'tests/fixtures'
assert validate(parser, 10, root / 'target/oracle-dense') == root / 'target/oracle-dense'
for density, path in [(0, None), (-1, None), (10, None),
                      (10, root / 'tests/fixtures'),
                      (10, root / 'tests/fixtures/nested'), (10, root / 'tests')]:
    with contextlib.redirect_stderr(io.StringIO()):
        try:
            validate(parser, density, path)
        except SystemExit as error:
            assert error.code == 2
        else:
            raise AssertionError((density, path))
print('density sampling and output policy passed')
";

#[test]
fn default_fixtures_still_replay_all_families() {
    use ricemath_interp::bilinear::bilinear;
    use ricemath_interp::pchip::pchip_slopes;
    use ricemath_interp::{Linear, PiecewiseCubic};

    let slopes = common::replay_slopes::<f64, _>("pchip", |c| {
        let mut d = vec![0.0; c.x.len()];
        pchip_slopes(&c.x, &c.y, &mut d)?;
        Ok(d)
    });
    let points = common::replay_points::<f64, _>("hermite", |c| {
        PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.eval(c.t)
    });
    let integrals = common::replay_integrals::<f64, _>("linear", |c| {
        Linear::new(&c.x, &c.y, c.ext)?.integral(c.a, c.b)
    });
    let grid =
        common::replay_grid2d::<f64, _>("bilinear", |c| bilinear(&c.x, &c.y, &c.z, c.p, c.ext));
    assert!([slopes, points, integrals, grid].iter().all(|r| r.rows > 0));
}
