# Source register

This folder says where the method of each public function comes from, and how far that statement is true.
`python3 -I tools/bibliography.py --check` (in `tools/gate.sh`) fails when the register is wrong.
`python3 -I tools/bibliography.py --write` makes the generated files: `works.bib`,
`docs/pages/bibliography.md`, the `# References` part of each rustdoc of a registered function, a
**Sources** paragraph for each function in `docs/pages/functions.md`, and one README line.

Source rule: AGENTS.md section 1 (owner decision of 2026-12-25). A free paper gives the formula, not the right
to copy its text, tables or figures. Write "the formula is published in ...". A function whose only source
is a paid standard stays in the gap list with the reason "only a paid standard; closed by the owner's
decision of 2026-12-25". No function of part 1 is in that case.

## works.toml

One table for each work, named by first author and year, for example `[akima1970]`. Keys: `kind` (paper,
book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist
`container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says where the
publication data were checked and the date, or "no". It proves the publication data, not that the work
was read.

## functions.toml

One table for each public function: `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain
accessors of a type. Keys:

- `kind`: published (a correlation or standard), textbook, derived (this repository derives it),
  definition (a definition or simple helper), algorithm, constants, same-as (a bulk, `_u`, `_into` or
  typed form; `of` = the plain function; no refs).
- `method`: `docs/methods/<module>.md#<heading>`. Not for same-as.
- `refs`: list of `{work, locator, read, via, role}`. `read` is `direct`, `via` (then `via` = the key of the
  work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also. A work that
  nobody read has `read = "none"` and `locator = "missing"`.
- `note`: a difference between a given fact and the code, or between the spec and the register.

## docs/methods/

A section for each function that is not same-as: what it calculates, the equation with symbols and units,
the steps that the code does, the valid range and errors, and the derivation or the source.

## Gap lists

`docs/missing-citations.txt` has `name<TAB>reason` for each function that is not complete.
`docs/bibliography/first-gaps.txt` has the names at the start; it only gets shorter.

A function is complete when it is: definition or derived, with the definition or a full derivation in its
section; or another kind with one ref that has a locator and `read` direct or via; or same-as a complete
function. Fitted coefficients cannot be derived.

## Spec citations

A spec citation of a publication has `work: <key>`. Its `read` may not say more than the register.
Four specs of part 1 (`floater_hormann*`, `barycentric_rational_*`) say `read: via` with the task text as
the source; nobody read the work, so the register says `none` and those specs have no `work` key until
the work is read.
