"""Tests of tools/bibliography.py on a small sample (standard library only).

Run: python3 -I tests/bibliography/test_bibliography.py
Each failure of --check has a test (Given a sample with one fault, when the check runs, then the
problem names the function and what to write). Runs in well under 1 second.
"""

import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path

_spec = importlib.util.spec_from_file_location("bibliography", Path(__file__).resolve().parents[2] / "tools" / "bibliography.py")
assert _spec and _spec.loader
b = importlib.util.module_from_spec(_spec)
sys.modules["bibliography"] = b
_spec.loader.exec_module(b)

SRC = "/// Doc.\npub fn f(x: f64) -> f64 {\n    x\n}\n\n/// Doc.\npub fn g(x: f64) -> f64 {\n    x\n}\n"
WORKS = '[w1]\nkind = "paper"\nauthors = ["Doe, J."]\ntitle = "T"\nyear = 2000\ncontainer = "J"\nchecked = "no"\n'
FUNCS = (
    '["f"]\nkind = "published"\nmethod = "docs/methods/m.md#f"\n'
    'refs = [{ work = "w1", locator = "p. 3", read = "direct", role = "formula" }]\n'
    '["g"]\nkind = "definition"\nmethod = "docs/methods/m.md#g"\n'
)
METHODS = "# Methods\n\n## f\n\nText.\n\n## g\n\nText.\n"


def sample(tmp: Path, **over) -> Path:
    """Write a clean sample register under tmp, with the given files replaced."""
    files = {
        "src/m.rs": SRC,
        "docs/bibliography/works.toml": WORKS,
        "docs/bibliography/functions.toml": FUNCS,
        "docs/methods/m.md": METHODS,
        "docs/missing-citations.txt": "",
        "docs/bibliography/first-gaps.txt": "",
    }
    files.update({k.replace("__", "/").replace("_md", ".md"): v for k, v in over.items()})
    for rel, text in files.items():
        (tmp / rel).parent.mkdir(parents=True, exist_ok=True)
        (tmp / rel).write_text(text)
    (tmp / "spec").mkdir(exist_ok=True)
    for path, text in b.generate(tmp, *b.load(tmp)[:3], b.discover(tmp)).items():
        (tmp / path).parent.mkdir(parents=True, exist_ok=True)
        (tmp / path).write_text(text)
    return tmp


__all__ = ["Check"]


class Check(unittest.TestCase):
    """One test for each failure of the check."""

    def run_check(self, **over) -> list[str]:
        with tempfile.TemporaryDirectory() as d:
            return b.problems(sample(Path(d), **over))

    def has(self, errs: list[str], *words: str) -> None:
        self.assertTrue(any(all(w in e for w in words) for e in errs), errs)

    def test_clean_sample_passes(self):
        self.assertEqual(self.run_check(), [])

    def test_function_without_entry_fails_and_is_named(self):
        funcs = FUNCS.split('["g"]')[0]
        errs = b.problems(self.broken(funcs=funcs))
        self.has(errs, "g:", "no entry")

    def broken(self, funcs=None, gaps=None, first=None):
        """Make a clean sample, then change a register file without a new --write."""
        d = tempfile.mkdtemp()
        root = sample(Path(d))
        if funcs is not None:
            (root / "docs/bibliography/functions.toml").write_text(funcs)
        if gaps is not None:
            (root / "docs/missing-citations.txt").write_text(gaps)
        if first is not None:
            (root / "docs/bibliography/first-gaps.txt").write_text(first)
        return root

    def test_complete_function_in_gap_list_fails(self):
        errs = b.problems(self.broken(gaps="g\tx\n", first="g\n"))
        self.has(errs, "g:", "complete")

    def test_gap_name_not_in_first_gaps_fails(self):
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
        errs = b.problems(self.broken(funcs=funcs, gaps="f\tnot read\n", first=""))
        self.has(errs, "f:", "first-gaps.txt")

    def test_incomplete_function_not_in_gap_list_fails(self):
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
        self.has(b.problems(self.broken(funcs=funcs)), "f:", "not complete")

    def test_name_not_in_src_fails(self):
        self.has(b.problems(self.broken(funcs=FUNCS + '["h"]\nkind = "definition"\nmethod = "docs/methods/m.md#g"\n')), "h:", "no public function")
        self.has(b.problems(self.broken(gaps="h\tx\n", first="h\n")), "h:", "no public function")

    def test_ref_names_no_work_fails(self):
        self.has(b.problems(self.broken(funcs=FUNCS.replace('work = "w1"', 'work = "zz"'))), "f:", "zz")

    def test_missing_heading_fails(self):
        funcs = FUNCS.replace("m.md#g", "m.md#nope")
        self.has(b.problems(self.broken(funcs=funcs)), "g:", "method heading")

    def test_direct_ref_without_locator_or_via_key_fails(self):
        funcs = FUNCS.replace('"p. 3"', '"missing"')
        self.has(b.problems(self.broken(funcs=funcs)), "f:", "locator")
        via = FUNCS.replace('read = "direct"', 'read = "via"')
        self.has(b.problems(self.broken(funcs=via)), "f:", "via")

    def test_written_file_that_differs_fails(self):
        root = self.broken()
        (root / "docs/pages/bibliography.md").write_text("changed\n")
        self.has(b.problems(root), "bibliography.md", "differs")
        src = root / "src/m.rs"
        src.write_text(src.read_text().replace("Method:", "Methodx:"))
        self.has(b.problems(root), "src/m.rs", "differs")

    def test_spec_read_stronger_than_register_fails(self):
        root = self.broken()
        (root / "spec/f.yaml").write_text('citations:\n  - source: "Doe"\n    work: "w1"\n    read: via\n')
        (root / "docs/bibliography/functions.toml").write_text(FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"'))
        self.has(b.problems(root), "spec/f.yaml", "says more")

    def test_write_is_idempotent(self):
        root = self.broken()
        before = (root / "src/m.rs").read_text()
        for path, text in b.generate(root, *b.load(root)[:3], b.discover(root)).items():
            (root / path).write_text(text)
        self.assertEqual((root / "src/m.rs").read_text(), before)

    def test_function_in_a_module_folder_is_found(self):
        with tempfile.TemporaryDirectory() as d:
            root = sample(Path(d))
            (root / "src/sub").mkdir()
            (root / "src/sub/mod.rs").write_text("/// Doc.\npub fn h() {}\n")
            self.assertEqual(b.discover(root)["h"][0], "sub/mod.rs")
            self.has(b.problems(root), "h:", "no entry")


if __name__ == "__main__":
    unittest.main()
