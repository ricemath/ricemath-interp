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
    env = {**os.environ, "PYTHONPATH": os.pathsep.join([folder, str(PROBE.parent)])}
    done = subprocess.run(
        [sys.executable, "-m", "gil_probe"], capture_output=True, text=True, env=env, check=False
    )
    assert done.returncode == 0, done.stderr
    before, after = (word == "True" for word in done.stdout.split())
    assert compare(before=before, after=after, free_threaded=FREE) == ""
    if FREE:
        assert before is False
        assert after is False


def test_compare_finds_a_wrong_pair() -> None:
    """Check that a changed lock and a free-threaded lock are found."""
    assert compare(before=False, after=True, free_threaded=False) != ""
    assert compare(before=True, after=False, free_threaded=False) != ""
    assert compare(before=True, after=True, free_threaded=True) != ""
    assert compare(before=True, after=True, free_threaded=False) == ""
    assert compare(before=False, after=False, free_threaded=True) == ""
