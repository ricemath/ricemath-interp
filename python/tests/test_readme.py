"""The README of the package (the PyPI page) runs its example, has absolute links and no work text."""

from __future__ import annotations

import contextlib
import io
import re
import runpy
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
README = PYTHON / "README.md"
PYPROJECT = PYTHON / "pyproject.toml"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme_text() -> str:
    """Return the text of python/README.md."""
    return README.read_text(encoding="utf-8")


def example_and_output(text: str) -> tuple[str, str]:
    """Return the first python block of the README and the text block that follows it."""
    found = re.search(r"```python\n(.*?)```.*?```text\n(.*?)```", text, re.DOTALL)
    assert found, "no python block with a text block after it in python/README.md"
    return found.group(1), found.group(2)


def test_example_output_equals_readme(tmp_path: Path) -> None:
    """Given the README example, when it runs, then its output equals the block after it."""
    code, expected = example_and_output(readme_text())
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    captured = io.StringIO()
    with contextlib.redirect_stdout(captured):
        runpy.run_path(str(script), run_name="__readme__")
    assert captured.getvalue() == expected


def test_readme_sections() -> None:
    """Given the README, when read, then it has the title and the required sections in order."""
    text = readme_text()
    assert text.splitlines()[0] == "# pyrmathinterp"
    assert "pip install pyrmathinterp" in text
    headers = [line for line in text.splitlines() if line.startswith("## ")]
    assert headers == [
        "## Install",
        "## Example",
        "## What you can calculate",
        "## Errors and number types",
        "## Accuracy",
        "## Rust core",
        "## Licence",
    ]
    assert "https://crates.io/crates/ricemath-interp" in text
    assert "MIT OR Apache-2.0" in text


def test_pyproject_uses_readme_file() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the URLs are set."""
    text = PYPROJECT.read_text(encoding="utf-8")
    assert re.search(r'^readme = "README\.md"$', text, re.MULTILINE)
    assert "[project.readme]" not in text
    urls = text.split("[project.urls]", 1)[1].split("\n[", 1)[0]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert re.search(rf'^{key} = "https://', urls, re.MULTILINE), key


def test_readme_links_are_absolute() -> None:
    """Given the README, when its links are read, then each one starts with https://."""
    links = re.findall(r"\]\(([^)]*)\)", readme_text())
    assert links
    for link in links:
        assert link.startswith("https://"), link


def test_readme_has_no_work_text() -> None:
    """Given the README, when read, then it holds no text about the work on the repository."""
    text = readme_text()
    for word in FORBIDDEN:
        assert word not in text, word
