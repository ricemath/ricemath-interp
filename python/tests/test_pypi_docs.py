"""The documents of the PyPI sidebar: they exist, link well and their Python blocks run."""

from __future__ import annotations

import importlib.util
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

PYTHON = Path(__file__).resolve().parents[1]
ROOT = PYTHON.parent
DOCS = ("docs/python-install.md", "docs/python-wheels.md", "docs/python-notes.md")
RUNNABLE = ("docs/python-install.md", "docs/python-notes.md")
BASE = "https://github.com/ricemath/ricemath-interp/blob/main/"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def text_of(name: str) -> str:
    """Return the text of a file of the repository."""
    return (ROOT / name).read_text(encoding="utf-8")


def python_blocks() -> list[tuple[str, int, str]]:
    """Return (document, number, code) for each python block that must run."""
    found = []
    for name in RUNNABLE:
        blocks = re.findall(r"^```python\n(.*?)^```$", text_of(name), re.MULTILINE | re.DOTALL)
        for number, code in enumerate(blocks):
            if code.split("\n", 1)[0] != "# not run":
                found.append((name, number, code))
    return found


@pytest.mark.parametrize("name", DOCS)
def test_document_has_title_links_and_no_work_text(name: str) -> None:
    """Given a document, when read, then it has a title, good links and no work text."""
    text = text_of(name)
    assert text.startswith("# ")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        if not link.startswith(("https://", "#")):
            assert ((ROOT / name).parent / link.split("#")[0]).is_file(), link
    for word in FORBIDDEN:
        assert word not in text, word


def test_urls_and_readme_links() -> None:
    """Given pyproject.toml and the README, when read, then both point to the documents."""
    with (PYTHON / "pyproject.toml").open("rb") as handle:
        urls = tomllib.load(handle)["project"]["urls"]
    for key, name in zip(("Install", "Wheels", "Python notes"), DOCS, strict=True):
        assert urls[key] == BASE + name
        assert f"]({BASE + name})" in text_of("python/README.md")
    if (ROOT / "CHANGELOG.md").is_file():
        assert urls["Changelog"] == BASE + "CHANGELOG.md"


@pytest.mark.parametrize(
    ("name", "number", "code"),
    python_blocks(),
    ids=[f"{Path(name).stem}-{number}" for name, number, _ in python_blocks()],
)
def test_python_block_runs(name: str, number: int, code: str, tmp_path: Path) -> None:
    """Given a python block of a document, when it runs, then it has no error."""
    env = dict(os.environ)
    if importlib.util.find_spec("pyrmathinterp") is None:
        # A checkout without an installed wheel: use the package of the repository.
        env["PYTHONPATH"] = str(PYTHON)
    done = subprocess.run(
        [sys.executable, "-c", code],
        cwd=tmp_path,
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode == 0, f"{name} block {number}: {done.stderr}"


def test_documents_have_python_blocks() -> None:
    """Given the two guides, when read, then each one has a python block that runs."""
    assert {name for name, _, _ in python_blocks()} == set(RUNNABLE)
