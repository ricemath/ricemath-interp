"""The README of the package (the PyPI page): runs its example, has absolute links, no work text."""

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


def example_pairs(text: str) -> list[tuple[str, str]]:
    """Return each python block of the README with the text block that follows it."""
    pattern = r"```python\n((?:(?!```).)*)```\n\nOutput:\n\n```text\n((?:(?!```).)*)```"
    pairs = re.findall(pattern, text, re.DOTALL)
    assert pairs, "no python block with a text block after it in python/README.md"
    return pairs


def test_every_example_output_equals_readme(tmp_path: Path) -> None:
    """Given each README example, when it runs, then its output equals the block after it."""
    pairs = example_pairs(readme_text())
    assert len(pairs) >= 2 + 17
    for number, (code, expected) in enumerate(pairs):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(code, encoding="utf-8")
        captured = io.StringIO()
        with contextlib.redirect_stdout(captured):
            runpy.run_path(str(script), run_name="__readme__")
        assert captured.getvalue() == expected, code


def test_readme_sections() -> None:
    """Given the README, when read, then it has the title and the required sections in order."""
    text = readme_text()
    assert text.splitlines()[0] == "# pyrmathinterp"
    assert "pip install pyrmathinterp" in text
    headers = [line for line in text.splitlines() if line.startswith("## ")]
    assert headers == [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Help",
    ]
    assert text.rstrip().endswith("<!-- user-page -->")


def _derivative_names() -> set[str]:
    from pyrmathinterp import _derivs  # noqa: PLC0415

    return set(_derivs.DERIVATIVE_FUNCTIONS)


def test_each_public_function_has_a_section() -> None:
    """Given the type stubs, when read, then each function has a section with every part."""
    stub = (PYTHON / "pyrmathinterp" / "__init__.pyi").read_text(encoding="utf-8")
    text = readme_text()
    names = [n for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE) if not n.endswith("_f32")]
    # The spline functions are tested in test_splines.py and described in docs/python.md.
    names = [n for n in names if not n.startswith(("bspline_", "smoothing_spline_"))]
    # The derivative and uncertainty functions are tested in test_derivs.py and described in docs/python.md.
    names = [n for n in names if n not in _derivative_names()]
    assert len(names) == 17
    for name in names:
        section = text.split(f"### `{name}`\n", 1)[1].split("\n### ", 1)[0].split("\n## ", 1)[0]
        assert f"`{name}_f32`" in section, name
        for part in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{part}:**" in section, (name, part)


def test_pyproject_uses_readme_file() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the URLs are set."""
    text = PYPROJECT.read_text(encoding="utf-8")
    assert re.search(r'^readme = "README\.md"$', text, re.MULTILINE)
    assert "[project.readme]" not in text
    urls = text.split("[project.urls]", 1)[1].split("\n[", 1)[0]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert re.search(rf'^{key} = "https://', urls, re.MULTILINE), key


def test_readme_links_are_absolute() -> None:
    """Given the README, when its links are read, then each one is absolute or inside the page."""
    links = re.findall(r"\]\(([^)]*)\)", readme_text())
    assert links
    for link in links:
        assert link.startswith(("https://", "#")), link


def test_readme_has_no_work_text() -> None:
    """Given the README, when read, then it holds no text about the work on the repository."""
    text = readme_text()
    for word in FORBIDDEN:
        assert word not in text, word
