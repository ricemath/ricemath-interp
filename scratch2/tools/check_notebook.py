"""Replay notebook cells in plain Python and compare text at 1e-12 relative error."""

from __future__ import annotations

import argparse
import json
import math
import re
from pathlib import Path

from gen_notebook import NOTEBOOK, ROOT, execute

NUMBER = re.compile(r"(?<![\w.])[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?(?![\w.])")


def compare_text(stored: str, actual: str) -> None:
    """Compare wording exactly and finite numbers with no absolute tolerance."""
    if NUMBER.sub("#", stored) != NUMBER.sub("#", actual):
        msg = f"text differs: stored {stored!r}; actual {actual!r}"
        raise ValueError(msg)
    left, right = NUMBER.findall(stored), NUMBER.findall(actual)
    if len(left) != len(right):
        msg = "number count differs"
        raise ValueError(msg)
    for a, b in zip(left, right, strict=True):
        if not math.isfinite(float(a)) or not math.isclose(
            float(a), float(b), rel_tol=1e-12
        ):
            msg = f"number differs: stored {a}; actual {b}"
            raise ValueError(msg)


def compare_outputs(stored: list[dict], actual: list[dict]) -> None:
    """Require matching output kinds and text; reject images and unexpected outputs."""
    if len(stored) != len(actual):
        msg = "output count differs"
        raise ValueError(msg)
    for left, right in zip(stored, actual, strict=True):
        if left["output_type"] != right["output_type"]:
            msg = "output type differs"
            raise ValueError(msg)
        if right["output_type"] == "stream":
            if left["name"] != right["name"]:
                msg = "stream name differs"
                raise ValueError(msg)
            compare_text("".join(left["text"]), "".join(right["text"]))
        else:
            if set(left["data"]) != {"text/plain"}:
                msg = "only plain text output is allowed"
                raise ValueError(msg)
            compare_text(
                "".join(left["data"]["text/plain"]),
                "".join(right["data"]["text/plain"]),
            )


def guide_values(namespace: dict) -> int:
    """Read independent expected numbers directly from the three guide assertions."""
    guide = ROOT / "docs/guide"
    spline = (guide / "fit-cubic-splines-with-end-conditions.md").read_text(
        encoding="utf-8"
    )
    monotone = (guide / "interpolate-monotone-data-with-pchip.md").read_text(
        encoding="utf-8"
    )
    grid = (guide / "interpolate-a-rectilinear-grid.md").read_text(encoding="utf-8")

    def numbers(pattern: str, text: str) -> list[float]:
        match = re.search(pattern, text)
        if match is None:
            msg = "guide assertion not found"
            raise ValueError(msg)
        return [float(value) for value in NUMBER.findall(match.group(1))]

    expected = numbers(r"distance - ([\d.]+)\)\.abs", spline)
    actual = [namespace["spline_value"]]
    expected += numbers(r"assert_eq!\(distance, ([\d.]+)\)", monotone)
    actual.append(namespace["monotone_value"])
    expected += numbers(
        r"assert_eq!\(\[slopes\[1\], slopes\[2\]\], \[([^\]]+)\]", monotone
    )
    actual.extend(namespace["monotone_slopes"][1:3])
    plane = numbers(r"assert_eq!\(linear, \[([^\]]+)\]", grid)
    if "assert_eq!(cubic, linear)" not in grid:
        msg = "guide bicubic equality not found"
        raise ValueError(msg)
    for name in ("grid_linear", "grid_cubic"):
        value = namespace[name]
        expected += plane
        actual.extend((value.value, value.dx, value.dy))
    for index, (a, b) in enumerate(zip(expected, actual, strict=True), 1):
        if not math.isclose(a, b, rel_tol=1e-12):
            msg = f"guide value {index}: expected {a}; actual {b}"
            raise ValueError(msg)
    return len(actual)


def check(path: Path) -> None:
    """Replay in one namespace, naming the cell for any output or execution fault."""
    notebook = json.loads(path.read_text(encoding="utf-8"))
    if (notebook["nbformat"], notebook["nbformat_minor"]) != (4, 5):
        msg = "expected nbformat 4.5"
        raise ValueError(msg)
    cells = notebook["cells"]
    if not 12 <= len(cells) <= 20 or len({cell["id"] for cell in cells}) != len(cells):
        msg = "expected 12 to 20 cells with unique ids"
        raise ValueError(msg)
    namespace = {"__name__": "__main__"}
    count = 0
    for cell in cells:
        if cell["cell_type"] != "code":
            continue
        count += 1
        try:
            actual = execute("".join(cell["source"]), namespace, count, cell["id"])
            compare_outputs(cell["outputs"], actual)
        except Exception as error:
            msg = f"cell {cell['id']} (execution {count}): {error}"
            raise ValueError(msg) from error
    anchors = guide_values(namespace)
    print(f"notebook: {count} code cells and {anchors} guide values agree")


def main() -> None:
    """Check the stored notebook using the package selected by the environment."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--notebook", type=Path, default=NOTEBOOK)
    args = parser.parse_args()
    try:
        check(args.notebook)
    except (OSError, ValueError, KeyError, TypeError) as error:
        msg = f"notebook: {error}"
        raise SystemExit(msg) from None


if __name__ == "__main__":
    main()
