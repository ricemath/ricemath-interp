"""Replay tests/fd_weights_data and tests/uncertain_data through the Python package; invalid inputs."""

from __future__ import annotations

from pathlib import Path

import numpy as np
import pyrmathinterp as rm
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests"


def _list(s: str) -> list[float]:
    return [float(v) for v in s.split(";")]


def _rows(path: str) -> list[list[str]]:
    lines = (DATA / path).read_text().splitlines()
    return [ln.split("\t") for ln in lines if not ln.startswith("#")]


def test_given_100_fd_cases_when_weights_computed_then_within_1e12_of_largest_weight() -> None:
    """Check given 100 fd cases when weights computed then within 1e12 of largest weight."""
    rows = _rows("fd_weights_data/fd_weights.tsv")
    assert len(rows) == 100
    for r in rows:
        want = _list(r[4])
        got = rm.fd_weights(float(r[1]), _list(r[2]), int(r[3]))
        scale = max(abs(w) for w in want)
        assert all(abs(g - w) <= 1e-12 * scale for g, w in zip(got, want, strict=True))


def test_given_60_influence_cases_when_weights_computed_then_within_1e12() -> None:
    """Check given 60 influence cases when weights computed then within 1e12."""
    rows = _rows("uncertain_data/weights.tsv")
    assert len(rows) == 60
    kinds = {"not_a_knot": 0, "natural": 1, "clamped": 2}
    for r in rows:
        x, xq, want = _list(r[2]), float(r[3]), _list(r[4])
        if r[0] == "linear":
            got = rm.influence_weights_linear(x, xq)
        else:
            vals = _list(r[1]) if r[1] != "-" else [0.0, 0.0]
            end = (kinds.get(r[0], 3), vals[0], vals[1])
            got = rm.influence_weights_cubic(x, end, xq)
        assert all(abs(g - w) <= 1e-12 * (1 + abs(w)) for g, w in zip(got, want, strict=True))


def test_given_numpy_arrays_and_many_queries_when_called_then_two_arrays_come_back() -> None:
    """Check given numpy arrays and many queries when called then two arrays come back."""
    x = np.array([0.0, 1.0])
    values, unc = rm.linear_u(
        x, np.array([10.0, 20.0]), np.array([0.2, 0.2]), np.array([0.0, 0.5, 1.0])
    )
    assert list(values) == [10.0, 15.0, 20.0]
    assert abs(unc[1] - 0.1414213562373095) < 1e-15
    v, u = rm.derivative_at_u(np.arange(5.0), np.arange(5.0) ** 2, [0.1] * 5, 1.5, 1, 3)
    assert abs(v - 3.0) < 1e-12
    assert u > 0
    assert rm.pchip_u(np.arange(5.0), np.arange(5.0), [0.1] * 5, 1.5)[2] is False
    assert abs(rm.noise_gain_f32([1.0, -2.0, 2.0]) - 3.0) < 1e-6


def test_given_invalid_input_when_called_then_error_is_raised() -> None:
    """Check given invalid input when called then error is raised."""
    with pytest.raises(rm.NotIncreasingError):
        rm.derivative_sampled([0.0, 1.0, 1.0], [0.0, 1.0, 2.0], 1, 2)
    with pytest.raises(rm.InvalidInputError):
        rm.fd_stencil_uniform(1, 2, 7)
