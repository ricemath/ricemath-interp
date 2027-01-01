"""Build the executed first-steps notebook using only the standard library.

Use the gate's PYTHONPATH and RICEMATH_INTERP_LIB to select the built package.
Markdown paragraphs between Python fences form one Markdown cell.
"""

from __future__ import annotations

import argparse
import ast
import contextlib
import hashlib
import io
import json
from pathlib import Path
from types import FunctionType

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "notebooks/first_steps.md"
NOTEBOOK = ROOT / "notebooks/first_steps.ipynb"


def parse(text: str) -> list[dict]:
    """Split ordinary Markdown and fenced Python into stable, identified cells."""
    cells = []
    lines: list[str] = []
    code = False

    def append() -> None:
        source = "".join(lines).strip("\n") + "\n"
        if source.strip():
            kind = "code" if code else "markdown"
            digest = hashlib.sha256(
                f"{len(cells)}:{kind}:{source}".encode()
            ).hexdigest()[:12]
            cell = {
                "cell_type": kind,
                "id": digest,
                "metadata": {},
                "source": source.splitlines(keepends=True),
            }
            if code:
                cell.update(execution_count=None, outputs=[])
            cells.append(cell)
        lines.clear()

    for line in text.splitlines(keepends=True):
        if line.rstrip() == ("```" if code else "```python"):
            append()
            code = not code
        else:
            lines.append(line)
    if code:
        msg = "unclosed Python fence"
        raise ValueError(msg)
    append()
    return cells


def execute(source: str, namespace: dict, count: int, cell_id: str) -> list[dict]:
    """Run a cell, retaining stdout and repr of its last non-None expression."""
    plain = "".join(
        line
        for line in source.splitlines(keepends=True)
        if not line.lstrip().startswith("%")
    )
    tree = ast.parse(plain, filename=f"cell {cell_id}")
    tail = (
        tree.body.pop() if tree.body and isinstance(tree.body[-1], ast.Expr) else None
    )
    stream = io.StringIO()
    value = None
    with contextlib.redirect_stdout(stream):
        FunctionType(compile(tree, f"cell {cell_id}", "exec"), namespace)()
        if isinstance(tail, ast.Expr):
            value = FunctionType(
                compile(ast.Expression(tail.value), f"cell {cell_id}", "eval"),
                namespace,
            )()
    outputs = []
    if stream.getvalue():
        outputs.append(
            {
                "output_type": "stream",
                "name": "stdout",
                "text": stream.getvalue().splitlines(keepends=True),
            }
        )
    if value is not None:
        outputs.append(
            {
                "output_type": "execute_result",
                "execution_count": count,
                "metadata": {},
                "data": {"text/plain": [repr(value)]},
            }
        )
    return outputs


def build(source: Path) -> bytes:
    """Produce canonical nbformat 4.5 JSON with executed text outputs."""
    cells = parse(source.read_text(encoding="utf-8"))
    namespace = {"__name__": "__main__"}
    count = 0
    for cell in cells:
        if cell["cell_type"] == "code":
            count += 1
            cell["execution_count"] = count
            cell["outputs"] = execute(
                "".join(cell["source"]), namespace, count, cell["id"]
            )
    notebook = {
        "cells": cells,
        "metadata": {
            "kernelspec": {
                "display_name": "Python 3",
                "language": "python",
                "name": "python3",
            },
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }
    return (
        json.dumps(notebook, ensure_ascii=False, indent=1, allow_nan=False) + "\n"
    ).encode()


def main() -> None:
    """Generate the notebook, or require its bytes to be current."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--source", type=Path, default=SOURCE)
    parser.add_argument("--output", type=Path, default=NOTEBOOK)
    args = parser.parse_args()
    expected = build(args.source)
    if args.check:
        if not args.output.is_file() or args.output.read_bytes() != expected:
            msg = f"notebook differs: {args.output}; run tools/gen_notebook.py"
            raise SystemExit(msg)
        print("notebook generation: current")
    else:
        args.output.write_bytes(expected)


if __name__ == "__main__":
    main()
