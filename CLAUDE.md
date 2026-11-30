# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source rules, the fixture rule, the one-file-set-per-row
rule and the citation rule. They apply to every task here and override convenience.

Short form: never type a fixture value and never change a fixture; never read Numerical Recipes, GSL or other
GPL/LGPL code, Boost source, or the source of scipy's interpolators or FITPACK; a row edits only its own
module, test and spec files; put a new file in a folder, never in the repository root; never write a citation
locator you did not read; do not publish or push; keep `tools/gate.sh` green (`GATE GREEN`).
