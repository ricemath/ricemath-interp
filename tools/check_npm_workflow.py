"""Gate check: the npm workflow publishes only on purpose.

Rules for .github/workflows/npm.yml:
  1. A line that runs `npm publish` without `--dry-run` sits in a job that cannot run on
     workflow_dispatch: the job has an `if:` that requires a tag (github.ref_type == 'tag').
  2. A job that publishes has `environment: npm`.
  3. The tag pattern is npm-v*.
  4. A step checks that the tag is npm-v plus the version of wasm/js/package.json.
  5. Every `uses:` line is pinned by a 40-character commit sha with a version comment.
  6. Every `npm install -g npm@...` pins an exact 11.x version, 11.5.1 or later.

Standard library only. Run with --self-test to check that each rule rejects a bad file
and accepts a good one. Without a path, the check reads .github/workflows/npm.yml.
"""

import pathlib
import re
import sys

DEFAULT = ".github/workflows/npm.yml"
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
IF_LINE = re.compile(r"^    if:\s*(.*)$")
ENV_INLINE = re.compile(r"^    environment:\s*(\S.*)$")
ENV_OPEN = re.compile(r"^    environment:\s*$")
ENV_NAME = re.compile(r"^      name:\s*(\S+)\s*$")
TAGS = re.compile(r"^    tags:\s*(.*)$")
PUBLISH = re.compile(r"\bnpm\s+publish\b")
UNPINNED_NPM = re.compile(r"\bnpm\s+install\s+-g\s+npm@(\S*)")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PINNED = re.compile(r"^\s*(?:-\s+)?uses:\s*\S+@[0-9a-f]{40}\s+# v\S+\s*$")
TAG_CHECK = re.compile(r'expected="npm-v\$\{version\}"')
PACKAGE_VERSION = re.compile(r"package\.json")


def job_blocks(lines: list[str]) -> list[tuple[str, int, int]]:
    """Return (name, first_line, last_line) for each job under jobs:, as 1-based numbers."""
    blocks = []
    in_jobs = False
    current = None
    for number, line in enumerate(lines, 1):
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if in_jobs and re.match(r"^\S", line):
            in_jobs = False
        if not in_jobs:
            continue
        found = JOB.match(line)
        if found:
            if current:
                blocks.append((current[0], current[1], number - 1))
            current = (found.group(1), number)
    if current:
        blocks.append((current[0], current[1], len(lines)))
    return blocks


def job_settings(lines: list[str], first: int, last: int) -> tuple[str, str]:
    """Return the if: value and the environment name of the job that spans first..last."""
    if_value = ""
    env_value = ""
    for n in range(first, last + 1):
        m = IF_LINE.match(lines[n - 1])
        if m:
            if_value = m.group(1)
        m = ENV_INLINE.match(lines[n - 1])
        if m:
            env_value = m.group(1).strip()
        if ENV_OPEN.match(lines[n - 1]) and n < len(lines):
            m = ENV_NAME.match(lines[n])
            if m:
                env_value = m.group(1)
    return if_value, env_value


def publish_errors(name: str, lines: list[str]) -> list[str]:
    """Rules 1 and 2: each publish line sits in a tag-only job with environment: npm."""
    errors = []
    blocks = job_blocks(lines)
    for number, line in enumerate(lines, 1):
        if not PUBLISH.search(line) or "--dry-run" in line:
            continue
        job, first, last = next(
            (b for b in blocks if b[1] <= number <= b[2]), ("", 1, len(lines))
        )
        if_value, env_value = job_settings(lines, first, last)
        if "github.ref_type == 'tag'" not in if_value:
            errors.append(
                f"{name}: line {number}: npm publish without --dry-run can run on "
                f"workflow_dispatch (job {job} needs an if: with github.ref_type == 'tag')"
            )
        if env_value != "npm":
            errors.append(
                f"{name}: line {number}: npm publish needs a job with environment: npm "
                f"(job {job})"
            )
    return errors


def tag_errors(name: str, lines: list[str]) -> list[str]:
    """Rules 3 and 4: the tag pattern and the tag/version check."""
    errors = []
    tag_lines = [(n, m.group(1)) for n, line in enumerate(lines, 1) if (m := TAGS.match(line))]
    if not any(value.strip() in ("['npm-v*']", '["npm-v*"]', "npm-v*") for _, value in tag_lines):
        line_no = tag_lines[0][0] if tag_lines else 1
        errors.append(f"{name}: line {line_no}: the tag pattern must be npm-v*")
    if not any(TAG_CHECK.search(line) for line in lines) or not any(
        PACKAGE_VERSION.search(line) for line in lines
    ):
        errors.append(
            f"{name}: the tag/version check is missing: the tag must be npm-v plus the version "
            "of wasm/js/package.json"
        )
    return errors


def pin_errors(name: str, lines: list[str]) -> list[str]:
    """Rules 5 and 6: actions pinned by full sha, npm pinned to an exact 11.x version."""
    errors = []
    for number, line in enumerate(lines, 1):
        if USES.match(line) and not PINNED.match(line):
            errors.append(
                f"{name}: line {number}: action is not pinned by a 40-character sha: "
                f"{line.strip()}"
            )
        for m in UNPINNED_NPM.finditer(line):
            match = re.fullmatch(r"11\.(\d+)\.(\d+)", m.group(1))
            if not match or (int(match.group(1)), int(match.group(2))) < (5, 1):
                errors.append(
                    f"{name}: line {number}: npm must be an exact 11.x version, 11.5.1 or later"
                )
    return errors


def check(name: str, text: str) -> list[str]:
    """Return one error per broken rule, each naming the file and the line (empty when good)."""
    lines = text.splitlines()
    return publish_errors(name, lines) + tag_errors(name, lines) + pin_errors(name, lines)


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm install -g npm@11.5.1
      - name: Check the tag
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          expected="npm-v${version}"
          if [ "$TAG" != "$expected" ]; then exit 1; fi
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    needs: build
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""

PUBLISH_IF = "if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')"


def expect(failures: list[str], label: str, text: str, fragment: str | None) -> None:
    """Record a failure when the check result for text does not match the expected fragment."""
    found = check("bad.yml", text)
    if fragment is None:
        if found:
            failures.append(f"{label}: good file rejected: {found}")
    elif not any(fragment in error for error in found):
        failures.append(f"{label}: expected an error with {fragment!r}, got {found}")


def self_test() -> list[str]:
    """Return the failures of the rules on known good and bad files (empty when all work)."""
    failures: list[str] = []
    expect(failures, "good file", GOOD, None)
    expect(
        failures,
        "publish on dispatch",
        GOOD.replace(PUBLISH_IF, "if: always()"),
        "can run on workflow_dispatch",
    )
    expect(
        failures,
        "publish without dry run in build job",
        GOOD.replace(
            "        run: npm publish --dry-run --access public",
            "        run: npm publish --access public",
        ),
        "npm publish without --dry-run",
    )
    expect(
        failures,
        "publish job without environment",
        GOOD.replace("    environment: npm\n", ""),
        "environment: npm",
    )
    expect(
        failures,
        "tag pattern",
        GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
        "the tag pattern must be npm-v*",
    )
    expect(
        failures,
        "tag check missing",
        GOOD.replace('          expected="npm-v${version}"\n', "").replace(
            'if [ "$TAG" != "$expected" ]; then exit 1; fi', "true"
        ),
        "tag/version check is missing",
    )
    expect(
        failures,
        "unpinned action",
        GOOD.replace(
            "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
            "actions/checkout@v4",
        ),
        "not pinned by a 40-character sha",
    )
    expect(
        failures,
        "old npm version",
        GOOD.replace("npm@11.5.1", "npm@11"),
        "exact 11.x version",
    )
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test with --self-test, otherwise check the workflow file given."""
    if argv[1:] == ["--self-test"]:
        failures = self_test()
        for failure in failures:
            print(f"check_npm_workflow: self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        print("check_npm_workflow: self-test passed")
        return 0
    path = argv[1] if len(argv) > 1 else DEFAULT
    try:
        text = pathlib.Path(path).read_text(encoding="utf-8")
    except OSError as error:
        print(f"check_npm_workflow: {error}", file=sys.stderr)
        return 1
    errors = check(path, text)
    for error in errors:
        print(f"check_npm_workflow: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_npm_workflow: {path} passed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
