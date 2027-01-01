"""Gate check for GitHub Actions pins.

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit aef6c9b6 (which does not
exist upstream), or when a `uses: owner/repo@<ref>` line has a ref that is not a 40-character
lowercase hex commit. Offline: it reads only the workflow files.

Usage: python3 -I tools/check_action_pins.py [--self-test | WORKFLOW_DIR]
"""

import re
import sys
from pathlib import Path

BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_SHA = "7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*['\"]?([^\s'\"#]+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
LOCAL_PREFIXES = ("./", "docker://")


def problems(name: str, text: str) -> list[str]:
    """Return one message per bad pin or ref in the text of one workflow file."""
    found = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            found.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish pins aef6c9b6, "
                f"which does not exist; use {GOOD_PYPI_SHA} (v1.14.3)"
            )
        match = USES.match(line)
        if not match:
            continue
        ref = match.group(1)
        if ref.startswith(LOCAL_PREFIXES) or "@" not in ref:
            continue
        sha = ref.rsplit("@", 1)[1]
        if not FULL_SHA.match(sha):
            found.append(
                f"{name}:{number}: uses {ref}: the ref must be a 40-character lowercase hex commit"
            )
    return found


def self_test() -> list[str]:
    """Run the three self-test cases; return the failure messages (empty when all pass)."""
    bad = "    steps:\n      - uses: " + BAD_PYPI_PIN + " # v1.14.3\n"
    short = "      - uses: actions/checkout@3d3c42e\n"
    good = (
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
        "      - uses: pypa/gh-action-pypi-publish@" + GOOD_PYPI_SHA + " # v1.14.3\n"
    )
    cases = [
        ("bad pin", bad, True),
        ("short sha", short, True),
        ("correct file", good, False),
    ]
    failures = []
    for label, text, expect_failure in cases:
        found = problems("case.yml", text)
        if bool(found) != expect_failure:
            failures.append(f"self-test failed: {label}: {found}")
        elif expect_failure and not all(item.startswith("case.yml:") for item in found):
            failures.append(f"self-test failed: {label} does not name the line")
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test (--self-test) or check every workflow file in a directory."""
    if argv[1:] == ["--self-test"]:
        failures = self_test()
        for item in failures:
            print(f"action pins: {item}", file=sys.stderr)
        if failures:
            return 1
        print("action pins: self-test ok")
        return 0
    directory = Path(argv[1] if len(argv) > 1 else ".github/workflows")
    files = sorted(list(directory.glob("*.yml")) + list(directory.glob("*.yaml")))
    found = []
    for path in files:
        found.extend(problems(str(path), path.read_text(encoding="utf-8")))
    for item in found:
        print(f"action pins: {item}", file=sys.stderr)
    if found:
        return 1
    print(f"action pins: {len(files)} workflow file(s) pinned by full commit hash")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
