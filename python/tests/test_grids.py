"""Replay tests/ndgrid_data and tests/scattered_data through the Python package; invalid inputs."""

from __future__ import annotations

from pathlib import Path

import pyrmathinterp as rm
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests"
KERNELS = ["thin_plate", "cubic", "gaussian", "multiquadric"]


def _list(s: str) -> list[float]:
    return [float(v) for v in s.split(";")]


def _rows(path: str) -> list[list[str]]:
    lines = (DATA / path).read_text().splitlines()
    return [ln.split("\t") for ln in lines if not ln.startswith("#")]


def _scale(z: list[float]) -> float:
    return 1.0 + max(abs(v) for v in z) * 16.0


def test_given_nd_rows_when_called_then_agree_within_tolerance() -> None:
    """Check given nd rows when called then agree within tolerance."""
    counts = {"linear": 0, "nearest": 0, "cubic3": 0}
    for r in _rows("ndgrid_data/ndgrid.tsv"):
        axes = [_list(a) for a in r[1].split("|")]
        z, p, want = _list(r[2]), _list(r[3]), _list(r[4])
        tol = 1e-13 * _scale(z)
        counts[r[0]] += 1
        if r[0] == "linear":
            value, grad = rm.linear_nd_grad(axes, z, p)
            assert abs(value - want[0]) <= tol
            assert all(abs(g - w) <= tol * 8 for g, w in zip(grad, want[1:], strict=False))
            assert abs(rm.linear_nd(axes, z, p) - want[0]) <= tol
        elif r[0] == "nearest":
            assert rm.nearest_nd(axes, z, p) == want[0]
        else:
            slopes = rm.tricubic_slopes(axes[0], axes[1], axes[2], z)
            out = rm.tricubic(axes[0], axes[1], axes[2], z, slopes, p)
            assert all(abs(o - w) <= 1e-11 * _scale(z) for o, w in zip(out, want, strict=False))
    assert counts["cubic3"] == 4
    assert counts["linear"] >= 10


def test_given_scattered_rows_when_called_then_agree_within_tolerance() -> None:
    """Check given scattered rows when called then agree within tolerance."""
    for r in _rows("scattered_data/scattered.tsv"):
        dim = int(r[2])
        pts = [v for part in r[5].split("|") for v in _list(part)]
        y, q, want = _list(r[6]), _list(r[7]), float(r[8])
        if r[0] == "rbf":
            kernel, shape = rm.Kernel(KERNELS.index(r[1])), float(r[3])
            fit = rm.rbf_fit(kernel, dim, pts, y, shape, float(r[4]))
            got = rm.rbf_value(kernel, dim, pts, fit.coefficients, shape, q)
            assert abs(got - want) / (1 + abs(want)) < 1e-8
        else:
            got = rm.idw_value(dim, pts, y, int(r[4]), q)
            assert abs(got - want) <= 1e-13 * (1 + abs(want))


def test_given_page_example_when_called_then_output_is_1_5() -> None:
    """Check given page example when called then output is 1 5."""
    assert rm.linear_nd([[0, 1], [0, 2]], [0, 1, 2, 3], [0.5, 1]) == 1.5
    assert rm.linear_nd_f32([[0, 1], [0, 2]], [0, 1, 2, 3], [0.5, 1]) == 1.5
    assert rm.linear3([0, 1], [0, 1], [0, 1], list(range(8)), [0.5] * 3)[0] == 3.5


def test_given_invalid_input_when_called_then_error_class() -> None:
    """Check given invalid input when called then error class."""
    with pytest.raises(rm.OutsideGridError):
        rm.linear_nd([[0, 1], [0, 2]], [0, 1, 2, 3], [5, 1])
    with pytest.raises(rm.InvalidInputError):
        rm.idw_value(1, [0, 1, 2], [1, 2, 3], 0, [0.5])
    with pytest.raises(rm.InvalidInputError):
        rm.linear_nd([[0, 1], [0, 2]], [0, 1, 2, 3], [0.5, 1], 9)  # pyright: ignore[reportArgumentType]
