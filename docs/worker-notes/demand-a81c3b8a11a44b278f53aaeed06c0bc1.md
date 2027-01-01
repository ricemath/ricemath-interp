# INTERP-NUMBER-FORMS-INDEX notes
- Plan: run gen_number_forms --check --complete, write lists for modules that lack one, run --join.
- Add tests/number_forms.rs (verbatim from task), add Number types text to README and functions page, run focused tests only.
- Run lint commands for changed files; no whole gate.
- tests/number_forms.rs written; lists batch written (f32/ratio off), join done, --check --complete OK. Next: focused test via packaged crate, then docs.
- number_forms packaged test: 2 passed. README + functions.md paragraphs added. Next: pages/readme focused tests, commit.
- Last: rustfmt+clippy clean on tests/number_forms.rs. readme_and_guide_links fails on pre-existing README link docs/pages/bibliography.md (present at start, not mine). Committing; finishing.
