"""The import of the package does not change the interpreter lock (python/tests/gil_probe.py)."""

from __future__ import annotations

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import pyrmathinterp
from gil_probe import compare

PROBE = Path(__file__).resolve().with_name("gil_probe.py")
FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_fresh_process_keeps_the_lock_state() -> None:
    """Check the two values of a fresh process."""
    folder = str(Path(pyrmathinterp.__file__).resolve().parent.parent)
    env = {**os.environ, "PYTHONPATH": folder}
    done = subprocess.run(
        [sys.executable, str(PROBE)], capture_output=True, text=True, env=env, check=False
    )
    assert done.returncode == 0, done.stderr
    before, after = (word == "True" for word in done.stdout.split())
    assert compare(before, after, FREE) == ""
    if FREE:
        assert before is False
        assert after is False


def test_compare_finds_a_wrong_pair() -> None:
    """Check that a changed lock and a free-threaded lock are found."""
    assert compare(False, True, False) != ""
    assert compare(True, False, False) != ""
    assert compare(True, True, True) != ""
    assert compare(True, True, False) == ""
    assert compare(False, False, True) == ""
