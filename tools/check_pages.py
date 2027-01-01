"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Standard library only. `--self-test` runs the checks on small made-up pages.
"""

import re
import sys
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-interp/blob/main/"
_LANGS = [
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R", "r/README.md"),
    ("Perl", "docs/perl.md"),
    ("Java", "java/README.md"),
    ("Ada", "docs/ada.md"),
    ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"),
    ("COBOL", "cobol/README.md"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"),
    ("Excel", "docs/excel.md"),
    ("PHP", "php/README.md"),
    ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join(f"[{n}]({BASE}{p})" for n, p in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option."
)
MARKER = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:the\s+)?"
    r"(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "r/README.md",
    "go/README.md",
    "java/README.md",
    "csharp/README.md",
    "fortran/README.md",
    "cobol/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
]
PREP = "<!-- package: in preparation -->"
# Pages that must have a section, or a "Not in this language" name, for each function that
# functions.md documents under a #### header too.
DEEP_PAGES = (
    "python/README.md",
    "wasm/js/README.md",
    "docs/c-api.md",
    "r/README.md",
    "cobol/README.md",
)
NO_NOTES = ("functions.md", "under-construction.md")
# Pages that still have a fence fault on the base; remove a page from this list once it is repaired.
KNOWN_FAULT_PAGES = ()
FENCE = re.compile(r"^```(\w*)[^\n]*\n(.*?)^```", re.MULTILINE | re.DOTALL)
NUMBER_LINE = re.compile(r"[-+]?\d[\d.,eE+-]*")


def norm(name: str) -> str:
    """Lower-case a name and drop every sign that is not a letter or a digit."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def crate_functions(lib: str) -> list[str]:
    """Lower-case names in the `pub use` lines of the crate root."""
    # Generated forms follow their plain function's page; handwritten names stay checked.
    generated = {
        n for p in (Path(__file__).resolve().parents[1] / "src/generated").glob("*.rs")
        for n in re.findall(r"^pub fn (\w+)", p.read_text(), re.MULTILINE)
    }
    names = []
    for m in re.finditer(r"pub use [\w:]+::\{?([^;]*?)\}?;", lib):
        parts = [n.strip() for n in m.group(1).split(",")]
        # Generated forms follow their plain function's page.
        names += [
            n for n in parts
            if re.fullmatch(r"[a-z_0-9]+", n) and n not in generated
        ]
    return names


def sections(text: str, *, deep: bool = False) -> dict[str, str]:
    """Map the normal form of each ### header (and #### header when deep) to its text."""
    head = r"^#{3,4}" if deep else r"^###"
    parts = re.split(head + r" +(.+?) *$", text, flags=re.MULTILINE)
    return {norm(parts[i]): parts[i + 1] for i in range(1, len(parts) - 1, 2)}


def plain(section: str) -> str | None:
    """Return the In plain words paragraph of a section."""
    m = re.search(r"\*\*In plain words:\*\*[ \t]*(.+(?:\n(?!\n).+)*)", section)
    return " ".join(m.group(1).split()) if m else None


def strip_new(key: str) -> str:
    """Go writes NewLinear for Linear::new: move a leading new to the end."""
    return key[3:] + "new" if key.startswith("new") and len(key) > 3 else key


def check_functions(text: str, names: list[str]) -> list[str]:
    """Check that each function has a header and a paragraph."""
    errs = []
    secs = sections(text)
    for n in names:
        s = secs.get(norm(n))
        if s is None:
            errs.append(f"functions.md: no ### header for {n}")
        elif plain(s) is None:
            errs.append(f"functions.md: no In plain words paragraph for {n}")
    return errs


def outside_notes(text: str) -> str:
    """Return the text without a last ## Technical notes section."""
    cut = text.rfind("\n## Technical notes")
    if cut >= 0 and not re.search(r"^## ", text[cut + 3 :], re.MULTILINE):
        return text[:cut]
    return text


def check_page(
    path: str, text: str, fsecs: dict[str, str], deep: dict[str, str] | None = None
) -> list[str]:
    """Check one page; a page without the marker has no fault."""
    errs = []
    if MARKER not in text:
        return errs
    base = path.rsplit("/", 1)[-1]
    if LANGUAGES_LINE not in text:
        errs.append(f"{path}: Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{path}: footer text is missing or changed")
    if base not in NO_NOTES and not re.search(r"^## Release notes\s*$", text, re.MULTILINE):
        errs.append(f"{path}: ## Release notes is missing")
    errs += [f"{path}: banned text '{w}'" for w in BANNED if w in outside_notes(text)]
    if REGISTRY_ABSENCE.search(outside_notes(text)):
        errs.append(f"{path}: package is described as absent from a registry")
    if base in NO_NOTES or PREP in text:
        return errs
    if deep is not None and path in DEEP_PAGES:
        return errs + check_plain(path, text, deep, deep=True)
    return errs + check_plain(path, text, fsecs)


def fence_faults(text: str) -> list[str]:
    """Find a number line directly before a code block, and a text block with 'The tests are in'."""
    errs = []
    for m in FENCE.finditer(text):
        before = text[: m.start()].split("\n")
        if len(before) >= 2 and NUMBER_LINE.fullmatch(before[-2].strip()):
            errs.append(f"number line before a code block: {before[-2].strip()!r}")
        if m.group(1) == "text" and "The tests are in" in m.group(2):
            errs.append("text block holds 'The tests are in'")
    return errs


def check_plain(path: str, text: str, fsecs: dict[str, str], *, deep: bool = False) -> list[str]:
    """Check that the page keeps the In plain words text of each function it documents."""
    errs = []
    left = set()
    for m in re.finditer(r"^Not in this language: *(.+)$", text, re.MULTILINE):
        left |= {strip_new(norm(n)) for n in m.group(1).split(",")}
    psecs = {strip_new(k): v for k, v in sections(text, deep=deep).items()}
    for key, fs in fsecs.items():
        got = psecs.get(strip_new(key))
        if got is None and strip_new(key) not in left:
            errs.append(f"{path}: function {key} is not documented (see Not in this language)")
        elif got is not None and plain(got) != plain(fs):
            errs.append(f"{path}: function {key} has changed In plain words text")
    return errs


def run(root: str) -> list[str]:
    """Check functions.md and every user page under root."""
    top = Path(root)
    ftext = (top / "docs/pages/functions.md").read_text()
    names = crate_functions((top / "src/lib.rs").read_text())
    errs = check_functions(ftext, names)
    fsecs = {k: v for k, v in sections(ftext).items() if plain(v)}
    deep = {k: v for k, v in sections(ftext, deep=True).items() if plain(v)}
    files = PAGES + sorted(
        str(p.relative_to(top)) for pat in ("docs/*.md", "docs/pages/*.md") for p in top.glob(pat)
    )
    for f in dict.fromkeys(files):
        if (top / f).is_file():
            text = (top / f).read_text()
            errs += check_page(f, text, fsecs, deep)
            faults = fence_faults(text)
            if f in KNOWN_FAULT_PAGES:
                if not faults:
                    errs.append(
                        f"{f}: listed in KNOWN_FAULT_PAGES but has no fence fault; remove it"
                    )
            else:
                errs += [f"{f}: {x}" for x in faults]
    return errs


def self_test() -> None:
    """Run each check on small made-up pages."""
    lib = "pub use a::{foo_bar, Baz};\npub use b::qux;\n"
    assert crate_functions(lib) == ["foo_bar", "qux"]
    para = "**In plain words:** Tells"
    fun = f"### foo_bar\n\n{para} a thing.\n\n### qux::new\n\n{para} b.\n"
    assert not check_functions(fun, ["foo_bar", "qux::new"])
    assert check_functions(fun.replace("### qux", "### other"), ["foo_bar", "qux::new"])
    assert check_functions(fun.replace("**In plain words:**", "**Words:**"), ["foo_bar"])
    fs = {k: v for k, v in sections(fun).items() if plain(v)}
    head = f"# T\n\n{LANGUAGES_LINE}\n\n## Release notes\n\nx\n\n"
    good = (
        f"{head}### FooBar\n\n{para} a thing.\n\n### NewQux\n\n{para} b.\n\n{FOOTER}\n\n{MARKER}\n"
    )
    assert not check_page("p.md", good, fs), check_page("p.md", good, fs)
    assert not check_page("p.md", "no marker, fixture", fs)
    bad = {
        "Languages line": good.replace(LANGUAGES_LINE, "x"),
        "footer": good.replace("Kevin J. Rice, who", "Kevin, who"),
        "Release notes": good.replace("## Release notes", "## News"),
        "banned": good.replace("\nx\n", "\nsee PLAN.md\n"),
        "changed plain": good.replace("Tells b.", "Tells c."),
        "missing function": good.replace("### NewQux", "### Zed"),
        "registry absence": good.replace("\nx\n", "\nThe package is not on NuGet yet.\n"),
    }
    for what, text in bad.items():
        assert check_page("p.md", text, fs), what
    assert any("p.md" in error and "registry" in error for error in check_page(
        "p.md", bad["registry absence"], fs
    ))
    tech = good.replace(f"{FOOTER}\n\n{MARKER}\n", "")
    ok = tech + "## Technical notes\n\nsee PLAN.md\n\n" + FOOTER + "\n\n" + MARKER + "\n"
    assert not check_page("p.md", ok, fs)
    assert check_page("p.md", ok.replace("## Technical notes", "## Other"), fs)
    left = good.replace("### Zed", "").replace("### NewQux", "Not in this language: Qux::new\n")
    assert not check_page("p.md", left, fs)
    dfun = f"### G\n\n#### foo_bar\n\n{para} a thing.\n"
    ds = {k: v for k, v in sections(dfun, deep=True).items() if plain(v)}
    assert "foobar" in ds
    deep_ok = good.replace("### FooBar", "#### FooBar").replace(
        "### NewQux", "Not in this language: foo_bar\n"
    )
    dpage = good.replace("### NewQux\n\n" + para + " b.\n", "")
    assert not check_plain("p.md", dpage, ds, deep=True)
    assert check_plain("p.md", dpage.replace("### FooBar", "### Zed"), ds, deep=True)
    assert deep_ok
    cpage = good.replace("### FooBar", "### Zed")
    assert check_page("cobol/README.md", cpage, fs, ds), "cobol page misses a deep function"
    assert "cobol/README.md" in DEEP_PAGES
    prep = good.replace("### FooBar", "### Zed").replace("# T\n", f"# T\n\n{PREP}\n", 1)
    assert not check_page("kotlin/README.md", prep, fs), "in-preparation page has no fault"
    assert check_page("kotlin/README.md", prep.replace(PREP, ""), fs), "no line, no function text"
    assert check_page("kotlin/README.md", prep.replace("## Release notes", "## N"), fs)
    fence_good = "Output:\n\n```text\n6.25\n```\n\nThe tests are in the folder.\n"
    assert not fence_faults(fence_good), fence_faults(fence_good)
    num_bad = "**Example:**\n\n6.25\n```python\nprint(1)\n```\n"
    assert fence_faults(num_bad), "number line before code block is not found"
    tests_bad = "```text\nThe tests are in `x.py`.\n```\n"
    assert fence_faults(tests_bad), "'The tests are in' in a text block is not found"
    assert not fence_faults("```python\n42\n```\n"), "a number inside a code block is a fault"
    print("self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    problems = run(sys.argv[1] if len(sys.argv) > 1 else ".")
    print("\n".join(problems) or "pages ok")
    sys.exit(1 if problems else 0)
