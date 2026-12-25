#!/usr/bin/env python3
"""Check that a C header and the exported rm_ functions of a static library agree.

Usage: python3 -I tools/check_c_exports.py <library.a> <header.h> [<header.h> ...]

Standard library only. Exports come from `nm -g --defined-only`: each symbol of type T
whose name starts with rm_ (on macOS, with one leading underscore removed). Declarations
come from the headers: comments, preprocessor lines and typedef statements are removed,
and a name is a declaration when it starts with rm_, is directly before "(" and sits at
parenthesis depth 0 of a file-level statement. Parameters, function pointer fields, macros
and static functions are not declarations.

Exit 0 when both lists are non-empty and equal. Exit 1 otherwise, printing each name that
is in one list only.
"""

import platform
import re
import subprocess
import sys


def export_names(library):
    """Return the set of rm_ names exported by the library, read with nm."""
    try:
        out = subprocess.run(
            ["nm", "-g", "--defined-only", library],
            check=True,
            capture_output=True,
            text=True,
        ).stdout
    except (OSError, subprocess.CalledProcessError) as error:
        raise SystemExit(f"check_c_exports: cannot run nm on {library}: {error}") from None
    names = set()
    for line in out.splitlines():
        fields = line.split()
        if len(fields) != 3 or fields[1] != "T":
            continue
        name = fields[2]
        if platform.system() == "Darwin" and name.startswith("_"):
            name = name[1:]
        if name.startswith("rm_"):
            names.add(name)
    return names


def strip_comments(text):
    """Remove block and line comments; keep newlines so that lines stay separate."""
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", "", text)


def strip_preprocessor(text):
    """Remove preprocessor lines, including their backslash continuations."""
    lines = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            lines.append("")
        else:
            lines.append(line)
    return "\n".join(lines)


def _block_step(stack: list[str], char: str) -> bool:
    """Update the brace stack for one character inside a block; True when the outer block closes."""
    if char == "{":
        stack.append("block")
    elif char == "}":
        stack.pop()
        return "block" not in stack
    return False


def file_level_statements(text):
    """Yield (statement, is_function_body) for each file-level statement of the text.

    Braces opened by extern "C" are transparent. Any other brace block is skipped with
    its content, which removes struct bodies, enum bodies and function bodies.
    """
    stack = []  # entries: "transparent" or "block"
    current = []
    paren = 0
    for char in text:
        if "block" in stack:
            if _block_step(stack, char):
                yield "".join(current), True
                current = []
            continue
        if char == "{":
            if "".join(current).strip() == 'extern "C"':
                stack.append("transparent")
                current = []
            else:
                stack.append("block")
                paren = 0
        elif char == "}":
            del stack[-1:]
            current = []
        elif char in "()":
            paren += 1 if char == "(" else -1
            current.append(char)
        elif char == ";" and paren == 0:
            yield "".join(current), False
            current = []
        else:
            current.append(char)
    # Unterminated trailing text is not a declaration; it is dropped.


def header_names(text):
    """Return the set of rm_ names declared at file level in one header text."""
    text = strip_preprocessor(strip_comments(text))
    names = set()
    for statement, _ in file_level_statements(text):
        if re.search(r"\btypedef\b", statement) or re.search(r"\bstatic\b", statement):
            continue
        for match in re.finditer(r"\b(rm_\w+)\s*\(", statement):
            depth = statement[: match.start()].count("(") - statement[: match.start()].count(")")
            if depth == 0:
                names.add(match.group(1))
    return names


def main(argv):
    if len(argv) < 2:
        print("usage: check_c_exports.py <library.a> <header.h> [<header.h> ...]", file=sys.stderr)
        return 1
    library, headers = argv[0], argv[1:]
    exported = export_names(library)
    declared = set()
    for header in headers:
        try:
            with open(header, encoding="utf-8") as handle:
                declared |= header_names(handle.read())
        except OSError as error:
            print(f"check_c_exports: cannot read {header}: {error}", file=sys.stderr)
            return 1
    if not exported:
        print(f"check_c_exports: no rm_ function is exported by {library}", file=sys.stderr)
        return 1
    if not declared:
        print("check_c_exports: no rm_ declaration is found in the headers", file=sys.stderr)
        return 1
    failed = False
    for name in sorted(exported - declared):
        print(f"{name}: exported, not in the header")
        failed = True
    for name in sorted(declared - exported):
        print(f"{name}: in the header, not exported")
        failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
