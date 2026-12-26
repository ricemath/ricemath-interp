"""Source register of the public functions (standard library only).

python3 -I tools/bibliography.py --check [--root DIR]   fail on a bad register or generated file
python3 -I tools/bibliography.py --write [--root DIR]   write the generated files

Reads docs/bibliography/works.toml, functions.toml, docs/missing-citations.txt,
docs/bibliography/first-gaps.txt, docs/methods/*.md, src/*.rs, src/*/mod.rs and spec/*.yaml.
Writes docs/bibliography/works.bib, docs/pages/bibliography.md, the "# References" part of each
rustdoc of a registered function, a "Sources" line of each section of docs/pages/functions.md and
one README.md line. See docs/bibliography/README.md for the form.
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = ("none", "via", "direct")
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
BIB_TYPE = {"paper": "article", "book": "book", "report": "techreport"}
README_MARK = "<!-- bibliography -->"
REF_HEAD = "# References"


def discover(root: Path) -> dict[str, tuple[str, int]]:
    """Map each public function name (`f` or `Type::m`) to (src file, 0-based line)."""
    found: dict[str, tuple[str, int]] = {}
    paths = sorted((root / "src").glob("*.rs")) + sorted((root / "src").glob("*/mod.rs"))
    for path in paths:
        rel = path.relative_to(root / "src").as_posix()
        lines = path.read_text().splitlines()
        pub_types = {m.group(2) for ln in lines if (m := re.match(r"pub (struct|enum) (\w+)", ln))}
        cur = None
        for i, ln in enumerate(lines):
            if ln.startswith(("mod tests", "#[cfg(test)]")):
                break
            if m := re.match(r"impl(?:<[^>]*>)?\s+(?:[\w:]+(?:<[^>]*>)?\s+for\s+)?(\w+)", ln):
                trait = " for " in ln.split("{")[0]
                cur = None if trait or m.group(1) not in pub_types else m.group(1)
            elif ln.startswith("}"):
                cur = None
            if m := re.match(r"pub (?:const )?fn (\w+)", ln):
                found[m.group(1)] = (rel, i)
            elif cur and (m := re.match(r"    pub (?:const )?fn (\w+)", ln)):
                found[f"{cur}::{m.group(1)}"] = (rel, i)
    return found


def load(root: Path) -> tuple[dict, dict, dict[str, str], set[str]]:
    """Read the register files."""
    bib = root / "docs/bibliography"
    works_path = bib / "works.toml"
    funcs_path = bib / "functions.toml"
    works = tomllib.loads(works_path.read_text()) if works_path.exists() else {}
    funcs = tomllib.loads(funcs_path.read_text()) if funcs_path.exists() else {}
    gaps: dict[str, str] = {}
    gp = root / "docs/missing-citations.txt"
    if gp.exists():
        for ln in gp.read_text().splitlines():
            if ln.strip():
                name, _, reason = ln.partition("\t")
                gaps[name] = reason
    fp = bib / "first-gaps.txt"
    if fp.exists():
        first = {ln.strip() for ln in fp.read_text().splitlines() if ln.strip()}
    else:
        first = set()
    return works, funcs, gaps, first


def slug(heading: str) -> str:
    """Return the anchor of a markdown heading."""
    s = heading.strip().lower().replace(" ", "-")
    return re.sub(r"[^a-z0-9_-]", "", s)


def has_heading(root: Path, method: str) -> bool:
    """Return whether `docs/methods/<m>.md#<anchor>` names an existing heading."""
    path, _, anchor = method.partition("#")
    f = root / path
    if not path.startswith("docs/methods/") or not anchor or not f.is_file():
        return False
    return any(
        slug(m.group(1)) == anchor
        for m in (re.match(r"#{1,6}\s+(.*)", ln) for ln in f.read_text().splitlines())
        if m
    )


def lookup(funcs: dict, name: str) -> dict | None:
    """Return the entry of a function: its own, or the `Type::*` entry of its type."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::", maxsplit=1)[0] + "::*")
    return None


def complete(root: Path, funcs: dict, name: str, seen: tuple[str, ...] = ()) -> bool:
    """Return whether a function is complete by the rule of docs/bibliography/README.md."""
    e = lookup(funcs, name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(root, funcs, e.get("of", ""), (*seen, name))
    if kind in ("definition", "derived"):
        return has_heading(root, e.get("method", ""))
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "") not in ("", "missing")
        for r in e.get("refs", [])
    )


def spec_citations(root: Path) -> Iterator[tuple[str, str | None, str | None]]:
    """Yield (spec file, work key or None, read) for each spec citation."""
    for p in sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []:
        inside = False
        entries: list[list[str | None]] = []
        for ln in p.read_text().splitlines():
            if re.match(r"^\S", ln):
                inside = ln.startswith("citations:")
            if not inside:
                continue
            if m := re.match(r"\s*- source:", ln):
                entries.append([None, None])
            elif entries and (m := re.match(r"\s+work:\s*\"?([\w.-]+)\"?", ln)):
                entries[-1][0] = m.group(1)
            elif entries and (m := re.match(r"\s+read:\s*(\w+)", ln)):
                entries[-1][1] = m.group(1)
        for w, r in entries:
            yield p.name, w, r


def _entry_errors(root: Path, works: dict, name: str, e: dict, found: dict) -> list[str]:
    """Faults of one register entry."""
    errs: list[str] = []
    if e.get("kind") not in KINDS:
        errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if e.get("kind") == "same-as":
        if e.get("of") not in found:
            errs.append(f"{name}: same-as needs `of` = a public function")
        if e.get("refs"):
            errs.append(f"{name}: same-as has no refs")
    elif not has_heading(root, e.get("method", "")):
        errs.append(
            f"{name}: method heading missing; write "
            '`method = "docs/methods/<module>.md#<heading>"` and the section'
        )
    for r in e.get("refs", []):
        errs += _ref_errors(works, name, r)
    return errs


def _ref_errors(works: dict, name: str, r: dict) -> list[str]:
    """Faults of one ref."""
    w = r.get("work")
    errs: list[str] = []
    if w not in works:
        errs.append(f"{name}: ref names no work {w!r}; add [{w}] to docs/bibliography/works.toml")
    if r.get("read") not in READS:
        errs.append(f"{name}: ref {w}: read must be direct, via or none")
    if r.get("role") not in ROLES:
        errs.append(f"{name}: ref {w}: role must be one of {sorted(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in works:
        errs.append(
            f"{name}: ref {w}: read is via; write `via` = the key of the work that was read"
        )
    if r.get("read") in ("direct", "via") and r.get("locator", "") in ("", "missing"):
        errs.append(f"{name}: ref {w}: a direct or via ref needs a locator that was read")
    return errs


def _gap_errors(root: Path, funcs: dict, gaps: dict, first: set, found: dict) -> list[str]:
    """Faults of the gap list."""
    errs: list[str] = []
    for name in sorted(gaps):
        if name not in found:
            errs.append(f"{name}: gap names no public function in src/; remove the line")
        if name not in first:
            errs.append(
                f"{name}: gap is not in docs/bibliography/first-gaps.txt; "
                "the list only gets shorter"
            )
        if complete(root, funcs, name):
            errs.append(f"{name}: function is complete; remove it from docs/missing-citations.txt")
    errs.extend(
        f"{name}: function is not complete; add `{name}<TAB>reason` to docs/missing-citations.txt"
        for name in sorted(found)
        if lookup(funcs, name) is not None and name not in gaps and not complete(root, funcs, name)
    )
    return errs


def _spec_errors(root: Path, works: dict, funcs: dict) -> list[str]:
    """Faults of the spec citations that name a work."""
    best: dict = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            rd = READS.index(r["read"]) if r.get("read") in READS else 0
            best[r.get("work")] = max(best.get(r.get("work"), 0), rd)
    errs: list[str] = []
    for spec, w, rd in spec_citations(root):
        if w is None:
            continue
        if w not in works:
            errs.append(f"spec/{spec}: citation work {w!r} is not in works.toml")
        elif rd in READS and READS.index(rd) > best.get(w, 0):
            errs.append(f"spec/{spec}: read {rd} says more than the register for {w}")
    return errs


def problems(root: Path) -> list[str]:
    """Every failure of the register, each with the name and what to write."""
    works, funcs, gaps, first = load(root)
    found = discover(root)
    errs: list[str] = [
        f"{name}: public function has no entry; add it to docs/bibliography/functions.toml "
        "or to docs/missing-citations.txt"
        for name in sorted(found)
        if lookup(funcs, name) is None and name not in gaps
    ]
    for name in sorted(funcs):
        base = name.split("::")[0]
        matches_wild = name.endswith("::*") and any(n.startswith(base + "::") for n in found)
        if name in found or matches_wild:
            errs += _entry_errors(root, works, name, funcs[name], found)
        else:
            errs.append(f"{name}: entry names no public function in src/; remove it")
    errs += _gap_errors(root, funcs, gaps, first, found)
    errs += _spec_errors(root, works, funcs)
    # The written files are checked only when the register itself has no fault.
    if errs:
        return errs
    for path, text in sorted(generate(root, works, funcs, gaps, found).items()):
        f = root / path
        if not f.exists() or f.read_text() != text:
            errs.append(
                f"{path}: differs from what --write gives; "
                "run python3 -I tools/bibliography.py --write"
            )
    return errs


def short(work: dict) -> str:
    """`Akima (1970)` or `Fritsch and Butland (1984)`."""
    names = [a.split(",")[0] for a in work.get("authors", [])]
    if len(names) == 1:
        who = names[0]
    elif len(names) == 2:
        who = " and ".join(names)
    else:
        who = f"{names[0]} et al."
    return f"{who} ({work.get('year', '')})"


def place(work: dict) -> str:
    """Container, volume, issue and pages in one line."""
    s = work.get("container", work.get("publisher", ""))
    if "volume" in work:
        s += f" {work['volume']}" + (f"({work['issue']})" if "issue" in work else "")
    if "pages" in work:
        s += f", {work['pages']}"
    return s


READ_WORDS = {
    "direct": "read directly",
    "via": "taken from another work that was read",
    "none": "not read",
}


def refs_lines(works: dict, e: dict, gap: str | None) -> list[str]:
    """Build the text lines of a References block (without the comment mark)."""
    out = []
    if e.get("kind") == "same-as":
        out.append(f"Same method as `{e['of']}`.")
    else:
        out.append(f"Method: `{e['method']}`.")
    for r in e.get("refs", []):
        w = works[r["work"]]
        doi = f", doi:{w['doi']}" if "doi" in w else ""
        via = f" ({r['via']})" if r.get("via") else ""
        out.append(
            f"Source: {short(w)}, {place(w)}{doi}. Role: {r['role']}. Locator: {r['locator']}. "
            f"Read: {r['read']}{via}, {READ_WORDS[r['read']]}."
        )
    if e.get("note"):
        out.append(f"Note: {e['note']}")
    if gap is not None:
        out.append(f"Gap: {gap}.")
    return out


def _bib(works: dict) -> str:
    """Format the BibTeX file."""
    bib = []
    for key in sorted(works):
        w = works[key]
        fields = [
            ("author", " and ".join(w.get("authors", []))),
            ("title", w.get("title", "")),
            ("year", str(w.get("year", ""))),
            ("journal" if w["kind"] == "paper" else "howpublished", w.get("container", "")),
            ("volume", str(w.get("volume", ""))),
            ("number", str(w.get("issue", ""))),
            ("pages", w.get("pages", "")),
            ("publisher", w.get("publisher", "")),
            ("edition", w.get("edition", "")),
            ("doi", w.get("doi", "")),
            ("url", w.get("url", "")),
        ]
        body = "".join(f"  {k} = {{{v}}},\n" for k, v in fields if v)
        bib.append(f"@{BIB_TYPE.get(w['kind'], 'misc')}{{{key},\n{body}}}\n")
    return "% Generated by tools/bibliography.py --write. Do not edit.\n\n" + "\n".join(bib)


def _page(works: dict, funcs: dict, used: dict, counts: tuple[int, int, int]) -> str:
    """Format the bibliography page."""
    n_complete, total, n_gaps = counts
    page = [
        "# Sources and methods",
        "",
        "Generated by `tools/bibliography.py --write`. Do not edit by hand.",
        "",
        (
            f"{n_complete} of {total} public functions have a complete source entry. "
            f"{n_gaps} are in the gap list (`docs/missing-citations.txt`); "
            "a gap stays visible until it is closed."
        ),
        "",
        (
            "Publication data that carry a `checked` note were checked in a register on that date. "
            "That proves the publication data, not that the work was read."
        ),
        "",
    ]
    for key in sorted(works):
        w = works[key]
        doi = f" doi:{w['doi']}." if "doi" in w else ""
        authors = ", ".join(w.get("authors", []))
        page += [
            f"## {key}",
            "",
            f"{authors} ({w.get('year', '')}). {w.get('title', '')}. {place(w)}.{doi}",
            f"Publication data checked: {w.get('checked', 'no')}.",
        ]
        reads = sorted(
            {
                r["read"]
                for n in used.get(key, [])
                for r in (lookup(funcs, n) or {}).get("refs", [])
                if r["work"] == key
            }
        )
        read_text = ", ".join(READ_WORDS[x] for x in reads) if reads else "no function cites it yet"
        page.append(f"Read state: {read_text}.")
        fl = sorted(set(used.get(key, [])))
        page += ["Functions: " + (", ".join(f"`{n}`" for n in fl) if fl else "none") + ".", ""]
    return "\n".join(page)


def _doc_block(
    works: dict, funcs: dict, gaps: dict, lines: list[str], item: tuple[int, str]
) -> None:
    """Replace the References block in the rustdoc above line i, in place."""
    i, name = item
    entry = lookup(funcs, name)
    if entry is None:
        return
    ind = re.match(r"\s*", lines[i])
    ind_s = ind.group(0) if ind else ""
    j = i - 1
    while j >= 0 and lines[j].strip().startswith("#["):
        j -= 1
    if j < 0 or not lines[j].strip().startswith("///"):
        return
    k = j
    while k > 0 and lines[k - 1].strip().startswith("///"):
        k -= 1
    r = next((x for x in range(k, j + 1) if lines[x].strip() == "/// " + REF_HEAD), None)
    if r is not None:
        start = r - 1 if r > k and lines[r - 1].strip() == "///" else r
        del lines[start : j + 1]
        j = start - 1
    block = [f"{ind_s}///", f"{ind_s}/// {REF_HEAD}", f"{ind_s}///"]
    block += [f"{ind_s}/// - {t}" for t in refs_lines(works, entry, gaps.get(name))]
    lines[j + 1 : j + 1] = block


def _rustdoc(root: Path, works: dict, funcs: dict, gaps: dict, found: dict) -> dict[str, str]:
    """Build the source files with the generated References blocks."""
    by_file: dict[str, list[tuple[int, str]]] = {}
    for name, (fn, i) in found.items():
        if lookup(funcs, name) is not None:
            by_file.setdefault(fn, []).append((i, name))
    out: dict[str, str] = {}
    for fn, items in by_file.items():
        lines = (root / "src" / fn).read_text().splitlines()
        for item in sorted(items, reverse=True):
            _doc_block(works, funcs, gaps, lines, item)
        out[f"src/{fn}"] = "\n".join(lines) + "\n"
    return out


def _readme(rd: Path, n_complete: int, total: int) -> str:
    """Update the README with the one counts line."""
    line = (
        f"Sources and methods: {n_complete} of {total} public functions have a complete source "
        "entry; the others are listed with a reason. "
        f"See [docs/pages/bibliography.md](docs/pages/bibliography.md). {README_MARK}"
    )
    lines = rd.read_text().splitlines()
    hit = next((i for i, x in enumerate(lines) if README_MARK in x), None)
    if hit is not None:
        lines[hit] = line
        return "\n".join(lines) + "\n"
    at = next((i for i, x in enumerate(lines) if x.startswith("# ")), -1) + 1
    while at < len(lines) and not lines[at].strip():
        at += 1
    while at < len(lines) and lines[at].strip():
        at += 1
    lines[at:at] = ["", line]
    return "\n".join(lines) + "\n"


def generate(root: Path, works: dict, funcs: dict, gaps: dict, found: dict) -> dict[str, str]:
    """Return every generated file as path -> text."""
    used: dict[str, list[str]] = {}
    for name in sorted(found):
        for r in (lookup(funcs, name) or {}).get("refs", []):
            if r.get("work") in works:
                used.setdefault(r["work"], []).append(name)
    total = len(found)
    n_complete = sum(1 for n in found if complete(root, funcs, n))
    out: dict[str, str] = {
        "docs/bibliography/works.bib": _bib(works),
        "docs/pages/bibliography.md": _page(works, funcs, used, (n_complete, total, len(gaps))),
    }
    out.update(_rustdoc(root, works, funcs, gaps, found))
    fm = root / "docs/pages/functions.md"
    if fm.exists():
        out["docs/pages/functions.md"] = functions_page(fm.read_text(), works, funcs, gaps, found)
    rd = root / "README.md"
    if rd.exists():
        out["README.md"] = _readme(rd, n_complete, total)
    return out


def functions_page(text: str, works: dict, funcs: dict, gaps: dict, found: dict) -> str:
    """Put one **Sources:** paragraph at the end of each function section."""

    def norm(s: str) -> str:
        return re.sub(r"[^a-z0-9]", "", s.lower())

    byn = {norm(n): n for n in found}
    heads = list(re.finditer(r"^#{1,4} .*$", text, flags=re.MULTILINE))
    out, pos = [], 0
    for idx, m in enumerate(heads):
        if not m.group(0).startswith("### "):
            continue
        name = byn.get(norm(m.group(0)[4:]))
        end = heads[idx + 1].start() if idx + 1 < len(heads) else len(text)
        body = re.sub(r"\n\*\*Sources:\*\*[^\n]*\n?", "\n", text[m.end() : end]).rstrip("\n")
        if name is None:
            continue
        e = lookup(funcs, name)
        if e is None:
            s = f"**Sources:** not listed yet ({gaps.get(name, 'no entry')})."
        else:
            s = "**Sources:** " + " ".join(refs_lines(works, e, gaps.get(name)))
        out.append((m.end(), end, body + "\n\n" + s + "\n\n"))
    res = []
    for a, b, new in out:
        res += [text[pos:a], new]
        pos = b
    res.append(text[pos:])
    return "".join(res)


def main() -> int:
    """Run the CLI to check or write the bibliography files."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    a = ap.parse_args()
    root = Path(a.root)
    if a.write:
        works, funcs, gaps, _ = load(root)
        for path, text in generate(root, works, funcs, gaps, discover(root)).items():
            (root / path).parent.mkdir(parents=True, exist_ok=True)
            (root / path).write_text(text)
        return 0
    errs = problems(root)
    for e in errs:
        print(f"bibliography: {e}", file=sys.stderr)
    if not errs:
        print("bibliography: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
