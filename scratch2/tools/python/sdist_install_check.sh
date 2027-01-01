#!/usr/bin/env bash
# Install the pyrmathinterp source package in a new virtual environment with NO built C library,
# check that the ctypes layer loaded the module file, then run the replay test.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
archives=("$sdist_dir"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] && [ -f "${archives[0]}" ] || { echo "want exactly one .tar.gz in $sdist_dir" >&2; exit 1; }
archive="${archives[0]}"

work="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
trap 'rm -rf "$work"' EXIT
unset RICEMATH_INTERP_LIB PYTHONPATH PYRMATHINTERP_PYO3_LIB

python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"

if "$py" -c "import maturin" >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  mkdir "$work/unpack"
  tar -xzf "$archive" -C "$work/unpack"
  src=("$work/unpack"/*/)
  (cd "${src[0]}" && maturin build --release --offline --out "$work/wheels" --quiet)
  "$py" -m pip install --quiet --no-deps --no-index "$work"/wheels/*.whl
fi

site="$("$py" -c "import sysconfig; print(sysconfig.get_paths()['purelib'])")"
if [ -e "$site/pyrmathinterp/_lib" ]; then
  echo "sdist check: _lib/ exists in the install" >&2
  exit 1
fi

mkdir "$work/run"
(
  cd "$work/run"
  "$py" -c "
import ctypes, importlib.util, pathlib
spec = importlib.util.find_spec('pyrmathinterp._native_pyo3')
assert spec and spec.origin, 'no module file'
from pyrmathinterp import _native
assert pathlib.Path(_native.LIB._name).resolve() == pathlib.Path(spec.origin).resolve(), (_native.LIB._name, spec.origin)
print('ctypes layer loaded', spec.origin)
"
  RICEMATH_INTERP_RESULTS="$results" PYRMATHINTERP_EXPECT_BACKEND=pyo3 \
    "$py" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. \
    "$repo/python/tests/test_replay.py"
)
echo "sdist check: ok"
