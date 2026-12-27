"""Checks that every wheel in a folder carries the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

Each wheel must hold exactly one `*.dist-info/licenses/<name>` for each of
LICENSE-MIT, LICENSE-APACHE and NOTICE, and its bytes must equal the root file.
Line ends are compared as LF, because Windows can change them.
The script stops with exit 1 at the first problem; it uses only the standard library.
"""

import sys
import zipfile
from pathlib import Path

SOURCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def lf(data: bytes) -> bytes:
    """Return the bytes with Windows line ends turned into LF."""
    return data.replace(b"\r\n", b"\n")


def problems_in(wheel_path: Path, root: Path) -> list[str]:
    """Return the licence problems of one wheel, empty when it is correct."""
    found = []
    with zipfile.ZipFile(wheel_path) as wheel:
        names = wheel.namelist()
        for source in SOURCES:
            matches = [name for name in names if name.endswith(".dist-info/licenses/" + source)]
            if len(matches) != 1:
                found.append(f"{wheel_path.name}: {len(matches)} copies of {source}, want 1")
                continue
            if lf(wheel.read(matches[0])) != lf((root / source).read_bytes()):
                found.append(f"{wheel_path.name}: {source} differs from the root file")
    return found


def main(argv: list[str]) -> int:
    """Check every wheel in FOLDER and return the exit status."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    root = Path(__file__).resolve().parents[2]
    folder = Path(argv[1])
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: no wheel in {folder}", file=sys.stderr)
        return 1
    problems = []
    for wheel in wheels:
        problems.extend(problems_in(wheel, root))
    if problems:
        for line in problems:
            print("check_wheel_licences: " + line, file=sys.stderr)
        return 1
    print(f"check_wheel_licences: {len(wheels)} wheel(s) in {folder} carry the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
