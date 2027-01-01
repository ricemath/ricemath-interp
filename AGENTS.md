# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points I1 to I14, input rules R1 to R7, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: mpmath, numpy and scipy for the oracle; no code of another
   library). To add a source: check its licence, then add a row to `PROVENANCE.md` first.
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
2. **Source denylist. Do not read, run or copy:** Numerical Recipes (any edition, book code or text), GSL and
   any other GPL or LGPL code, and the source of Boost. Do not read or copy the source code of scipy's
   interpolators or of FITPACK: scipy is called as route X by the generator only. Textbooks and papers may be
   read only within the owner decision of 2026-12-25 above.
3. Write the Rust code new from the formulas in the spec.
4. Dependencies of the library: `libm`, and the shared number crate (alias `num_core`), the checked copy in
   vendor/generated/num-core/ (owner decision 2026-11-28). No other dependency, no
   dev-dependency and no other ricemath crate without the owner's approval.
5. Code and comments name no build box, no person other than the copyright holder and the authors of cited
   sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the methods in
   `tools/oracle/methods.py`. Never type a fixture value.
2. A row may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, do not
   "fix" the fixture to make a test pass: write what you found in the commit message.
3. If a correct implementation with the forms of the spec cannot reach the tolerance of a row, do not change
   the fixture and do not loosen the check. Commit the rest, and write in the commit message the line
   `FIXTURE-TOLERANCE: <item> case <case> <type>: error <e> eps*scale, k = <k>` for each such row.
4. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
5. A validation route must not call the code under test. Route O (exact rational arithmetic), route S (a
   second calculation in mpmath at 60 digits) and route X (scipy in double, a coarse check inside the
   generator) share no code with the crate. Route P (properties) is checked by `tests/common/mod.rs` and in
   the test files with the crate's own functions.
6. The fixture header names the generator, its version, the Python, mpmath, numpy and scipy versions, the date
   and the precision. The tolerances are defined in that header and in `tests/common/mod.rs`, not in a test
   of one item.
7. The generator needs mpmath, numpy and scipy. The gate does not run it and needs none of them.

## 3. One file set per row

1. An item row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec files (`spec/<item>.yaml`). It adds nothing to `src/lib.rs`,
   `src/float.rs`, `src/error.rs`, `src/grid.rs`, `src/cubic.rs`, `src/linear.rs`, `tests/common/`, `tools/`,
   `README.md`, `PLAN.md` or `Cargo.toml`.
2. The stub module doc gives the signatures to write. Keep them exactly. Replace the stub doc with the doc
   of the finished module.
3. When an item exists, set `status: implemented` in its spec. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no new
   `allow` of a lint, no `todo!()`, no `unimplemented!()`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary or the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `unsafe_code = "forbid"`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in the
   repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the row
   that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. An item of a module is called by its module path in the tests of its row (for example
   `ricemath_interp::pchip::pchip_slopes`). Only the report row adds re-exports at the crate root.
9. Every test file starts with a `//!` doc line (the lint `missing_docs` is a gate error without it), then
   `mod common;`.

## 4. Citation rule

0. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in `docs/methods/`; `python3 -I tools/bibliography.py --check` (in the gate) fails without them. Form: `docs/bibliography/README.md`. Run `--write` to make the generated files.

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, DOI or locator that you did not read. A missing locator is
   written `missing`. A paper or textbook that was not read is cited `read: none`.

## 5. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing: the caller gives every
   slice, and each routine states the length it needs. All math that is not exact in IEEE 754 arithmetic goes
   through `libm` (through the `Float` trait), so results are bit-identical on every platform.
3. Every public item has a spec in `spec/` with the routes O, S and P, all tested through
   `tests/common/mod.rs` and the test file of its row.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and needs only cargo and python3 (standard library).
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.

7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.

8. The Ada crate `ada/` (`ricemath_interp`, Ada 2022) ports the public API. Ada rows edit only `ada/` and do not edit `tools/gate.sh`. An error is a value, not an exception. Units with float arithmetic use `SPARK_Mode => Off` with a one-line reason. Write a lint exception only as `pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<reason>")` with the matching `Exempt_Off`, or `pragma Warnings (Off, "<text>", Reason => "<reason>")`. The gate builds in `target/ada`, so the build leaves no file under `ada/`.

8. The Perl dist `perl/` (Math::RiceMath::Interp) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

9. The MATLAB/Octave functions (`ricemath.interp`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `INTERP`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

12. The Java package `java/` (`com.ricemath.interp`) binds the C library with the Foreign Function and Memory API (Java 22 and newer, no JNI, no third-party package); Java rows edit only `java/` (the page row also `tools/check_pages.py` and the user pages), keep the Java step of `tools/gate.sh` green (`javac -Xlint:all -Werror`, tests that are plain programs with a `main`, `javadoc -Xdoclint:all` with no warning) and add at most 30 new files.

## 6. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, input rules, rows, later work |
| `src/float.rs`, `src/error.rs` | The shared API: `Float`, `Error` and the result checks (seed; rows do not edit) |
| `src/grid.rs` | `check_grid`, `check_values`, `find_interval`, `Extrapolate` (seed) |
| `src/cubic.rs` | `PiecewiseCubic`: value, derivatives, integral of a cubic in Hermite form (seed; the model for every row) |
| `src/linear.rs` | `Linear` (seed) |
| `src/<module>.rs` | One module per row; the stub doc names its row and signatures |
| `tests/common/mod.rs` | Fixture reader and replay helpers (seed; rows do not edit) |
| `tests/cubic.rs`, `tests/linear.rs` | The tests of the seed items (the model for every test file) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The methods (exact, mpmath, float mirror) and the fixture generator |
| `spec/` | One spec per public item |
| `docs/` | Generated reports and the release checklist (made by rows) |

## C library error details

- Every fallible C function takes a last `rm_interp_error_detail *detail`; null is allowed.
- `status_name`, `error_kind`, `error_kind_name` and `version` have no detail argument.
- Keep errors as `Fault` until `finish` writes the whole struct once, all zero on success.
- Validate and compute, write any successful output, then write detail and return the code.
- The code names the C argument; `field` preserves the core field or result name before aliasing.
- Use one disjoint struct per call in progress; no stored error or mutable library state.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio` (integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to `src/generated/` and the list to `docs/number-forms/MODULE.tsv`. Edit only the columns formula, example and reason of that list. Never edit a generated file. When you change a public function, run `--write` for its module, then `--join` when `docs/number-forms.tsv` exists. `--check` accepts a module with no list.

## Language folders

- `kotlin/`, `php/`, `swift/` and `vb/` each have a package, tests, a page and their own `gate.sh`. A task of one language changes only its folder and its generator in `tools/`.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the functions a language does not have yet | `tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with `python3 -I tools/check_language_functions.py --write`. After a merge conflict in tools/language_gaps.txt or in this folder: take the version of the base (when the base does not have the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of finished functions. |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

`cargo test --offline` must also pass in a fresh clone where `tools/parts.py --write` never ran. A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR); it uses no `include_str!` and no read_to_string of a joined file. A test that reads files outside of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
