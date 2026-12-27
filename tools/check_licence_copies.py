"""Gate check: the packages that carry compiled code carry the same licence files as the root.

The npm package (wasm/js), the C archive (c-release.yml) and the Python wheel and sdist
(wheels.yml, gate.sh) each copy LICENSE-MIT, LICENSE-APACHE and NOTICE from the repository root.
This check reads the scripts and the package list and fails when a copy step is missing.
Standard library only. Run from the repository root.
"""

import json
import pathlib
import sys

FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = pathlib.Path(__file__).resolve().parent.parent


def text(path):
    return (ROOT / path).read_text(encoding="utf-8")


def problems():
    found = []
    build_npm = text("wasm/build-npm.sh")
    if 'for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$root/wasm/js/$f"; done' not in build_npm:
        found.append("wasm/build-npm.sh does not copy LICENSE-MIT, LICENSE-APACHE and NOTICE into wasm/js")
    package = json.loads(text("wasm/js/package.json"))
    for name in FILES:
        if name not in package.get("files", []):
            found.append(f"wasm/js/package.json files does not list {name}")
    release = text(".github/workflows/c-release.yml")
    if 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"' not in release:
        found.append("c-release.yml does not copy the licence files into the C archive")
    if 'cmp NOTICE "$package/NOTICE"' not in release:
        found.append("c-release.yml does not compare NOTICE of the C archive with the root")
    for workflow in (".github/workflows/wheels.yml", "tools/gate.sh"):
        body = text(workflow)
        if "cp LICENSE-MIT LICENSE-APACHE NOTICE python/" not in body:
            found.append(f"{workflow} does not copy the licence files into python/")
    return found


def main():
    found = problems()
    for line in found:
        print(f"check_licence_copies: {line}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
