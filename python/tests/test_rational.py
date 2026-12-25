"""Floater-Hormann functions over the C library: exact cubic (1e-11, derivative 1e-9) and invalid input."""

from __future__ import annotations

import pyrmathinterp as rm
import pytest

X = [0.0, 0.3, 0.5, 1.1, 1.4, 2.0, 2.7]


def p(t: float) -> float:
    """Check p."""
    return 1.0 - 2.0 * t + 0.5 * t * t - t**3


def dp(t: float) -> float:
    """Check dp."""
    return -2.0 + t - 3.0 * t * t


def test_cubic_is_exact() -> None:
    """Check cubic is exact."""
    y = [p(t) for t in X]
    w = rm.floater_hormann_weights(X, 3)
    for t in (0.1, 0.77, 1.25, 1.9, 2.4):
        assert abs(rm.barycentric_rational_eval(X, y, w, t) - p(t)) < 1e-11
        assert abs(rm.barycentric_rational_derivative(X, y, w, t) - dp(t)) < 1e-9
        assert abs(rm.floater_hormann(X, y, 3, t) - p(t)) < 1e-11


def test_single_precision() -> None:
    """Check single precision."""
    y = [p(t) for t in X]
    w = rm.floater_hormann_weights_f32(X, 3)
    assert abs(rm.barycentric_rational_eval_f32(X, y, w, 1.25) - p(1.25)) < 1e-3
    assert abs(rm.floater_hormann_f32(X, y, 3, 1.25) - p(1.25)) < 1e-3
    assert abs(rm.barycentric_rational_derivative_f32(X, y, w, 1.25) - dp(1.25)) < 1e-2


def test_invalid_inputs() -> None:
    """Check invalid inputs."""
    y = [p(t) for t in X]
    with pytest.raises(rm.OutsideGridError):
        rm.floater_hormann(X, y, 3, 9.0)
    assert abs(rm.floater_hormann(X, y, 3, 9.0, rm.Extrapolate.END_PIECE) - p(9.0)) < 1e-6
    with pytest.raises(rm.InvalidInputError):
        rm.floater_hormann_weights(X, 7)
