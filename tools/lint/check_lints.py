"""Check the canonical lint policy and its explicit, shrink-only exception inventory."""

from __future__ import annotations

import argparse
import io
import json
import re
import shutil
import subprocess
import tempfile
import tokenize
import tomllib
from collections import Counter
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

CONFIGS = {
    ".cargo/config.toml": '[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n',
    "tools/lint/clippy.toml": (
        "cognitive-complexity-threshold = 20\ntoo-many-lines-threshold = 80\nto"
        "o-many-arguments-threshold = 8\nallow-unwrap-in-tests = true\nallow-ex"
        "pect-in-tests = true\nallow-panic-in-tests = true\nallow-indexing-slic"
        "ing-in-tests = true\nallow-print-in-tests = true\n"
    ),
    "tools/lint/ruff.toml": (
        'line-length = 100\n\n[lint]\nselect = ["ALL"]\nignore = ["D203", "D213",'
        ' "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "I'
        'NP001", "S101", "T201"]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portabi"
        "lity-*,readability-*,-bugprone-easily-swappable-parameters,-readabil"
        "ity-identifier-length,-readability-magic-numbers,-readability-math-m"
        "issing-parentheses,-readability-uppercase-literal-suffix,-cert-err33"
        "-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHand"
        "ling'\nWarningsAsErrors: '*'\nHeaderFilterRegex: 'capi/'\nCheckOptions:"
        "\n  readability-function-cognitive-complexity.Threshold: 20\n  readabi"
        "lity-function-size.LineThreshold: 80\n"
    ),
    "tools/lint/tsconfig.lint.json": (
        '{\n  "compilerOptions": {\n    "strict": true,\n    "allowJs": true,\n  '
        '  "checkJs": true,\n    "noEmit": true,\n    "noUnusedLocals": true,\n '
        '   "noUnusedParameters": true,\n    "noImplicitReturns": true,\n    "n'
        'oFallthroughCasesInSwitch": true,\n    "exactOptionalPropertyTypes": '
        'true,\n    "noImplicitOverride": true,\n    "target": "es2022",\n    "l'
        'ib": [\n      "es2022",\n      "dom"\n    ],\n    "module": "nodenext",\n'
        '    "moduleResolution": "nodenext",\n    "types": []\n  },\n  "include"'
        ': [\n    "../../wasm/js/*.js",\n    "../../wasm/js/*.d.ts"\n  ]\n}\n'
    ),
}
RUST_LINTS = [
    "rust_2018_idioms",
    "missing_docs",
    "missing_debug_implementations",
    "unreachable_pub",
    "trivial_casts",
    "trivial_numeric_casts",
    "unused_qualifications",
    "unsafe_op_in_unsafe_fn",
]
CLIPPY_LINTS = [
    "all",
    "pedantic",
    "many_single_char_names",
    "allow_attributes",
    "allow_attributes_without_reason",
    "cognitive_complexity",
    "dbg_macro",
    "expect_used",
    "float_cmp_const",
    "indexing_slicing",
    "lossy_float_literal",
    "multiple_unsafe_ops_per_block",
    "panic",
    "print_stderr",
    "print_stdout",
    "std_instead_of_core",
    "todo",
    "undocumented_unsafe_blocks",
    "unimplemented",
    "unreachable",
    "unwrap_used",
]
OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}

SKIP = {"target", ".git", "node_modules", ".codegraph", "__pycache__"}


def files(root: Path) -> Iterator[Path]:
    """Yield project files without traversing build or dependency directories."""
    for child in sorted(root.iterdir()):
        if child.name in SKIP or child.is_symlink():
            continue
        if child.is_dir():
            yield from files(child)
        elif child.is_file():
            yield child


def significant(text: str) -> list[str]:
    """Ignore blank and comment-only configuration lines."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def rust_attributes(text: str) -> Iterator[tuple[str, str, bool]]:
    """Locate attributes, masking comments and string contents before searching."""
    # Mask literals and comments so example text cannot introduce a lint attribute.
    token = re.compile(r'r(#+)?".*?"\1|"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/', re.DOTALL)
    masked = token.sub(lambda match: " " * len(match[0]), text)
    for match in re.finditer(r"#\s*!?\s*\[", masked):
        start = match.end()
        depth = 1
        for end in range(start, len(masked)):
            depth += (masked[end] == "[") - (masked[end] == "]")
            if depth == 0:
                yield text[start:end], masked[start:end], "!" in match[0]
                break


class Policy:
    """Collect diagnostics while validating the independent lint policy rules."""

    def __init__(self, root: Path) -> None:
        """Keep the project root and diagnostics for one validation run."""
        self.root = root
        self.paths = list(files(root))
        self.faults: list[str] = []

    def fault(self, path: str, message: str) -> None:
        """Record a policy violation in the command's diagnostic format."""
        self.faults.append(f"check_lints: {path}: {message}")

    def read(self, name: str) -> str:
        """Read project text, recording inaccessible files as faults."""
        try:
            return (self.root / name).read_text()
        except OSError as error:
            self.fault(name, str(error))
            return ""

    def toml(self, name: str) -> dict:
        """Read a TOML document, recording invalid documents as faults."""
        try:
            return tomllib.loads(self.read(name))
        except tomllib.TOMLDecodeError as error:
            self.fault(name, str(error))
            return {}

    def cargo(self) -> None:
        """Validate workspace lint declarations and the unsafe-code prohibition."""
        cargo = self.toml("Cargo.toml")
        expected = {}
        for group, names in (("rust", RUST_LINTS), ("clippy", CLIPPY_LINTS)):
            expected[group] = {
                name: {"level": "deny", "priority": -1}
                if name in {"rust_2018_idioms", "all", "pedantic"}
                else "allow"
                if name == "many_single_char_names"
                else "deny"
                for name in names
            }
        # Preserve the specified order and one-entry-per-line representation as well.
        cargo_text = self.read("Cargo.toml")
        for group, names in (("rust", RUST_LINTS), ("clippy", CLIPPY_LINTS)):
            match = re.search(
                r"^\[workspace\.lints\." + group + r"\]\s*\n(.*?)(?=^\[|\Z)",
                cargo_text,
                re.MULTILINE | re.DOTALL,
            )
            wanted = []
            for name in names:
                value = expected[group][name]
                literal = (
                    '{ level = "deny", priority = -1 }'
                    if isinstance(value, dict)
                    else json.dumps(value)
                )
                wanted.append(f"{name} = {literal}")
            if match is None or significant(match[1]) != wanted:
                self.fault(
                    "Cargo.toml", f"workspace {group} lint order or text differs from standard v1"
                )
        if cargo.get("workspace", {}).get("lints") != expected:
            self.fault("Cargo.toml", "workspace lint tables differ from standard v1")
        # Check every repository manifest, including future C and wasm workspace crates.
        for path in self.paths:
            if path.name == "Cargo.toml":
                name = path.relative_to(self.root).as_posix()
                data = self.toml(name)
                if "package" in data and data.get("lints") != {"workspace": True}:
                    self.fault(name, "package must inherit workspace lints without local tables")
        if not any(
            re.fullmatch(r"\s*forbid\s*\(\s*unsafe_code\s*\)\s*", masked)
            for _, masked, inner in rust_attributes(self.read("src/lib.rs"))
            if inner
        ):
            self.fault("src/lib.rs", "missing forbid(unsafe_code)")

    def configs(self) -> None:
        """Compare tool configuration with the canonical standard."""
        for name, content in CONFIGS.items():
            actual = self.read(name)
            if name.endswith(".json"):
                try:
                    equal = json.loads(actual) == json.loads(content)
                except json.JSONDecodeError:
                    equal = False
            else:
                equal = significant(actual) == significant(content)
            if not equal:
                self.fault(name, "configuration differs from standard v1")

    def counts(self) -> Counter[str]:
        """Count suppression markers and validate source attributes."""
        counts = Counter()
        for path in self.paths:
            name = path.relative_to(self.root).as_posix()
            if path.suffix not in {
                ".rs",
                ".py",
                ".c",
                ".h",
                ".cpp",
                ".hpp",
                ".js",
                ".mjs",
                ".ts",
                ".go",
            }:
                continue
            text = path.read_text()
            if path.suffix == ".rs":
                for original, masked, _ in rust_attributes(text):
                    if re.search(r"\ballow\s*\(", masked):
                        self.fault(name, "allow attribute is forbidden")
                    for match in re.finditer(r"\bexpect\s*\(", masked):
                        tail = masked[match.end() :]
                        # Match syntax in masked text so comments cannot supply the reason.
                        reason = re.search(r"\breason\s*=", tail.split(")")[0])
                        if reason is None or not original[
                            match.end() + reason.end() :
                        ].lstrip().startswith('"'):
                            self.fault(name, "expect attribute requires a reason string")
                        before = tail[: reason.start()] if reason else tail.split(")")[0]
                        lints = re.findall(r"(?:[A-Za-z_]\w*::)*[A-Za-z_]\w*", before)
                        counts[name] += len(lints)
            if path.suffix == ".py":
                self.python_comments(name, text)
            else:
                counts[name] += len(
                    re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:", text)
                )
        return +counts

    def python_comments(self, name: str, text: str) -> None:
        """Reject Python suppression comments without matching string literals."""
        try:
            comments = tokenize.generate_tokens(io.StringIO(text).readline)
            if any(
                tok.type == tokenize.COMMENT and re.match(r"#\s*noqa\b", tok.string, re.IGNORECASE)
                for tok in comments
            ):
                self.fault(name, "noqa comment is forbidden")
        except (tokenize.TokenError, IndentationError) as error:
            self.fault(name, str(error))

    def baseline(self, counts: Counter[str]) -> int:
        """Check that the exception inventory exactly matches source markers."""
        baseline = {}
        for line in self.read("tools/lint/baseline.txt").splitlines():
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            try:
                name, number = line.split()
                count = int(number)
            except ValueError:
                self.fault("tools/lint/baseline.txt", f"invalid entry: {line}")
                continue
            if name in baseline or count <= 0:
                self.fault("tools/lint/baseline.txt", f"invalid entry: {line}")
                continue
            baseline[name] = count
        for name in sorted(counts.keys() | baseline.keys()):
            if counts.get(name, 0) != baseline.get(name, 0):
                self.fault(
                    name,
                    f"exception count {counts.get(name, 0)} "
                    f"differs from baseline {baseline.get(name, 0)}",
                )
        return sum(baseline.values())

    def ruff(self, *, use_ruff: bool) -> None:
        """Validate the Python baseline and compare it with installed Ruff."""
        ruff = self.toml("tools/lint/ruff-baseline.toml")
        ignores = ruff.get("lint", {}).get("extend-per-file-ignores", {})
        if (
            set(ruff) != {"extend", "lint"}
            or ruff.get("extend") != "ruff.toml"
            or ruff.get("lint") != {"extend-per-file-ignores": ignores}
        ):
            self.fault(
                "tools/lint/ruff-baseline.toml", "only extend and per-file ignores are permitted"
            )
        pairs = set()
        for name, codes in ignores.items():
            if not isinstance(codes, list) or not codes or len(codes) != len(set(codes)):
                self.fault("tools/lint/ruff-baseline.toml", f"invalid codes for {name}")
                continue
            pairs.update((name, code) for code in codes)
        executable = shutil.which("ruff")
        if use_ruff and executable:
            python_files = [
                str(path.relative_to(self.root))
                for path in self.paths
                if path.suffix == ".py"
                and path.relative_to(self.root).parts[0] in {"tools", "tests"}
            ]
            # Use the resolved Ruff executable and separate arguments, without a shell.
            result = subprocess.run(
                [
                    executable,
                    "check",
                    "--config",
                    "tools/lint/ruff.toml",
                    "--output-format",
                    "json",
                    *python_files,
                ],
                cwd=self.root,
                capture_output=True,
                text=True,
                check=False,
            )
            if result.returncode not in {0, 1}:
                self.fault("tools/lint/ruff-baseline.toml", f"ruff check failed: {result.stderr}")
                return
            try:
                actual = {
                    (Path(item["filename"]).relative_to(self.root).as_posix(), item["code"])
                    for item in json.loads(result.stdout)
                }
                if actual != pairs:
                    self.fault(
                        "tools/lint/ruff-baseline.toml",
                        f"ruff pairs differ: missing {sorted(actual - pairs)}, "
                        f"stale {sorted(pairs - actual)}",
                    )
            except (ValueError, KeyError, TypeError) as error:
                self.fault("tools/lint/ruff-baseline.toml", f"ruff check failed: {error}")


def check(root: Path, *, use_ruff: bool = True) -> tuple[list[str], int]:
    """Return all policy faults, together with the number of listed exceptions."""
    policy = Policy(root)
    policy.cargo()
    policy.configs()
    count = policy.baseline(policy.counts())
    policy.ruff(use_ruff=use_ruff)
    return policy.faults, count


def self_test(root: Path) -> list[str]:
    """Prove a clean copy passes and each independent policy mutation fails."""
    with tempfile.TemporaryDirectory(prefix="interp-lint-") as temporary:
        copy = Path(temporary) / "repo"
        shutil.copytree(root, copy, ignore=shutil.ignore_patterns(*SKIP), symlinks=True)
        faults, _ = check(copy)
        if faults:
            return faults
        mutations = [
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: (
                    text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
        ]
        mutations.extend(
            [
                (
                    "src/lib.rs",
                    lambda text: (
                        text + "\n#[cfg_attr(test, allow(dead_code))]\nfn lint_probe() {}\n"
                    ),
                ),
                ("src/lib.rs", lambda text: text + "\n#[expect(dead_code)]\nfn lint_probe() {}\n"),
                (
                    "src/grid.rs",
                    lambda text: text.replace(
                        'reason = "lint standard v1 baseline: refactory clears it"',
                        '/* reason = "lint standard v1 baseline: refactory clears it" */',
                    ),
                ),
                (
                    "src/lib.rs",
                    lambda text: text.replace("#![forbid(unsafe_code)]", "#[forbid(unsafe_code)]"),
                ),
                (
                    "src/lib.rs",
                    lambda text: text.replace(
                        "#![forbid(unsafe_code)]", "// #![forbid(unsafe_code)]"
                    ),
                ),
                (
                    "Cargo.toml",
                    lambda text: text.replace("workspace = true", "workspace = false", 1),
                ),
                (
                    "tools/lint/clippy.toml",
                    lambda text: text.replace("threshold = 20", "threshold = 21"),
                ),
                (
                    "tools/lint/tsconfig.lint.json",
                    lambda text: text.replace('"strict": true', '"strict": false'),
                ),
                ("tools/lint/check_lints.py", lambda text: text + "\n# noqa: E501\n"),
                ("tools/lint/baseline.txt", lambda text: text + "src/absent.rs 1\n"),
                (
                    "tools/lint/ruff-baseline.toml",
                    lambda text: text + '\n[lint]\nignore = ["ALL"]\n',
                ),
            ]
        )
        for name, mutate in mutations:
            path = copy / name
            original = path.read_text()
            path.write_text(mutate(original))
            faults, _ = check(copy, use_ruff=False)
            path.write_text(original)
            if not faults:
                return [f"check_lints: {name}: self-test mutation was accepted"]
    return []


def main() -> int:
    """Run policy validation, optionally followed by isolated mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    faults, count = check(root)
    if not faults and args.self_test:
        faults = self_test(root)
    if faults:
        print("\n".join(faults))
        return 1
    print(f"lint standard v1: ok, {count} baseline exceptions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
