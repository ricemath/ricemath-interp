#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"${installed}"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports golangci-lint java javac javadoc node perl perlcritic perltidy podchecker prove ruff rustup staticcheck tsc; do
  require_tool "$tool"
done
require_target thumbv7em-none-eabihf
require_target wasm32-unknown-unknown
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MFFI::Platypus::Record -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus::Record is missing"

# Scratch and build files must never be tracked. A git checkout lists its files with git ls-files;
# a copy without git walks its own files with bash alone and leaves out .git/ and build output
# (target/, obj/, __pycache__/), which git ignores and which a source copy does not carry.
scratch_pattern='(^|/)(\.scratch[^/]*/|obj/|python/build/|perl/blib/|perl/pm_to_blib$|perl/MYMETA\.[^/]*$)|\.(orig|tmp|o|so|a|dll|exe|class|pyc)$|(^|/)\.grok-write-[^/]*$'
step "no scratch or build files tracked"
scratch_hits=()
scratch_list=()
if command -v git >/dev/null 2>&1 && git rev-parse --git-dir >/dev/null 2>&1; then
  mapfile -t scratch_list < <(git ls-files)
else
  shopt -s globstar dotglob nullglob
  for scratch_f in ./**; do
    [ -f "$scratch_f" ] || continue
    scratch_f=${scratch_f#./}
    case $scratch_f in .git/*|target/*|*/target/*|__pycache__/*|*/__pycache__/*|obj/*|*/obj/*|fortran/build/*) continue ;; esac
    scratch_list+=("$scratch_f")
  done
  shopt -u globstar dotglob nullglob
fi
for scratch_f in "${scratch_list[@]}"; do
  if [[ $scratch_f =~ $scratch_pattern ]]; then scratch_hits+=("$scratch_f"); fi
done
if [ "${#scratch_hits[@]}" -gt 0 ]; then
  printf '%s\n' "${scratch_hits[@]}" >&2
  fail "scratch or build files are tracked; remove them with git rm and add a .gitignore pattern"
fi
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node .github/workflows/gate-prerequisites.mjs --check-workflows .github/workflows

step "workflow action pins: no unknown pypi pin, full 40-hex commit refs"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "third-party licence texts: NOTICE is current"
python3 -I tools/third_party_notices.py --check

step "licence files: npm package and C archive carry the root NOTICE and licences"
python3 -I tools/check_licence_copies.py

step "npm workflow: publish only from an npm-v tag in environment npm, a manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise ValueError(message)


def citation_scalar(text, key):
    # The seed CFF uses single-line scalars; no YAML dependency is needed.
    values = re.findall(r"^" + re.escape(key) + r":[ \t]*(.*)$", text, re.MULTILINE)
    require(len(values) == 1, f"CITATION.cff needs one {key}")
    value = values[0].strip()
    return json.loads(value) if value.startswith('"') else value


try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    require(citation_scalar(citation, "cff-version") == "1.2.0", "CFF version must be 1.2.0")
    title = citation_scalar(citation, "title")
    require(isinstance(title, str) and bool(title.strip()), "CFF title must be present")
    require(zenodo["title"] == title, "release titles must match")
    license_name = "MIT OR Apache-2.0"
    require(citation_scalar(citation, "license") == license_name, "CFF license must be MIT OR Apache-2.0")
    require(zenodo["license"] == license_name, "Zenodo license must be MIT OR Apache-2.0")
    for key in ("doi", "publication_date"):
        require(zenodo[key] == "", f"Zenodo {key} must be empty")
    require(isinstance(zenodo["creators"], list) and bool(zenodo["creators"]), "Zenodo creators must be present")
    for creator in zenodo["creators"]:
        require(creator["orcid"] == "", "creator orcid must be empty")
    for key, value in re.findall(
        r"^[ \t]*(?:-[ \t]+)?(orcid|doi|date-released):[ \t]*(.*)$", citation, re.MULTILINE
    ):
        require(value.strip() == '\"\"', f"CFF {key} must be absent or an empty quoted string")
except (OSError, ValueError, KeyError, TypeError) as error:
    raise SystemExit(f"release files: {error}") from None
PY_RELEASE

step "Python package version equals the crate version"
python3 -I - <<'PY_VERSION'
import re
from pathlib import Path


def version(path, table):
    text = Path(path).read_text(encoding="utf-8")
    section = re.search(r"^\[" + table + r"\]\n(.*?)(?=^\[|\Z)", text, re.MULTILINE | re.DOTALL)
    found = re.findall(r'^version = "([^"]*)"', section.group(1) if section else "", re.MULTILINE)
    if len(found) != 1:
        raise SystemExit(f"package version: {path} needs one version in [{table}]")
    return found[0]


crate = version("Cargo.toml", "package")
python = version("python/pyproject.toml", "project")
if python != crate:
    raise SystemExit(f"package version: python/pyproject.toml has {python}, Cargo.toml has {crate}")
PY_VERSION

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

LIMIT = 5_000_000  # bytes; the crates.io limit is 10 MB
ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# Extra paths of the Cargo.toml include list that a test or build reads (a folder ends in "/").
EXTRA = ("benches/",)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def allowed(path):
    if path in ALLOWED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


try:
    listing = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    raise SystemExit(f"crates.io package: cannot run cargo package --list: {error}") from None
if listing.returncode != 0:
    raise SystemExit(f"crates.io package: cargo package --list failed: {listing.stderr.strip()}")
paths = [line.strip() for line in listing.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        raise SystemExit(f"crates.io package: path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        raise SystemExit(f"crates.io package: required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    raise SystemExit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY_PACKAGE

step "crates.io package: tests run from the unpacked package (no python3, node or git)"
mkdir -p target
cargo package --no-verify --allow-dirty --offline \
  --config "patch.crates-io.ricemath-core.path='$PWD/vendor/generated/num-core'" \
  >/dev/null 2>target/package-step.err || { cat target/package-step.err >&2; fail "cargo package failed"; }
PKG_TMP=$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="ricemath-pkg-"))')
PKG_BIN="$PKG_TMP/bin"
mkdir -p "$PKG_BIN" "$PKG_TMP/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
  tool_path=$(command -v "$tool") || fail "package test: required tool $tool is not on PATH"
  ln -s "$tool_path" "$PKG_BIN/$tool"
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" >"$PKG_BIN/$tool"
  chmod +x "$PKG_BIN/$tool"
done
python3 -I - "$PKG_TMP/unpacked" <<'PY_UNPACK'
import sys
import tarfile
from pathlib import Path

crates = sorted(Path("target/package").glob("ricemath-interp-*.crate"))
if len(crates) != 1:
    raise SystemExit(f"package test: expected exactly one .crate file, found {len(crates)}")
with tarfile.open(crates[0]) as tar:
    tar.extractall(sys.argv[1], filter="data")
PY_UNPACK
PKG_DIR=$(printf '%s\n' "$PKG_TMP"/unpacked/ricemath-interp-*)
PKG_REPO=$PWD
# The tests bake in CARGO_MANIFEST_DIR at compile time and cargo keeps the old binaries when the
# unpacked folder is a new one: start from an empty target folder, so each run builds its own.
python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$PKG_REPO/target/package-test"
set +e
(cd "$PKG_DIR" && env -u RICEMATH_REPO_TESTS PATH="$PKG_BIN" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" \
  CARGO_TARGET_DIR="$PKG_REPO/target/package-test" cargo test --offline \
    --config "patch.crates-io.ricemath-core.path='$PKG_REPO/vendor/generated/num-core'" \
    >"$PKG_TMP/test.out" 2>&1)
PKG_STATUS=$?
set -e
if [ "$PKG_STATUS" -ne 0 ]; then
  cat "$PKG_TMP/test.out" >&2
  python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$PKG_TMP"
  fail "package test: cargo test failed in the unpacked package"
fi
PKG_COUNT=$(python3 -I - "$PKG_TMP/test.out" <<'PY_COUNT'
import re
import sys

total = 0
for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    match = re.match(r"test result: ok\. (\d+) passed", line)
    if match:
        total += int(match.group(1))
print(total)
PY_COUNT
)
python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$PKG_TMP"
[ "$PKG_COUNT" -gt 0 ] || fail "package test: no test ran in the unpacked package"
echo "package test: $PKG_COUNT tests passed in the unpacked package"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public item has a spec, each spec names an item of a module (standard-library check)"
python3 -I tools/check_specs.py

step "source register: every public function has an entry or a gap, written files match (standard-library check)"
python3 -I tests/bibliography/test_bibliography.py
python3 -I tools/bibliography.py --check

step "user pages: plain words, Languages line, footer, no banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py .

step "user text: no plan row, no task name, no Row or task before a task name (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py .

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "cargo clippy for aarch64 with the feature simd"
A64=aarch64-unknown-linux-gnu
if rustup target list --installed | grep -qx "$A64"; then
  cargo clippy --offline --locked $J --target "$A64" --features simd --all-targets -- -D warnings
else echo "SKIPPED: Rust target $A64 is not installed"; fi

step "batch tests for aarch64 under qemu-aarch64 with the feature simd"
if [ -n "$(type -P qemu-aarch64)" ] && [ -n "$(type -P aarch64-linux-gnu-gcc)" ] \
  && rustup target list --installed | grep -qx "$A64" && [ -d /usr/aarch64-linux-gnu ]; then
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
    cargo test --offline --locked $J --target "$A64" --features simd,std --test batch
else echo "SKIPPED: qemu-aarch64, aarch64-linux-gnu-gcc or the aarch64 target is not installed"; fi

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC;
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES;
fi
step "C library: header equals exports"
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
python3 -I tools/test_check_c_exports.py
python3 -I tools/check_c_exports.py target/release/libricemath_interp_capi.a capi/include/ricemath_interp.h
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-interp-capi
mkdir -p target/capi

step "C library: release workflow check"
cargo test --offline --locked $J -p ricemath-interp-capi --test c_release_workflow

step "C library: C99 smoke test"
# macOS math.h declares int finite(double); the smoke program must still compile with that declaration.
printf 'int finite(double);\n' > target/capi/finite_prelude.h
cc -std=c99 -Wall -Wextra -Werror -pedantic -include target/capi/finite_prelude.h -I capi/include capi/tests/smoke.c target/release/libricemath_interp_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: header is valid C++11"
printf '#include "ricemath_interp.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_interp_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_interp_capi -lm -o target/capi/example-shared
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { marked = 1; next }
     marked && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "Java: Maven workflow regression tests"
require_tool jar
node --test java/tests/maven-workflow.mjs

step "Java: Maven metadata and version (offline XML parser)"
python3 -I - <<'PY_POM'
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path

root = ET.parse("java/pom.xml").getroot()
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
def value(path):
    node = root.find("/".join("m:" + part for part in path.split("/")), ns)
    if node is None or not (node.text or "").strip():
        raise ValueError("pom.xml missing " + path)
    return node.text.strip()

assert value("modelVersion") == "4.0.0"
assert value("groupId") == "com.ricemath"
assert value("artifactId") == "ricemath-interp"
assert value("version") == tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
for field in ("name", "description", "url", "developers/developer/name",
              "scm/connection", "scm/developerConnection", "scm/url"):
    value(field)
assert value("url") == "https://ricemath.com"
assert {n.text for n in root.findall("m:licenses/m:license/m:name", ns)} == {"MIT", "Apache-2.0"}
assert all(n.find("m:url", ns) is not None for n in root.findall("m:licenses/m:license", ns))
assert not root.findall(".//m:dependencies/m:dependency", ns)
plugins = root.findall("m:build/m:plugins/m:plugin", ns)
for artifact, goal in (("maven-source-plugin", "jar-no-fork"), ("maven-javadoc-plugin", "jar")):
    assert any(p.findtext("m:artifactId", namespaces=ns) == artifact
               and goal in [g.text for g in p.findall(".//m:goal", ns)] for p in plugins)
print("Java POM: metadata, both licenses, source/javadoc jars and Cargo version agree")
PY_POM

step "Java: javac -Xlint:all -Werror, tests (replay, coverage, errors, loader, 4 threads), example of java/README.md, javadoc -Xdoclint:all"
rm -rf target/java
mkdir -p target/java/classes target/java/test target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/classes $(find java/src/main -name '*.java')
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test $(find java/src/test java/examples -name '*.java')
JAVA_RUN="java --enable-native-access=ALL-UNNAMED -cp target/java/classes:target/java/test"
JAVA_LIB="-Dricemath.interp.lib=$PWD/target/release/libricemath_interp_capi.so"
$JAVA_RUN "$JAVA_LIB" ReplayTest tests/fixtures
$JAVA_RUN "$JAVA_LIB" CoverageTest capi/include/ricemath_interp.h java/README.md
$JAVA_RUN "$JAVA_LIB" SplineTest tests
$JAVA_RUN "$JAVA_LIB" DerivTest tests
$JAVA_RUN "$JAVA_LIB" RationalTest
$JAVA_RUN "$JAVA_LIB" AaaTest tests

$JAVA_RUN "$JAVA_LIB" GridTest tests
$JAVA_RUN "$JAVA_LIB" ErrorTest
$JAVA_RUN "$JAVA_LIB" ThreadTest
env -u RICEMATH_INTERP_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH $JAVA_RUN -Djava.library.path= -Dricemath.interp.lib=/nonexistent/libricemath_interp_capi.so LoaderTest
# The unsupported platform must be diagnosed before the JDK initializes its native linker.
env -u RICEMATH_INTERP_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH $JAVA_RUN -Djava.library.path= -Dos.name=Unavailable -Dos.arch=unknown LoaderTest platform
awk '/^<!-- expected output of java\/examples\/Example.java -->$/ { marked = 1; next }
     marked && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' java/README.md > target/java/example.expected
test -s target/java/example.expected
$JAVA_RUN "$JAVA_LIB" Example > target/java/example.actual
diff -u target/java/example.expected target/java/example.actual
javadoc -quiet -Xdoclint:all -Werror --release 22 -d target/java/doc -sourcepath java/src/main/java -subpackages com.ricemath.interp 2>&1 | tee target/java/javadoc.log
if grep -q -i "warning" target/java/javadoc.log; then fail "javadoc printed a warning"; fi

step "C#: dotnet build (no package source), dotnet format, tests, example of csharp/README.md"
require_tool dotnet
bash csharp/tests/run.sh

step "C#: csharp/pack.sh: pack with the C library, check the package, replay from the package (no other source, no library variable)"
bash csharp/pack.sh

step "C#: dotnet pack with the C library, replay from the package of target/nuget (no other source, no library variable)"
bash csharp/tests/package.sh

step "Java: replay from the platform jar without a library override; shutdown removes extraction"
mkdir -p target/java/resources/META-INF target/java/tmp
cp LICENSE-MIT LICENSE-APACHE NOTICE target/java/resources/META-INF/
python3 -I - <<'PY_JAR'
import platform
import shutil
from pathlib import Path

os_name = {"Linux": "linux", "Darwin": "macos", "Windows": "windows"}[platform.system()]
arch = {"amd64": "x86_64", "x86_64": "x86_64", "arm64": "aarch64", "aarch64": "aarch64"}[platform.machine().lower()]
name = {"linux": "libricemath_interp_capi.so", "macos": "libricemath_interp_capi.dylib", "windows": "ricemath_interp_capi.dll"}[os_name]
dest = Path("target/java/resources/native") / f"{os_name}-{arch}"
dest.mkdir(parents=True, exist_ok=True)
shutil.copyfile(Path("target/release") / name, dest / name)
PY_JAR
jar --create --file target/java/ricemath-interp.jar -C target/java/classes . -C target/java/resources .
env -u RICEMATH_INTERP_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Djava.io.tmpdir="$PWD/target/java/tmp" \
  -cp target/java/ricemath-interp.jar:target/java/test JarTest tests/fixtures
env -u RICEMATH_INTERP_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Dos.name=Unavailable -Dos.arch=unknown \
  -cp target/java/ricemath-interp.jar:target/java/test LoaderTest platform
test -z "$(find target/java/tmp -mindepth 1 -print -quit)" || fail "Java native extraction was not removed"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-interp-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_interp_wasm.wasm target/wasm/ricemath_interp_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_interp_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-interp-wasm --example fixture_results > target/wasm/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-interp-wasm --example fixture_results -- --fresh > target/wasm/fresh_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_interp_wasm.wasm < target/wasm/fresh_results.tsv
node wasm/tests/grids.mjs target/wasm/ricemath_interp_wasm.wasm
node wasm/tests/splines.mjs target/wasm/ricemath_interp_wasm.wasm
node wasm/tests/rational.mjs target/wasm/ricemath_interp_wasm.wasm
node wasm/tests/aaa.mjs target/wasm/ricemath_interp_wasm.wasm
node wasm/tests/derivs.mjs target/wasm/ricemath_interp_wasm.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_interp_wasm.wasm > target/wasm/example.actual
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marked = 1; next }
     marked && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual
node --test wasm/tests/readme.mjs

step "workflow files name no retired macOS runner"
python3 -I tools/check_runners.py --self-test
python3 -I tools/check_runners.py

step "PyPI: wheels.yml publishes only on a py-v tag, with trusted publishing and pinned actions"
python3 -I - <<'PY_WHEELS'
import re
from pathlib import Path

PIN = re.compile(r"^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_./-]+)?@[0-9a-f]{40} # v\S+$")


def fail(message):
    raise SystemExit(f"wheels.yml: {message}")


try:
    text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
except OSError as error:
    raise SystemExit(f"wheels.yml: {error}") from None
if not re.search(r'^  push:\n    tags: \["py-v\*"\]$', text, re.MULTILINE):
    fail("the push trigger must be tags py-v*")
if re.search(r'tags:.*"v\*"', text):
    fail("a v* tag trigger must not start the wheels workflow")
if not re.search(r"^  workflow_dispatch:$", text, re.MULTILINE):
    fail("workflow_dispatch is required")
parts = re.split(r"^  publish:$", text, flags=re.MULTILINE)
if len(parts) != 2:
    fail("job publish must exist once")
head, publish = parts
if "id-token" in head or publish.count("id-token: write") != 1:
    fail("id-token: write belongs to the publish job only")
if not re.search(r"^    needs: wheels$", publish, re.MULTILINE):
    fail("job publish must need the build job wheels")
if not re.search(r"^    if: \$\{\{ startsWith\(github\.ref, 'refs/tags/py-v'\) \}\}$", publish, re.MULTILINE):
    fail("job publish must run only for refs/tags/py-v")
if not re.search(r"^    runs-on: ubuntu-24\.04$", publish, re.MULTILINE):
    fail("job publish must run on ubuntu-24.04")
if not re.search(r"^      name: pypi$", publish, re.MULTILINE):
    fail("job publish must use environment pypi")
if not re.search(r"^      url: https://pypi\.org/p/pyrmathinterp$", publish, re.MULTILINE):
    fail("the environment url must name pyrmathinterp")
if "python/pyproject.toml" not in publish or "GITHUB_REF_NAME" not in publish:
    fail("job publish must check the version against the tag")
if "pypa/gh-action-pypi-publish@" not in publish or "packages-dir: dist" not in publish:
    fail("job publish must publish with pypa/gh-action-pypi-publish")
if "secrets." in text:
    fail("no secret is allowed: trusted publishing only")
for line in text.splitlines():
    if re.match(r"^\s*(?:-\s*)?uses:", line) and not PIN.match(line):
        fail(f"action must be pinned to a 40-hex commit with a version comment: {line.strip()}")
print("wheels.yml: publish job checked")
PY_WHEELS

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  echo "old Python name prefix: rename to pyrmath" >&2
  exit 1
fi

step "Python: wheel (maturin, pyo3 abi3) build, install in a fresh venv, import check and replay"
if command -v maturin >/dev/null 2>&1; then
  bash tools/python/stage_licences.sh
  rm -rf target/wheels target/wheel-venv target/wheel-run
  (cd python && maturin build --release --offline --locked $J --compatibility linux --quiet -o ../target/wheels)
  wheels=$(find target/wheels -name '*.whl' | sort)
  [ "$(printf '%s\n' "$wheels" | grep -c .)" -eq 1 ] || { printf 'wheel: want exactly one wheel, got:\n%s\n' "$wheels"; exit 1; }
  case "$(basename "$wheels")" in
    pyrmathinterp-0.1.2-cp311-abi3-*.whl) ;;
    *) echo "wheel: $wheels is not a pyrmathinterp cp311-abi3 wheel"; exit 1 ;;
  esac
  python3 -I tools/python/check_wheel_licences.py target/wheels
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$wheels"
  [ -f target/wasm/fixture_results.tsv ] || cargo run --offline --locked $J --quiet -p ricemath-interp-wasm --example fixture_results > target/wasm/fixture_results.tsv
  mkdir -p target/wheel-run
  (cd target/wheel-run && env -u RICEMATH_INTERP_LIB -u PYTHONPATH -u PYRMATHINTERP_PYO3_LIB \
    PYRMATHINTERP_WHEEL="$OLDPWD/$wheels" PYRMATHINTERP_EXPECT_BACKEND=pyo3 \
    PYRMATHINTERP_CAPI_LIB="$OLDPWD/target/release/libricemath_interp_capi.so" \
    RICEMATH_INTERP_RESULTS="$OLDPWD/target/wasm/fixture_results.tsv" \
    "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. \
    "$OLDPWD/python/tests/test_pyo3_wheel.py" "$OLDPWD/python/tests/test_replay.py")
else
  echo "SKIPPED: maturin is not installed"
fi

step "Python: keep.rs lists every exported C function"
python3 -I tools/gen_keep.py --check

step "Python: source package holds the Rust sources and no built library, installs with no C library, replay"
if command -v maturin >/dev/null 2>&1; then
  python3 -I - <<'PY_SDIST_CLEANUP'
from pathlib import Path

for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    copy = Path("python", name)
    if copy.exists():
        if copy.read_bytes() != Path(name).read_bytes():
            raise SystemExit(f"sdist: python/{name} is not the generated root copy")
        copy.unlink()
PY_SDIST_CLEANUP
  mkdir -p target/wasm target/sdist-gate
  find target/sdist-gate -name '*.tar.gz' -delete
  (cd python && maturin sdist --out ../target/sdist-gate >/dev/null)
  python3 -I - <<'PY_SDIST'
import glob
import tarfile

archives = glob.glob("target/sdist-gate/*.tar.gz")
if len(archives) != 1:
    raise SystemExit(f"sdist: want one archive, got {archives}")
names = tarfile.open(archives[0]).getnames()
rel = [name.split("/", 1)[1] for name in names if "/" in name]
need = ["Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs", "capi/Cargo.toml",
        "capi/src/lib.rs", "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
        "python/pyo3/src/keep.rs"]
missing = [name for name in need if name not in rel]
if missing:
    raise SystemExit(f"sdist: missing files {missing}")
bad = [name for name in rel if name.lower().endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    raise SystemExit(f"sdist: built library files in the package: {bad}")
print(f"sdist: {len(rel)} files, no built library")
PY_SDIST
  [ -f target/wasm/fixture_results.tsv ] || cargo run --offline --locked $J --quiet -p ricemath-interp-wasm --example fixture_results > target/wasm/fixture_results.tsv
  bash tools/python/sdist_install_check.sh target/sdist-gate target/wasm/fixture_results.tsv
else
  echo "SKIPPED: maturin is not installed"
fi

step "Python: free-threaded feature checks with the normal Python (python/pyo3)"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded

step "Python: pyo3 package build, clippy and error-class tests (python/pyo3)"
cargo build --offline --locked $J --manifest-path python/pyo3/Cargo.toml
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
test -f python/pyo3/target/debug/lib_native_pyo3.so
PYRMATHINTERP_PYO3_LIB="$PWD/python/pyo3/target/debug/lib_native_pyo3.so" \
  python3 -m pytest -q -p no:cacheprovider python/tests/test_pyo3_package.py

step "Notebook: deterministic generation, stored output replay and regression tests"
(
  export PYTHONPATH="$PWD/python${PYTHONPATH:+:$PYTHONPATH}"
  export RICEMATH_INTERP_LIB="$PWD/target/release/libricemath_interp_capi.so"
  python3 tools/gen_notebook.py --check
  python3 tools/check_notebook.py
  node --test tests/notebook.mjs
)

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath RICEMATH_REPO_TESTS=1
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in tests/fixtures/*; do
  cmp -s "$f" "go/testdata/fixtures/$(basename "$f")" || fail "Go fixture copy differs: $f and go/testdata/fixtures/$(basename "$f")"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi --allow-parallel-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
go_tmp=$(mktemp -d)
git archive --format=tar HEAD go | tar -xf - -C "$go_tmp"
(
  cd "$go_tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/interp
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$go_tmp"
ADA_OBJ="$PWD/target/ada"
# gnatcheck is installed in a folder that is not on the default PATH: use it when the folder exists.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
export RICEMATH_OBJ="$ADA_OBJ"
# AUnit is found through GPR_PROJECT_PATH. The default folders are added only when
# the present value does not already name AUnit, and the present value is kept.
ada_has_aunit() {
  local dir
  local IFS=:
  for dir in ${GPR_PROJECT_PATH:-}; do
    if [ -n "$dir" ] && [ -f "$dir/aunit.gpr" ]; then return 0; fi
  done
  return 1
}
if ! ada_has_aunit; then
  GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
  export GPR_PROJECT_PATH
fi
step "Ada: build with warnings as errors (ada/)"
require_tool gprbuild
require_tool gnatmake
(cd ada && gprbuild -q -p -P ricemath_interp.gpr -j2)
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  (cd ada && gnatformat --check -P ricemath_interp.gpr)
else echo "SKIPPED: gnatformat is not installed"; fi
step "Ada: gnatcheck with ada/gnatcheck.rules"
if command -v gnatcheck >/dev/null 2>&1; then
  # gnatcheck -q prints nothing on a finding and writes its findings to gnatcheck.out in the
  # object folder. Remove an old file first, so that an earlier run cannot be shown as this one.
  gnatcheck_out="$ADA_OBJ/gnatcheck.out"
  rm -f "$gnatcheck_out"
  gnatcheck_rc=0
  gnatcheck_text=$(cd ada && gnatcheck -q -P ricemath_interp.gpr -rules -from=gnatcheck.rules 2>&1) || gnatcheck_rc=$?
  if [ "$gnatcheck_rc" -ne 0 ]; then
    findings=""
    if [ -f "$gnatcheck_out" ]; then
      findings=$(grep -E '^[^[:space:]]+\.(ads|adb|ada|gpr):[0-9]+:[0-9]+' "$gnatcheck_out" || true)
    fi
    if [ -n "$findings" ]; then
      printf 'gnatcheck findings (file:line:column, rule text), from %s:\n%s\n' "$gnatcheck_out" "$findings" >&2
    else
      printf 'gnatcheck output:\n%s\n' "$gnatcheck_text" >&2
      printf 'gnatcheck: no finding line with file, line and column in %s\n' "$gnatcheck_out" >&2
    fi
    fail "gnatcheck found rule violations (exit $gnatcheck_rc)"
  fi
else echo "SKIPPED: gnatcheck is not installed"; fi
step "Ada: gnatprove level 2 (silver) on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  (cd ada && gnatprove -P ricemath_interp.gpr --level=2 --mode=silver -j2 --warnings=error)
else echo "SKIPPED: gnatprove is not installed"; fi
step "Ada: AUnit tests for Float and Long_Float"
ada_has_aunit || fail "required Ada library AUnit is not installed (aunit.gpr not found in GPR_PROJECT_PATH)"
rm -rf "$ADA_OBJ/tests"
(cd ada/tests && gprbuild -q -p -P ricemath_interp_tests.gpr -j2)
(cd ada && "$ADA_OBJ/tests/test_runner")
unset RICEMATH_OBJ
perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort; }
step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do
  perl -Iperl/lib -c "$f"
done
for f in $(perl_files | grep '\.pm$'); do
  pod_status=0
  pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || pod_status=$?
  if [ "$pod_status" -ne 0 ] || printf '%s\n' "$pod_out" | grep -qE '^\*\*\* (ERROR|WARNING)'; then
    printf '%s\n' "$pod_out"
    exit 1
  fi
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if grep -rnE '##[[:space:]]*no critic' perl | grep -vE '## *no critic \([A-Za-z:]+\) -- .+'; then
  echo "perl: a '## no critic' line needs (Policy::Name) and ' -- reason'"
  exit 1
fi
perlcritic --profile perl/.perlcriticrc $(perl_files)
step "Perl: perltidy -st shows no change"
for f in $(perl_files); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-interp-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-interp-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_INTERP_LIB="$PWD/target/release/libricemath_interp_capi.so" RICEMATH_INTERP_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
step "R: package builds against the C library; tests of r/tests/testthat replay the fixture results"
require_tool R
require_tool Rscript
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
cargo build --offline --locked $J --release -p ricemath-interp-capi
mkdir -p target/r/lib target/r/pkg
# Build from a copy: R CMD INSTALL writes interp.o and the .so next to the sources.
cp -R r/. target/r/pkg/
RICEMATH_INTERP_INCLUDE="$PWD/capi/include" RICEMATH_INTERP_LIBDIR="$PWD/target/release" R CMD INSTALL --no-docs --library="$PWD/target/r/lib" target/r/pkg
R_LIBS="$PWD/target/r/lib" RICEMATH_INTERP_RESULTS="$PWD/target/perl/fixture_results.tsv" \
  Rscript -e 'library(testthat); library(ricemathinterp); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
step "Fortran: module builds against the C library; tests of fortran/test replay the fixture results"
require_tool gfortran
require_tool fpm
cargo build --offline --locked $J --release -p ricemath-interp-capi
(cd fortran && F_FLAGS="-L$OLDPWD/target/release -Wl,--whole-archive -l:libricemath_interp_capi.a -Wl,--no-whole-archive -ldl -lpthread -lm" \
  && fpm build --link-flag "$F_FLAGS" && fpm test --link-flag "$F_FLAGS" && fpm run --example example --link-flag "$F_FLAGS")
step "COBOL: copybooks and tests build against the C library; tests of cobol/test replay the fixture results"
cobc --version | head -1 | grep -Eq '\) ([3-9]|[1-9][0-9])\.' || fail "required tool cobc must be GnuCOBOL 3 or later"
cargo build --offline --locked $J --release -p ricemath-interp-capi
bash cobol/check.sh
step "Perl: standalone tarball smoke test outside the repository"
perl_lib="$PWD/target/release/libricemath_interp_capi.so"
perl_tmp=$(mktemp -d)
cp -R perl "$perl_tmp/src"
(cd "$perl_tmp/src" && perl Makefile.PL >/dev/null && make distcheck >/dev/null && make dist >/dev/null)
mkdir "$perl_tmp/unpacked"
tar -xzf "$perl_tmp/src/Math-RiceMath-Interp-v0.1.2.tar.gz" -C "$perl_tmp/unpacked"
(cd "$perl_tmp/unpacked/Math-RiceMath-Interp-v0.1.2" && perl Makefile.PL >/dev/null && RICEMATH_INTERP_LIB="$perl_lib" make test)
M_T0=$SECONDS
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- .+'; then
  echo "matlab: mh:ignore_style needs ' -- <reason>'"
  exit 1
fi
if grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\([a-z_]+, "[a-z_]+", "[^"]+"\)'; then
  echo "matlab: pragma Justify needs a metric and a reason"
  exit 1
fi
for t in mh_style mh_lint mh_metric; do
  if command -v "$t" >/dev/null 2>&1; then
    if [ "$t" = mh_metric ]; then "$t" --ci matlab; else "$t" matlab; fi
  else
    echo "SKIPPED: $t is not installed"
  fi
done
step "MATLAB: MEX gateway C lint"
if ! command -v mkoctfile >/dev/null 2>&1; then
  echo "SKIPPED: mkoctfile is not installed"
else
  OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
  M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
  if command -v clang-tidy >/dev/null 2>&1; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC"; else echo "SKIPPED: clang-tidy is not installed"; fi
  if command -v cppcheck >/dev/null 2>&1; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC matlab/src/mex_core.c; else echo "SKIPPED: cppcheck is not installed"; fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests with checkout-local TMPDIR"
if ! command -v octave >/dev/null 2>&1 || ! command -v mkoctfile >/dev/null 2>&1; then
  echo "SKIPPED: octave or mkoctfile is not installed"
else
  cargo build --offline --locked $J --release -p ricemath-interp-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_interp_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_interp_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-interp-wasm --example fixture_results > target/matlab/fixture_results.tsv
  TMPDIR="$PWD/target/matlab" RICEMATH_INTERP_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi
echo "MATLAB steps: $((SECONDS - M_T0)) seconds"
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
E_T0=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1; then
  node excel/tools/addin.mjs functions-json --check
else echo "SKIPPED: node or excel/tools/addin.mjs is missing"; fi
step "Excel: tsc --strict --noEmit"
if command -v tsc >/dev/null 2>&1; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else echo "SKIPPED: @types/node is missing"; fi
else echo "SKIPPED: tsc is not installed"; fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PY_CHECK'
from pathlib import Path
import re
for path in sorted(Path('excel').rglob('*')):
    if path.suffix not in ('.ts', '.mjs', '.js'):
        continue
    for line, text in enumerate(path.read_text().splitlines(), 1):
        if 'eslint-disable' in text and not re.search(
            r'// eslint-disable-next-line [@\w/.-]+(?:,\s*[@\w/.-]+)* -- \S.*$', text
        ):
            raise SystemExit(f'{path}:{line}: eslint-disable needs explicit rules and -- <reason>')
PY_CHECK
if command -v eslint >/dev/null 2>&1 && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else echo "SKIPPED: eslint or typescript-eslint is missing"; fi
if command -v prettier >/dev/null 2>&1; then
  prettier --config excel/package.json --check excel
else echo "SKIPPED: prettier is not installed"; fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ] && command -v node >/dev/null 2>&1; then
  node excel/tools/addin.mjs check-manifest
else echo "SKIPPED: node or excel/manifest.xml is missing"; fi
step "Excel: custom functions under Node over the wasm module"
if command -v node >/dev/null 2>&1 && [ -f target/wasm/ricemath_interp_wasm.wasm ]; then
  RICEMATH_INTERP_WASM="$PWD/target/wasm/ricemath_interp_wasm.wasm" RICEMATH_INTERP_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
else echo "SKIPPED: node or wasm target is missing"; fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1 && command -v tsc >/dev/null 2>&1; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: node, tsc or excel/tools/addin.mjs is missing"; fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - E_T0))"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
xll_ready() {
  if [ -z "${J:-}" ]; then echo "SKIPPED: XLL build requires the gate job limit"; return 1; fi
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then echo "SKIPPED: $XLL_CC is not installed"; return 1; fi
  if ! rustup target list --installed | grep -qx "$XLL_TARGET"; then echo "SKIPPED: Rust target $XLL_TARGET is not installed"; return 1; fi
}
X_T0=$SECONDS
step "XLL: capi static library (windows-gnu)"
if xll_ready; then cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-interp-capi; fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-interp-capi --crate-type staticlib -- --print native-static-libs 2>&1) || { printf '%s\n' "$XLL_NATIVE"; exit 1; }
  NATIVE=$(printf '%s\n' "$XLL_NATIVE" | sed -n 's/.*native-static-libs: //p' | tail -1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_interp_capi.a"
  "$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_interp.xll
  "$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  XLL_INCLUDE=$("$XLL_CC" -print-sysroot)/include
  if [ ! -d "$XLL_INCLUDE" ]; then XLL_INCLUDE=/usr/x86_64-w64-mingw32/include; fi
  if command -v clang-tidy >/dev/null 2>&1; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE"
  else echo "SKIPPED: clang-tidy is not installed"; fi
  if command -v cppcheck >/dev/null 2>&1; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  else echo "SKIPPED: cppcheck is not installed"; fi
fi
step "XLL: UDF harness under wine"
if xll_ready; then
  if command -v wine >/dev/null 2>&1; then
    cargo run --offline --locked $J --quiet -p ricemath-interp-wasm --example fixture_results > target/xll/fixture_results.tsv
    WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_interp.xll target/xll/fixture_results.tsv tests/fixtures
  else echo "SKIPPED: wine is not installed"; fi
fi
printf 'XLL steps: %s seconds\n' "$((SECONDS - X_T0))"
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
