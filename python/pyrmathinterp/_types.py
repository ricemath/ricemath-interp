# Copyright the ricemath-interp authors. MIT OR Apache-2.0.
"""The value types of the public API; no library is loaded here (the pyo3 module imports it)."""

from __future__ import annotations

import enum
from dataclasses import dataclass


class Extrapolate(enum.IntEnum):
    """Rule for a query outside the grid."""

    ERROR = 0
    END_PIECE = 1


class EndKind(enum.IntEnum):
    """End condition of a cubic spline."""

    NOT_A_KNOT = 0
    NATURAL = 1
    CLAMPED = 2
    SECOND_DERIVATIVE = 3


@dataclass(frozen=True)
class Gradient:
    """Value of a 2-D interpolant and its two partial derivatives."""

    value: float
    dx: float
    dy: float


class LibraryNotFoundError(OSError):
    """The C library is in none of the three places that `load` searches."""


Outside = enum.IntEnum("Outside", ["ERROR", "EDGE", "EXTEND"], start=0)
Outside.__doc__ = "Rule for a point outside a grid of 3 or more dimensions."

Kernel = enum.IntEnum("Kernel", ["THIN_PLATE", "CUBIC", "GAUSSIAN", "MULTIQUADRIC"], start=0)
Kernel.__doc__ = "Kernel of a radial basis function fit."


@dataclass(frozen=True)
class RbfFit:
    """Weights and tail of a radial basis function fit, and the condition estimate."""

    coefficients: list[float]
    condition: float

    def as_tuple(self) -> tuple[list[float], float]:
        """Return the coefficients and the condition estimate as a pair."""
        return self.coefficients, self.condition
