Inspect the failing public-item citation checks and current number module docs.
Add the missing function registry/citation metadata using the repository parts workflow.
Run focused Rust docs tests and relevant lint/bibliography checks; avoid the full gate per session instructions.
The docs checks exposed ExactNumber as a public item without a recognized no-spec citation case. Added its citation and updated the checker’s explicit no-spec list; a spec is not supported because number is private and traits are not collected as spec items. Focused number and fn_docs tests pass, as do bibliography, fmt, clippy, and lint checks. The full gate was intentionally not run per session rules.
Final state: focused validation is green; handing off for factory gate.
