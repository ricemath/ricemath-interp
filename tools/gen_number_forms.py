"""Check and join number-form lists; generate module lists from public APIs."""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = [
    "function", "f64", "f32", "uncertain", "ratio", "integer", "formula", "example", "reason"
]
HEAD = "\t".join(COLUMNS) + "\n"


def modules() -> list[str]:
    """Return source modules with public functions."""
    result = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        module = path.relative_to(ROOT / "src").with_suffix("").as_posix()
        if module in {"lib", "number"} or "generated/" in module:
            continue
        text = re.sub(r"//[^\n]*", "", path.read_text(encoding="utf-8"))
        if re.search(r"^pub (?:const )?fn \w+", text, re.MULTILINE):
            result.append(module)
    return result


def joined(listed: list[str]) -> str:
    """Build the combined TSV from module lists."""
    out = "module\t" + HEAD
    for module in listed:
        for line in (LISTS / f"{module}.tsv").read_text(encoding="utf-8").splitlines()[1:]:
            if not line.startswith("#"):
                out += f"{module}\t{line}\n"
    return out


def check(*, complete: bool) -> None:
    """Check list presence and consistency of the joined list."""
    listed = (
        sorted(p.relative_to(LISTS).with_suffix("").as_posix() for p in LISTS.rglob("*.tsv"))
        if LISTS.is_dir()
        else []
    )
    missing = [m for m in modules() if m not in listed]
    if complete and missing:
        sys.exit("\n".join(f"{m}: no docs/number-forms/{m}.tsv" for m in missing))
    lines = JOINED.read_text(encoding="utf-8").splitlines() if JOINED.is_file() else []
    names = {line.split("\t")[0] for line in lines[1:]}
    expected = (
        joined([m for m in listed if complete or m in names]).splitlines()
        if complete or lines
        else []
    )
    if lines and lines != expected:
        sys.exit("docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join")
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run the requested command."""
    args = sys.argv[1:]
    if args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    elif args == ["--join"]:
        text = joined([m for m in modules() if (LISTS / f"{m}.tsv").is_file()])
        JOINED.write_text(text, encoding="utf-8")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
