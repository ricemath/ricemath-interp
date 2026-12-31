This attempt fixes the reported Pyright error in the language parity checker.
Read PLAN.md and AGENTS.md before editing implementation files.
Preserve the checker behavior and use focused type, lint, and parity checks.
The full project gate is reserved for the factory as instructed by the session budget.
Reproduced Pyright reportAttributeAccessIssue at line 119 before changing the checker.
Replaced Row.__args__ with typing.get_args(Row), preserving the tuple field count and validation.
Pyright now reports 0 errors; Ruff passes with tools/lint/ruff.toml.
The complete 50-language-functions gate step passed: five Node regression tests, self-test, default parity check, and compiled C export comparison (142 functions, 13 languages).
Finished: only the checker and required worker notes changed; the full gate was not run under the explicit session restriction and remains for the factory.
