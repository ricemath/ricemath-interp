"""Four threads run the replay rows with the bits of the serial run; the GIL stays as it was."""

from __future__ import annotations

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_rows
from test_threads import call

WORKERS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given 4 threads, when each runs every replay row, then each result has the serial bits."""
    rows, _ = read_rows()
    serial = [call(row) for row in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        futures = [[pool.submit(call, row) for row in rows] for _ in range(WORKERS)]
        results = [[future.result() for future in group] for group in futures]
    for group in results:
        assert group == serial
    assert len(rows) > 0


def test_import_keeps_gil_state() -> None:
    """Given the GIL is off before the import, when the package is imported, it is still off."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathinterp\n"
        "after = check() if check else None\n"
        "assert before is not False or after is False, (before, after)\n"
    )
    done = subprocess.run(
        [sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode == 0, done.stderr
