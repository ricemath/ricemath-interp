"""Replay tests/bspline_data and tests/smoothing_data through the Python package; invalid inputs."""

from __future__ import annotations

from pathlib import Path

import pyrmathinterp as rm
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests"
EPS = 2.220446049250313e-16


def _list(s: str) -> list[float]:
    return [float(v) for v in s.split(";")] if s else []


def _rows(path: str, kind: str) -> list[list[str]]:
    lines = (DATA / path).read_text().splitlines()
    return [ln.split("\t") for ln in lines if not ln.startswith("#") and ln.split("\t")[0] == kind]


def _near(got: float, want: float, scale: float, k_eps: float) -> bool:
    return abs(got - want) <= k_eps * EPS * max(scale, 1.0)


def test_value_rows() -> None:
    """Check value rows."""
    for r in _rows("bspline_data/bspline.tsv", "value"):
        k, t, c, x, order, want = (
            int(r[1]),
            _list(r[2]),
            _list(r[3]),
            float(r[4]),
            int(r[5]),
            float(r[6]),
        )
        scale = max(map(abs, c), default=0.0) * 16**order
        got = rm.bspline_derivative(t, c, k, x, order, rm.Extrapolate.ERROR)
        assert _near(got, want, scale, 256)


def test_integral_rows() -> None:
    """Check integral rows."""
    for r in _rows("bspline_data/bspline.tsv", "integral"):
        k, t, c, ab, want = (
            int(r[1]),
            _list(r[2]),
            _list(r[3]),
            _list(r[4]),
            float(r[6]),
        )
        scale = max(map(abs, c), default=0.0)
        assert _near(rm.bspline_integral(t, c, k, ab[0], ab[1]), want, scale, 256)


def test_smoothing_rows() -> None:
    """Check smoothing rows."""
    for r in _rows("smoothing_data/smoothing.tsv", "lam"):
        x, y, w, lam = _list(r[2]), _list(r[3]), _list(r[4]), float(r[5])
        f = rm.smoothing_spline_lambda(x, y, lam, w or None)
        scale = max(map(abs, y))
        assert all(_near(g, v, scale, 4096) for g, v in zip(f.fit, _list(r[6]), strict=True))
        assert _near(f.edf, float(r[7]), len(x), 4096)
        assert f.sse >= 0.0


def test_interpolate_and_page_example() -> None:
    """Check interpolate and page example."""
    px, py = [0.0, 1.0, 2.0, 3.0, 4.0], [1.0, 3.0, 2.0, 5.0, 4.0]
    t, c = rm.bspline_interpolate(px, py, 3)
    assert all(abs(rm.bspline_value(t, c, 3, a) - b) < 1e-12 for a, b in zip(px, py, strict=True))
    assert rm.bspline_value([0.0, 0.0, 1.0, 1.0], [0.0, 1.0], 1, 0.25) == 0.25
    assert rm.bspline_value_f32([0.0, 0.0, 1.0, 1.0], [0.0, 1.0], 1, 0.25) == 0.25
    assert len(rm.smoothing_spline_gcv(px, py).fit) == 5


def test_invalid_inputs() -> None:
    """Check invalid inputs."""
    knots = [0.0, 0.0, 1.0, 1.0]
    with pytest.raises(rm.OutsideGridError):
        rm.bspline_value(knots, [0.0, 1.0], 1, 5.0)
    with pytest.raises(rm.InvalidInputError):
        rm.bspline_value(knots, [0.0, 1.0], 9, 0.5)
    with pytest.raises(rm.InvalidInputError):
        rm.smoothing_spline_lambda([0.0, 1.0, 2.0], [1.0, 2.0, 3.0], -1.0)
