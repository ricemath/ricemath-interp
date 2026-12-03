"""The Python example prints the block of docs/python.md, which equals the C example block."""

from __future__ import annotations

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_interp as rm

ROOT = Path(__file__).resolve().parents[2]
EXAMPLE = ROOT / "python" / "examples" / "example.py"
MARKER = "<!-- expected output of {} -->"


def block_after(path: Path, name: str) -> str:
    """Return the text block that follows the marker of `name` in a document."""
    text = path.read_text(encoding="utf-8")
    found = re.search(re.escape(MARKER.format(name)) + r"\n```text\n(.*?)```", text, re.DOTALL)
    assert found, f"no block after the marker of {name} in {path.name}"
    return found.group(1)


def test_example_output_equals_document() -> None:
    """Given the example, when run, then its output equals the block of docs/python.md."""
    env = os.environ.copy()
    env["PYTHONPATH"] = str(ROOT / "python") + os.pathsep + env.get("PYTHONPATH", "")
    run = subprocess.run(
        [sys.executable, str(EXAMPLE)],
        capture_output=True,
        check=True,
        env=env,
        text=True,
        timeout=30,
    )
    expected = block_after(ROOT / "docs" / "python.md", "python/examples/example.py")
    assert expected
    assert run.stdout == expected


def test_document_block_equals_c_block() -> None:
    """Given both documents, when compared, then the Python block equals the C block."""
    python_block = block_after(ROOT / "docs" / "python.md", "python/examples/example.py")
    c_block = block_after(ROOT / "docs" / "c-api.md", "capi/examples/example.c")
    assert python_block == c_block


def test_table_names_every_public_name() -> None:
    """Given the API table, when read, then every name of `__all__` is in it."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    names: list[str] = vars(rm)["__all__"]
    missing = [name for name in names if f"`{name}`" not in text]
    assert not missing, f"names missing from docs/python.md: {missing}"
