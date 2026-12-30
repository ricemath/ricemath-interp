"""Print the state of the interpreter lock before and after the import of the package.

Usage: gil_probe.py [PACKAGE]. It prints two words, `before` and `after`, each `True` or `False`.
Run it in a fresh process: an import can switch the lock on, and this shows it.
"""

from __future__ import annotations

import importlib
import sys


def gil_enabled() -> bool:
    """Return True when the interpreter lock is on (it is always on before Python 3.13)."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def compare(*, before: bool, after: bool, free_threaded: bool) -> str:
    """Return an empty text when the pair is right, else the reason that it is wrong."""
    if before != after:
        return f"the import changed the lock: before {before}, after {after}"
    if free_threaded and after:
        return "a free-threaded Python has the lock on after the import"
    return ""


def main() -> None:
    """Read the lock, import the package, read the lock again."""
    before = gil_enabled()
    importlib.import_module(sys.argv[1] if len(sys.argv) > 1 else "pyrmathinterp")
    print(before, gil_enabled())


if __name__ == "__main__":
    main()
