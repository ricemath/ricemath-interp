"""Replay tests/aaa_data through the Python package; invalid inputs."""

from __future__ import annotations

import math
from pathlib import Path

import pyrmathinterp as rm
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "aaa_data" / "aaa.tsv"
BOUND = {"rational33": 1e-12, "exp": 1e-14}


def _list(s: str) -> list[float]:
    return [float(v) for v in s.split(";")]


def test_reference_rows() -> None:
    """Check reference rows."""
    rows = [ln.split("\t") for ln in DATA.read_text().splitlines() if not ln.startswith("#")]
    assert len(rows) >= 3
    for r in rows:
        z, f, q, e = (_list(r[i]) for i in (3, 4, 5, 6))
        fit = rm.aaa_fit(z, f, float(r[1]), int(r[2]))
        for x, want in zip(q, e, strict=True):
            got = rm.aaa_eval(fit, x)
            assert abs(got - want) / max(abs(want), 1.0) < BOUND.get(r[0], 1e-8)


def test_single_precision() -> None:
    """Check single precision."""
    z = [i / 29 for i in range(30)]
    fit = rm.aaa_fit_f32(z, [math.e**x for x in z], 1e-5, 8)
    assert abs(rm.aaa_eval_f32(fit, 0.5) - 1.6487212) < 1e-3


def test_invalid_input() -> None:
    """Check invalid input."""
    with pytest.raises(rm.InterpError):
        rm.aaa_fit([0.0, 1.0, 1.0, 2.0], [0.0] * 4, 1e-8, 4)
    with pytest.raises(rm.InterpError):
        rm.aaa_eval([0.0, 1.0], 0.5)
