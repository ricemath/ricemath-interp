"""Check that the text a user reads has no words from the work on the library.

Standard library only. Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "INTERP-" followed by at least three more words in capitals joined by "-";
  - "Row " or "task " before a word that starts with "INTERP-".

Checked text: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml (source, via, read, locator, note) and the
doc comments of src/. Not checked: cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/ and docs/sources/ (COBOL names such as RM-...-OK are real names there).
The key "row:" of a spec file is not checked: no page shows it.

Usage: python3 -I tools/check_user_text.py [repo-root]
       python3 -I tools/check_user_text.py --self-test
"""

import re
import sys
from pathlib import Path

# Work notes in docs/ that no page links to. Each entry is a path relative to the repository
# root with the reason it is not a user page. Empty until audited.
WORK_NOTES: dict[str, str] = {}

CITATION_FIELD = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):(.*)$")
CITATION_FIELDS = frozenset({"source", "via", "read", "locator", "note"})

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "plan row"),
    (re.compile(r"\bINTERP(?:-[A-Z0-9]+){3,}"), "task name"),
    (re.compile(r"\b(?:Row |task )[`(]*INTERP-"), "row or task name"),
]

PAGE_SUFFIXES = (".md", ".html", ".txt", ".yaml", ".json")
Item = tuple[str, list[str], frozenset[str] | None, bool]


def violations_in_line(text: str) -> list[tuple[str, str]]:
    """Return a list of (kind, matched text) for one line of user text."""
    found: list[tuple[str, str]] = []
    for pattern, kind in PATTERNS:
        found.extend((kind, match.group(0)) for match in pattern.finditer(text))
    return found


def _strip_code_blocks(lines: list[str]) -> list[tuple[int, str]]:
    """Return (line_number, text) for lines that are not in a fenced code block."""
    kept: list[tuple[int, str]] = []
    in_code = False
    for number, line in enumerate(lines, start=1):
        if line.lstrip().startswith("```"):
            in_code = not in_code
            continue
        if not in_code:
            kept.append((number, line))
    return kept


def _check_lines(
    path: str,
    lines: list[str],
    problems: list[tuple[str, int, str, str]],
    only_fields: frozenset[str] | None = None,
) -> None:
    for number, line in _strip_code_blocks(lines):
        text = line
        if only_fields is not None:
            match = CITATION_FIELD.match(line)
            if not match or match.group(1) not in only_fields:
                continue
            text = match.group(2)
        problems.extend((path, number, kind, found) for kind, found in violations_in_line(text))


def _read(path: Path) -> list[str]:
    with path.open(encoding="utf-8") as handle:
        return handle.read().splitlines()


def _files_under(root: Path, rel_dir: str, suffixes: tuple[str, ...]) -> list[Path]:
    base = root / rel_dir
    if not base.is_dir():
        return []
    found = [path for path in base.rglob("*") if path.is_file() and path.name.endswith(suffixes)]
    return sorted(found)


def _add_item(
    items: list[Item],
    root: Path,
    rel: str,
    only_fields: frozenset[str] | None = None,
) -> None:
    full = root / rel
    if full.is_file() and rel not in WORK_NOTES:
        items.append((rel, _read(full), only_fields, False))


def _collect_pages(root: Path, items: list[Item]) -> None:
    """Add the user pages: the READMEs, the docs and the docs page folders."""
    _add_item(items, root, "README.md")
    _add_item(items, root, "CHANGELOG.md")
    for child in sorted(root.iterdir()):
        if child.name in ("cobol", "docs"):
            continue
        if (child / "README.md").is_file():
            _add_item(items, root, f"{child.name}/README.md")
    docs = root / "docs"
    if docs.is_dir():
        for doc in sorted(docs.glob("*.md")):
            _add_item(items, root, f"docs/{doc.name}")
    for rel_dir in ("docs/pages", "docs/guide", "docs/validation"):
        for full in _files_under(root, rel_dir, PAGE_SUFFIXES):
            _add_item(items, root, full.relative_to(root).as_posix())


def _collect_spec_and_src(root: Path, items: list[Item]) -> None:
    """Add the citation fields of spec/ and the doc comments of src/."""
    for full in _files_under(root, "spec", (".yaml",)):
        _add_item(items, root, full.relative_to(root).as_posix(), only_fields=CITATION_FIELDS)
    for full in _files_under(root, "src", (".rs",)):
        rel = full.relative_to(root).as_posix()
        comments = [line for line in _read(full) if line.lstrip().startswith(("///", "//!"))]
        if rel not in WORK_NOTES:
            items.append((rel, comments, None, True))


def collect(root: Path) -> list[Item]:
    """Return the list of (path, lines, fields, is_doc) to check, paths relative to root."""
    items: list[Item] = []
    _collect_pages(root, items)
    _collect_spec_and_src(root, items)
    return items


def check(root: Path) -> list[tuple[str, int, str, str]]:
    """Return every problem found under root as (path, line, kind, text)."""
    problems: list[tuple[str, int, str, str]] = []
    for rel, lines, selector, is_doc in collect(root):
        if is_doc:
            for number, line in enumerate(lines, start=1):
                problems.extend(
                    (rel, number, kind, found) for kind, found in violations_in_line(line)
                )
        else:
            _check_lines(rel, lines, problems, only_fields=selector)
    return problems


def self_test() -> int:
    """Check the patterns on known good and bad lines. Return 0 when all pass."""
    failures: list[str] = []

    def expect(label: str, text: str, want_kinds: list[str]) -> None:
        got = [kind for kind, _ in violations_in_line(text)]
        if sorted(got) != sorted(want_kinds):
            failures.append(f"{label}: got {got!r}, want {want_kinds!r}")

    expect("plan row fails", "the value is in the plan row of the work", ["plan row"])
    expect("plan rows fails", "see the plan rows", ["plan row"])
    expect("task name fails", "INTERP-AAA-RATIONAL-APPROXIMATION-RS", ["task name"])
    expect("row before task name fails", "Row INTERP-PAGES-SAY", ["row or task name"])
    expect(
        "task before task name fails",
        "this task (INTERP-FLOATER-HORMANN-RATIONAL-RS)",
        ["row or task name", "task name"],
    )
    expect("COBOL name passes", "call RM-ADD-OK and RM-SUB-OK", [])
    expect("plain words pass", "Spline values and derivatives, see the user guide", [])

    if failures:
        for line in failures:
            print("check_user_text self-test: " + line, file=sys.stderr)
        return 1
    print("check_user_text self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check the repository named by the first argument."""
    if "--self-test" in argv:
        return self_test()
    root = Path(argv[1] if len(argv) > 1 else Path(__file__).resolve().parent.parent).resolve()
    problems = check(root)
    for path, number, kind, text in problems:
        print(f"{path}:{number}: {kind}: {text}", file=sys.stderr)
    if problems:
        print(f"check_user_text: {len(problems)} problem(s)", file=sys.stderr)
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
