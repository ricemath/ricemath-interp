#!/usr/bin/env python3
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


def problems(name, text):
    found = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            found.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish pins aef6c9b6, which does not exist; "
                f"use {GOOD_PYPI_SHA} (v1.14.3)"
            )
        match = USES.match(line)
        if not match:
            continue
        ref = match.group(1)
        if ref.startswith("./") or ref.startswith("docker://") or "@" not in ref:
            continue
        sha = ref.rsplit("@", 1)[1]
        if not FULL_SHA.match(sha):
            found.append(f"{name}:{number}: uses {ref}: the ref must be a 40-character lowercase hex commit")
    return found


def self_test():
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
    for label, text, expect_failure in cases:
        found = problems("case.yml", text)
        if bool(found) != expect_failure:
            raise SystemExit(f"action pins: self-test failed: {label}: {found}")
        if expect_failure and not any("case.yml:" in item for item in found):
            raise SystemExit(f"action pins: self-test failed: {label} does not name the line")
    print("action pins: self-test ok")


def main(argv):
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    directory = Path(argv[1] if len(argv) > 1 else ".github/workflows")
    files = sorted(list(directory.glob("*.yml")) + list(directory.glob("*.yaml")))
    found = []
    for path in files:
        found.extend(problems(str(path), path.read_text(encoding="utf-8")))
    if found:
        for item in found:
            print(f"action pins: {item}", file=sys.stderr)
        return 1
    print(f"action pins: {len(files)} workflow file(s) pinned by full commit hash")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
