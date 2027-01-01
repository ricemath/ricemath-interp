"""Check that the C header declares exactly the rm_ functions exported by a static library.

Usage: python3 -I tools/check_c_exports.py <library> <header> [<header> ...]

Exit 0 when both lists are equal and not empty; exit 1 otherwise (differences, empty list,
or a missing nm tool).
"""

import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

PREFIX = "rm_"


def strip_comments(text: str) -> str:
    """Remove C comments."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", " ", text)


def strip_preprocessor(text: str) -> str:
    """Remove preprocessor lines."""
    out = []
    continued = False
    for line in text.splitlines():
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            out.append("")
        else:
            out.append(line)
    return "\n".join(out)


def strip_linkage_blocks(text: str) -> str:
    """Remove 'extern "C" {' so its declarations count as file level; its '}' is then harmless."""
    return re.sub(r'extern\s+"C"\s*\{', " ", text)


def split_statements(text: str) -> list[str]:
    """Split file-level text at ';' and drop the contents of brace groups."""
    statements = []
    current = []
    brace = 0
    for ch in text:
        if ch == "{":
            brace += 1
            current.append(" ")
        elif ch == "}":
            brace = max(0, brace - 1)
            current.append(" ")
            # A function body ends its statement; a typedef keeps its name up to ';'.
            if brace == 0 and "typedef" not in "".join(current).split():
                statements.append("".join(current))
                current = []
        elif brace == 0:
            if ch == ";":
                statements.append("".join(current))
                current = []
            else:
                current.append(ch)
    return statements


def top_level_text(statement: str) -> str:
    """Return the statement text with parenthesized groups removed (parameters are not names)."""
    out = []
    depth = 0
    for ch in statement:
        if ch == "(":
            if depth == 0:
                out.append("(")
            depth += 1
        elif ch == ")":
            depth = max(0, depth - 1)
            if depth == 0:
                out.append(")")
        elif depth == 0:
            out.append(ch)
    return "".join(out)


def header_names(text: str) -> set[str]:
    """Return the PREFIX function names declared in header text."""
    names = set()
    cleaned = strip_linkage_blocks(strip_preprocessor(strip_comments(text)))
    for statement in split_statements(cleaned):
        words = re.findall(r"\w+", statement)
        if not words or words[0] == "typedef" or "static" in words or "inline" in words:
            continue
        # Names directly before "(" at parenthesis depth 0 of the statement.
        names.update(re.findall(r"\b(" + PREFIX + r"\w*)\s*\(", top_level_text(statement)))
    return names


def exported_names(library: str, *, darwin: bool) -> set[str] | None:
    """Return the PREFIX names the library exports, or None when nm fails."""
    nm = shutil.which("nm")
    if nm is None:
        sys.stderr.write("check_c_exports: nm failed: nm not found\n")
        return None
    try:
        with tempfile.TemporaryDirectory(prefix="check-c-exports-") as tmp:
            (pathlib.Path(tmp) / "lib.a").symlink_to(pathlib.Path(library).resolve())
            result = subprocess.run(
                ["/nm", "-g", "--defined-only", "lib.a"],
                executable=nm,
                cwd=tmp,
                check=True,
                capture_output=True,
                text=True,
            )
    except (OSError, subprocess.CalledProcessError) as error:
        sys.stderr.write(f"check_c_exports: nm failed: {error}\n")
        return None
    names = set()
    for line in result.stdout.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] != "T":
            continue
        name = parts[2]
        if darwin and name.startswith("_"):
            name = name[1:]
        if name.startswith(PREFIX):
            names.add(name)
    return names


def main(argv: list[str]) -> int:
    """Compare the exports of a library with its headers; return the exit code."""
    if len(argv) < 2:
        sys.stderr.write("usage: check_c_exports.py <library> <header>...\n")
        return 1
    library, headers = argv[0], argv[1:]
    exported = exported_names(library, darwin=sys.platform == "darwin")
    if exported is None:
        return 1
    declared = set()
    for header in headers:
        declared |= header_names(pathlib.Path(header).read_text(encoding="utf-8"))
    if not exported or not declared:
        sys.stderr.write(
            f"check_c_exports: empty list: {len(exported)} exported, {len(declared)} declared\n"
        )
        return 1
    status = 0
    for name in sorted(exported - declared):
        print(f"{name}: exported, not in the header")
        status = 1
    for name in sorted(declared - exported):
        print(f"{name}: in the header, not exported")
        status = 1
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
