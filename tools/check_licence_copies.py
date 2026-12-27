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

NPM_COPY = 'for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$root/wasm/js/$f"; done'
C_COPY = 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"'
C_COMPARE = 'cmp NOTICE "$package/NOTICE"'
PY_COPY = "cp LICENSE-MIT LICENSE-APACHE NOTICE python/"


def text(path: str) -> str:
    """Return the text of a file under the repository root."""
    return (ROOT / path).read_text(encoding="utf-8")


def problems() -> list[str]:
    """Return one message for each copy step or package entry that is missing."""
    found: list[str] = []
    if NPM_COPY not in text("wasm/build-npm.sh"):
        found.append(
            "wasm/build-npm.sh does not copy LICENSE-MIT, LICENSE-APACHE and NOTICE into wasm/js"
        )
    package = json.loads(text("wasm/js/package.json"))
    found.extend(
        f"wasm/js/package.json files does not list {name}"
        for name in FILES
        if name not in package.get("files", [])
    )
    release = text(".github/workflows/c-release.yml")
    if C_COPY not in release:
        found.append("c-release.yml does not copy the licence files into the C archive")
    if C_COMPARE not in release:
        found.append("c-release.yml does not compare NOTICE of the C archive with the root")
    found.extend(
        f"{workflow} does not copy the licence files into python/"
        for workflow in (".github/workflows/wheels.yml", "tools/gate.sh")
        if PY_COPY not in text(workflow)
    )
    return found


def main() -> int:
    """Print each problem and return 1 when there is any."""
    found = problems()
    for line in found:
        print(f"check_licence_copies: {line}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
