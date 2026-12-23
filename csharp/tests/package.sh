#!/usr/bin/env bash
# Pack the C# binding with the C library of this platform, then run the replay against the package.
# The only package source is target/nuget. No library variable is set.
# Usage: csharp/tests/package.sh   (run from the repository root; the C library must be built in target/release)
# With PACKAGE_ONLY=1 the script skips packing and uses the package already in target/nuget (nuget.yml).
set -euo pipefail

command -v dotnet >/dev/null 2>&1 || { echo "FAIL: required tool dotnet is not installed" >&2; exit 1; }

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
test -n "$version" || { echo "FAIL: no version in Cargo.toml" >&2; exit 1; }
csproj_version=$(sed -n 's|.*<Version>\(.*\)</Version>.*|\1|p' csharp/src/RiceMath.Interp.csproj)
test "$csproj_version" = "$version" || { echo "FAIL: csproj version $csproj_version differs from Cargo.toml $version" >&2; exit 1; }

NUGET=target/nuget
OUT=target/csharp-package
if [ -z "${PACKAGE_ONLY:-}" ]; then
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) rid=linux-x64; file=libricemath_interp_capi.so ;;
    Linux-aarch64|Linux-arm64) rid=linux-arm64; file=libricemath_interp_capi.so ;;
    Darwin-x86_64) rid=osx-x64; file=libricemath_interp_capi.dylib ;;
    Darwin-arm64) rid=osx-arm64; file=libricemath_interp_capi.dylib ;;
    *) echo "FAIL: platform $(uname -s)-$(uname -m) has no package runtime" >&2; exit 1 ;;
  esac
  test -f "target/release/$file" || { echo "FAIL: target/release/$file is not built" >&2; exit 1; }
  rm -rf csharp/src/runtimes "$NUGET"
  mkdir -p "csharp/src/runtimes/$rid/native"
  cp "target/release/$file" "csharp/src/runtimes/$rid/native/$file"
  dotnet pack csharp/src -c Release --nologo -v q -o "$NUGET" --artifacts-path "$OUT/pack"
  rm -rf csharp/src/runtimes
fi

package="$NUGET/RiceMath.Interp.$version.nupkg"
test -f "$package" || { echo "FAIL: $package was not made" >&2; exit 1; }

# The package metadata: licence, readme, repository, version, no dependency and a native library.
python3 -I - "$package" "$version" <<'PY'
import re
import sys
import zipfile

package, version = sys.argv[1:3]
with zipfile.ZipFile(package) as z:
    names = z.namelist()
    nuspec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()


def field(tag):
    m = re.search(r"<%s[^>]*>([^<]*)</%s>" % (tag, tag), nuspec)
    return m.group(1) if m else None


assert field("id") == "RiceMath.Interp", field("id")
assert field("version") == version, (field("version"), version)
assert field("license") == "MIT OR Apache-2.0", field("license")
assert field("readme") == "README.md", field("readme")
assert "README.md" in names
assert field("projectUrl").rstrip("/") == "https://ricemath.com", field("projectUrl")
assert re.search(r'<repository [^>]*url="https://github.com/ricemath/ricemath-interp"', nuspec), "repository url"
assert "<dependency " not in nuspec, "the package has a dependency"
assert any(re.fullmatch(r"runtimes/[a-z0-9-]+/native/[^/]+", n) for n in names), "no native library"
assert "lib/net10.0/RiceMath.Interp.xml" in names, "no XML documentation"
print("package metadata ok:", package)
PY

rm -rf "$OUT/replay"
project=csharp/tests/package/RiceMath.Interp.PackageReplay.csproj
export NUGET_PACKAGES="$PWD/$OUT/packages"
rm -rf "$NUGET_PACKAGES"
dotnet build "$project" --artifacts-path "$OUT/replay" --nologo -v q -warnaserror -p:PackageVersion="$version"
TESTS="$OUT/replay/bin/RiceMath.Interp.PackageReplay/debug/RiceMath.Interp.PackageReplay.dll"
test -f "$TESTS" || { echo "FAIL: $TESTS is not built" >&2; exit 1; }
unset RICEMATH_INTERP_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH
dotnet "$TESTS" replay tests/fixtures
dotnet "$TESTS" errors
dotnet "$TESTS" threads
echo "C# package steps passed"
