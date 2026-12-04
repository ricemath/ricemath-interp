"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names one public item (`kind: fn`, `struct` or `enum`) of a module declared in
src/lib.rs, has the keys below, a `read:` value for each citation (and a `via:` line for each
`read: via`), the routes O, S and P, each with a test file, and fixture item names that have
rows in tests/fixtures/ (or `all`). Each top-level `pub fn`, `pub struct` and `pub enum` of an
item module has a spec. A spec has status `implemented` exactly when its item exists; then
its test files exist and, for a struct, each method of `methods` exists. A planned spec names
the row that the stub doc of its module names.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "grid",
    "cubic",
    "linear",
    "spline",
    "periodic",
    "pchip",
    "akima",
    "batch",
    "bilinear",
    "bicubic",
]
KEYS = [
    "name",
    "kind",
    "module",
    "status",
    "row",
    "signature",
    "summary",
    "fixture",
    "formulas",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}
FIXTURES = ["slopes.tsv", "points.tsv", "integrals.tsv", "grid2d.tsv"]


def snake(name: str) -> str:
    """Convert an item name to its spec file stem."""
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def check_signature(
    top: dict[str, str], where: pathlib.Path, methods: list[str]
) -> list[str]:
    """Return diagnostics for check signature."""
    errors = []
    name, kind = top["name"], top["kind"]
    sig = top["signature"].strip('"')
    if kind == "fn":
        if not sig.startswith(f"pub fn {name}<") and not sig.startswith(
            f"pub fn {name}("
        ):
            errors.append(f"{where}: signature does not name pub fn {name}")
    elif kind == "struct":
        if sig != f"pub struct {name}<T>":
            errors.append(f"{where}: signature is not pub struct {name}<T>")
        if "methods" not in top or not methods:
            errors.append(f"{where}: a struct spec needs methods")
    elif kind == "enum":
        if not re.fullmatch(rf"pub enum {name}(<T>)?", sig):
            errors.append(f"{where}: signature is not pub enum {name}")
    else:
        errors.append(f"{where}: kind must be fn, struct or enum")
    return errors


def check_validation(
    top: dict[str, str], text: str, where: pathlib.Path, fixture_names: set[str]
) -> list[str]:
    """Return diagnostics for check validation."""
    errors = []
    names = [n.strip() for n in top["fixture"].strip('"').split(",")]
    errors.extend(
        f"{where}: fixture {n} has no rows in tests/fixtures/"
        for n in names
        if n != "all" and n not in fixture_names
    )
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != len(
        re.findall(r"^\s+via:", text, re.MULTILINE)
    ):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "S"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, S and P, each with a test")
    return errors


def check_status(
    top: dict[str, str], text: str, where: pathlib.Path, source: str, exists: bool
) -> list[str]:
    """Return diagnostics for check status."""
    errors = []
    name, kind, mod, status = top["name"], top["kind"], top["module"], top["status"]
    methods = re.findall(r'^  - "pub fn (\w+)[<(]', text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif exists != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but pub {kind} {name} in src/{mod}.rs exists: {exists}"
        )
    elif status == "implemented":
        errors += [
            f"{where}: test file {t} missing" for t in tests if not (ROOT / t).is_file()
        ]
        errors += [
            f"{where}: method pub fn {m} is not in src/{mod}.rs"
            for m in methods
            if not re.search(rf"^\s+pub fn {m}[<(]", source, re.MULTILINE)
        ]
    elif f"Row `{top['row']}`" not in source:
        errors.append(
            f"{where}: the stub doc of src/{mod}.rs does not name the row {top['row']}"
        )
    return errors


def collect_items(
    lib: str, errors: list[str]
) -> tuple[dict[str, tuple[str, str]], dict[str, str]]:
    """Read declared item modules and collect their public items."""
    items, sources = {}, {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(
                f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs"
            )
            continue
        sources[mod] = path.read_text(encoding="utf-8")
        for kind, name in re.findall(
            r"^pub (fn|struct|enum) (\w+)", sources[mod], re.MULTILINE
        ):
            items[name] = (kind, mod)
    return items, sources


def main() -> None:
    """Validate specs against source items and fixture routes."""
    errors = []
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fixture_names = set()
    for fx in FIXTURES:
        text = (ROOT / "tests" / "fixtures" / fx).read_text(encoding="utf-8")
        fixture_names |= {
            line.split("\t", 1)[0]
            for line in text.splitlines()
            if not line.startswith("#")
        }
    items, sources = collect_items(lib, errors)
    seen = set()
    for spec in sorted((ROOT / "spec").glob("*.yaml")):
        text = spec.read_text(encoding="utf-8")
        top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
        where = spec.relative_to(ROOT)
        missing = [k for k in KEYS if k not in top]
        if missing:
            errors.append(f"{where}: missing keys {missing}")
            continue
        name, kind, mod, status = top["name"], top["kind"], top["module"], top["status"]
        seen.add(name)
        if spec.stem != snake(name):
            errors.append(
                f"{where}: file name differs from the name {name} in snake case"
            )
        if mod not in sources:
            errors.append(f"{where}: module {mod} is not an item module")
            continue
        methods = re.findall(r'^  - "pub fn (\w+)[<(]', text, re.MULTILINE)
        errors.extend(check_signature(top, where, methods))
        errors.extend(check_validation(top, text, where, fixture_names))
        errors.extend(
            check_status(top, text, where, sources[mod], items.get(name) == (kind, mod))
        )
    errors += [
        f"src/{mod}.rs: pub {kind} {n} has no spec/{snake(n)}.yaml"
        for n, (kind, mod) in items.items()
        if n not in seen
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(
        f"check_specs: {len(seen)} specs, {len(items)} public items implemented, all consistent"
    )


if __name__ == "__main__":
    main()
