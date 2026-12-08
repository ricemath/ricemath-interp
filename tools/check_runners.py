"""Gate check: no workflow file names a macOS runner that GitHub retired.

GitHub retired macos-13 and macos-14. A job on macos-13 never gets a runner and a job on
macos-14 stops with "configuration not supported". Use macos-15-intel (x86_64) and macos-15
(arm64). Run with --self-test to check that the rule rejects a bad file and accepts a good one.
"""

import pathlib
import re
import sys

WORKFLOWS = pathlib.Path(".github/workflows")
RETIRED = re.compile(r"\bmacos-1[34]\b")


def check(name: str, text: str) -> list[str]:
    """Return one error for each line of the text that names a retired runner."""
    return [
        f"{name}: line {number}: retired macOS runner (use macos-15-intel or macos-15)"
        for number, line in enumerate(text.splitlines(), 1)
        if RETIRED.search(line)
    ]


def self_test() -> list[str]:
    """Return the failures of the rule on known good and bad lines (empty when it works)."""
    bad = (
        "          - { os: macos-13, target: x86_64 }",
        "          - { os: macos-14, target: aarch64 }",
        "runs-on: macos-13",
    )
    good = (
        "          - { os: macos-15-intel, target: x86_64 }",
        "          - { os: macos-15, target: aarch64 }",
        "runs-on: macos-latest",
        "name: macos-130",
    )
    failures = [f"retired runner not rejected: {x!r}" for x in bad if not check("t.yml", x)]
    failures += [f"current runner rejected: {x!r}" for x in good if check("t.yml", x)]
    return failures


def main() -> int:
    """Check every workflow file, or run the self-test with --self-test."""
    if "--self-test" in sys.argv[1:]:
        failures = self_test()
        for failure in failures:
            print(f"check_runners self-test: {failure}", file=sys.stderr)
        if not failures:
            print("check_runners self-test: retired runners rejected, current runners accepted")
        return 1 if failures else 0
    paths = sorted([*WORKFLOWS.glob("*.yml"), *WORKFLOWS.glob("*.yaml")])
    errors = [e for path in paths for e in check(str(path), path.read_text(encoding="utf-8"))]
    for error in errors:
        print(f"gate: ERROR: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
