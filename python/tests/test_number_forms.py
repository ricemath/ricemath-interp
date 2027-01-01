"""Number dispatch, range checks and coverage of the shared number-form registry."""

from fractions import Fraction

import pyrmathinterp as rm
import pytest


def test_large_integer_is_rejected() -> None:
    """Given 2**53 + 1, when rounded input is requested, then it is refused."""
    with pytest.raises((ValueError, OverflowError)):
        rm.check_values([2**53 + 1])


def test_fraction_grid() -> None:
    """Given ratios, when the interval is requested, then the C ratio form is used."""
    assert rm.find_interval([Fraction(0), Fraction(1), Fraction(3)], Fraction(3, 2)) == 1


def test_boolean_is_rejected() -> None:
    """Given a bool in a real argument, when called, then it is refused."""
    with pytest.raises(TypeError):
        rm.check_values([True])
