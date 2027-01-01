# Exact decimals have only powers of two in the denominator; cited: source,
# cited-begin/end, exact-ok: limit, and exact-ok-begin/end: constant formula mark exceptions.
"""Check Rust decimal tokens without rounding them through a binary float."""

from __future__ import annotations

import argparse
import re
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEXEME = re.compile(
    r"(?P<line>//[^\n]*)|(?P<block>/\*)"
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)".*?"(?P=hashes))'
    r'|(?P<string>(?:b|c)?"(?:\\.|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<word>[^\W\d]\w*)|(?P<other>.)",
    re.DOTALL,
)
NUMBER = re.compile(
    r"(?P<word>[^\W\d]\w*)|(?P<base>0[xob][\w]+)"
    r"|(?P<number>[0-9][0-9_]*(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?[0-9_]*[0-9][0-9_]*)?(?:f(?:32|64)|[ui](?:8|16|32|64|128|size))?)",
)
MARK = re.compile(r"(cited|exact-ok)(-begin)?:\s*(.*)")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    position = start + 2
    while depth and position < len(text):
        pair = text[position : position + 2]
        if pair == "/*":
            depth += 1
            position += 2
        elif pair == "*/":
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def code_and_comments(text: str) -> tuple[str, dict[int, str]]:
    """Mask comments and literals while preserving columns and line numbers."""
    pieces: list[str] = []
    comments: dict[int, str] = {}
    position, line = 0, 1
    while position < len(text):
        match = LEXEME.match(text, position)
        if match is None:
            msg = "lexer did not advance"
            raise ValueError(msg)
        kind = match.lastgroup
        end = block_end(text, position) if kind == "block" else match.end()
        token = text[position:end]
        if kind == "line":
            comments[line] = token[2:].strip()
        if kind in {"line", "block", "raw", "string", "char"}:
            token = re.sub(r"[^\n]", " ", token)
        pieces.append(token)
        line += token.count("\n")
        position = end
    return "".join(pieces), comments


def decimal_literals(code: str) -> list[str]:
    """Extract decimal number tokens, excluding identifiers and tuple indices."""
    result: list[str] = []
    for match in NUMBER.finditer(code):
        if match.lastgroup != "number":
            continue
        start = match.start()
        prefix = code[:start].rstrip()
        if prefix.endswith(".") and not prefix.endswith(".."):
            continue
        token = match.group()
        if "." in token or re.search(r"[eE][+-]?[0-9_]*[0-9]|f(?:32|64)$", token):
            result.append(token)
    return result


def is_exact(literal: str) -> bool:
    """Test a decimal's reduced denominator using integer arithmetic only."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def update_marks(comment: str, active: set[str]) -> tuple[bool, str]:
    """Apply line and region marks and reject marks with an empty explanation."""
    if comment in {"cited-end", "exact-ok-end"}:
        active.discard(comment.removesuffix("-end"))
    match = MARK.fullmatch(comment)
    if match is None:
        return bool(active), ""
    name, begin, reason = match.groups()
    if not reason.strip():
        return False, f"mark {name}{begin or ''}: requires text"
    if begin:
        active.add(name)
    return True, ""


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics before the first test-only Rust section."""
    code, comments = code_and_comments(text)
    active: set[str] = set()
    errors: list[str] = []
    for line, content in enumerate(code.splitlines(), 1):
        if content.strip() == "#[cfg(test)]":
            break
        marked, error = update_marks(comments.get(line, ""), active)
        if error:
            errors.append(f"{path}:{line}: {error}")
        errors.extend(
            f"{path}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in decimal_literals(content)
            if not marked and not is_exact(literal)
        )
    return errors


def passing_cases() -> tuple[str, ...]:
    """List every passing form required by the work packet and lexer edge cases."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000; 1usize; 2isize; 3_u128",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        '/* 0.1 /* nested 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        r"'x'; '\\'; '\''; '\u{31}'; b'1'; 0.5",
        'br##"0.1 " // cited: no"##; c"0.1"; cr#"0.1"#',
        '"escaped \\"; 0.5',
        '"first\n#[cfg(test)]\nlast"; 0.5',
        "/* // cited: */ 0.5; 0xff_u32; 0o7usize; 0b1u8",
        "1.; 1_f64; 1_000.5_f64; 1E+3; 1e_3; 125e-_3",
        "// cited-begin: source\n// exact-ok-begin: formula\n// cited-end\n0.1",
    )


def failing_cases() -> tuple[str, ...]:
    """List every rejected form required by the work packet and masking traps."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "1e-_7",
        "1e-7_f64",
        "1e-7f32",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.1",
        "0.1; // cited:   ",
        '"// cited: source"; 0.1',
        "/* #[cfg(test)] */\n0.1",
        '"#[cfg(test)]";\n0.1',
        "fn f<'a>() { 0.1; }",
        "1..0.1",
        'r#"0.3"#; 0.1',
        "/* outer /* inner */ 0.3 */ 0.1",
        "0.1; /* // cited: source */",
    )


def require_equal(actual: object, expected: object) -> None:
    """Fail a self-test with both values, even when Python assertions are disabled."""
    if actual != expected:
        msg = f"self-test: expected {expected!r}, got {actual!r}"
        raise ValueError(msg)


def self_test() -> None:
    """Check all required forms in memory, independent of the scope file."""
    expected = "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    require_equal(check_text("fn f() {\n0.3333333333333333;\n}", "sample.rs"), [expected])
    for text in passing_cases():
        require_equal((text, check_text(text, "sample.rs")), (text, []))
    for text in failing_cases():
        require_equal((text, bool(check_text(text, "sample.rs"))), (text, True))
    require_equal(
        check_text("// cited-begin: source\n0.1\n// cited-end\n0.1", "sample.rs"),
        ["sample.rs:4: literal 0.1 is not exact; use a fraction or mark"],
    )
    require_equal(decimal_literals("pair.0 + pair.1.0; 1..2; 1.max(2); 3u8"), [])
    require_equal(decimal_literals("3f64 + 2_f32 + 1_000.5"), ["3f64", "2_f32", "1_000.5"])
    print("check_exact_numbers self-test: ok")


def check_scope() -> list[str]:
    """Read only the named repository files, diagnosing missing paths as errors."""
    errors: list[str] = []
    for name in (ROOT / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name:
            continue
        path = ROOT / name
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
            continue
        errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Select in-memory tests or validate the repository scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    try:
        if args.self_test:
            self_test()
            return 0
        errors = check_scope()
    except (OSError, ValueError) as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
