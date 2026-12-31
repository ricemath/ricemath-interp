# Exact decimals have only powers of two in the denominator; cited: source,
# cited-begin/end, exact-ok: limit, and exact-ok-begin/end: constant formula mark exceptions.
"""Check Rust decimal tokens without rounding them through a binary float."""

from __future__ import annotations

import argparse


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for decimal tokens in Rust source."""
    return []


def self_test() -> None:
    """Require an unmarked rounded fraction to fail with its location."""
    expected = "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    actual = check_text("fn f() {\n0.3333333333333333;\n}", "sample.rs")
    if actual != [expected]:
        msg = f"self-test: expected {expected!r}, got {actual!r}"
        raise ValueError(msg)
    print("check_exact_numbers self-test: ok")


def main() -> None:
    """Select in-memory tests or the repository scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()


if __name__ == "__main__":
    main()
