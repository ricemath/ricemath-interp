"""Check sections on explicit `pub fn` items in src/**/*.rs (stdlib only).

Run from any directory with python3 -I tools/lint/check_fn_docs.py.
The --stdin PATH mode checks source from stdin for the Rust regression tests.
Trait declarations (implicit visibility) and restricted pub(...) items are not
`pub fn` items. This is a lexical check, not a Rust macro expander or type resolver.
"""

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKEN = re.compile(
    r'//[^\n]*|/\*|(?:br|cr|r)(?P<hash>\#*)".*?"(?P=hash)'
    r'|(?:b|c)?"(?:\\.|[^"\\])*"'
    r"|(?:b)?'(?:\\.|[^'\\\n])'|[A-Za-z_]\w*|->|\S",
    re.DOTALL,
)


def tokens(source: str) -> list[tuple[str, int]]:
    """Keep doc comments and token offsets; discard comments and string contents."""
    result = []
    offset = 0
    while match := TOKEN.search(source, offset):
        value = match.group()
        offset = match.end()
        if value == "/*":
            depth = 1
            while depth and offset < len(source):
                nested = re.search(r"/\*|\*/", source[offset:])
                if nested is None:
                    offset = len(source)
                    break
                depth += 1 if nested.group() == "/*" else -1
                offset += nested.end()
            continue
        if value.startswith("//"):
            if value.startswith("///") and not value.startswith("////"):
                result.append((value, match.start()))
            continue
        # Literal contents must never look like declarations or signature tokens.
        if '"' in value or (value.startswith("'") and len(value) > 1):
            value = "<literal>"
        result.append((value, match.start()))
    return result


def preceding_docs(items: list[tuple[str, int]], index: int) -> list[str]:
    """Collect the attached /// block, stepping over outer attributes."""
    docs = []
    index -= 1
    while index >= 0:
        value = items[index][0]
        if value.startswith("///"):
            docs.append(value[3:].strip())
            index -= 1
        elif value == "]":
            depth = 1
            index -= 1
            while index >= 0 and depth:
                value = items[index][0]
                depth += (value == "]") - (value == "[")
                index -= 1
            if index < 0 or items[index][0] != "#":
                break
            index -= 1
        else:
            break
    return list(reversed(docs))


def headings(docs: list[str]) -> set[str]:
    """Ignore Markdown fenced examples when finding top-level headings."""
    found = set()
    fence = None
    for line in docs:
        marker = re.match(r"(`{3,}|~{3,})", line)
        if marker:
            run = marker.group()
            if fence is None:
                fence = run
            elif run[0] == fence[0] and len(run) >= len(fence):
                fence = None
        elif fence is None:
            heading = re.fullmatch(r"# (Usage|Examples|See also|Errors)\s*(?:#+)?", line)
            if heading:
                found.add(heading[1])
    return found


def returns_result(items: list[tuple[str, int]], index: int) -> bool:
    """Inspect the return type, excluding argument types and where clauses."""
    # Find the argument list after optional generic parameters.
    angle = 0
    while index < len(items):
        value = items[index][0]
        if value == "(" and angle == 0:
            break
        angle += (value == "<") - (value == ">")
        index += 1
    depth = 1
    index += 1
    while index < len(items) and depth:
        value = items[index][0]
        depth += (value == "(") - (value == ")")
        index += 1
    if index >= len(items) or items[index][0] != "->":
        return False
    index += 1
    result = []
    while index < len(items) and items[index][0] not in ("<", "{", ";", "where"):
        result.append(items[index][0])
        index += 1
    return re.fullmatch(r"(?:(?:[A-Za-z_]\w*)?::)*Result", "".join(result)) is not None


def check_source(source: str, path: str | Path) -> tuple[list[str], int]:
    """Return diagnostics and the number of explicit public functions checked."""
    items = tokens(source)
    errors = []
    count = 0
    for index, (value, offset) in enumerate(items):
        if value != "pub":
            continue
        cursor = index + 1
        while cursor < len(items) and items[cursor][0] in (
            "const",
            "async",
            "unsafe",
            "extern",
            "<literal>",
        ):
            cursor += 1
        if cursor >= len(items) or items[cursor][0] != "fn":
            continue
        count += 1
        required = ["Usage", "Examples", "See also"]
        if returns_result(items, cursor + 2):
            required.append("Errors")
        found = headings(preceding_docs(items, index))
        missing = [f"# {section}" for section in required if section not in found]
        if missing:
            line = source.count("\n", 0, offset) + 1
            name = items[cursor + 1][0]
            errors.append(f"{path}:{line}: {name}: missing {', '.join(missing)}")
    return errors, count


def main() -> int:
    """Check selected sources and return the diagnostic exit status."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stdin", metavar="PATH", help="check stdin with this diagnostic path")
    args = parser.parse_args()
    errors = []
    count = 0
    sources = (
        [(args.stdin, sys.stdin.read())]
        if args.stdin
        else [
            (path.relative_to(ROOT), path.read_text(encoding="utf-8"))
            for path in sorted((ROOT / "src").rglob("*.rs"))
            # Generated forms inherit the documentation of their plain functions.
            if "generated" not in path.relative_to(ROOT / "src").parts
        ]
    )
    for path, source in sources:
        found, checked = check_source(source, path)
        errors.extend(found)
        count += checked
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print(f"check_fn_docs: {count} public functions, all required sections present")
    return 0


if __name__ == "__main__":
    sys.exit(main())
