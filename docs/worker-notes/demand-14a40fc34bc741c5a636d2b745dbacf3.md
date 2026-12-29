Task: clear the reported govet shadow in go/uncertain.go with behavior unchanged.
Read the repository rules and inspect the named site and relevant gate commands.
Make the smallest local scope fix; preserve arithmetic and all public signatures.
Run the focused Go checks and applicable lint checks; the factory will run the full gate.
Inspected the named site: replaced the shadowing declaration with assignment to the named error result; the base has no Go baseline entry to lower. Running Go validation next.
The lint policy checker passed (one existing Rust baseline exception). A Go test command at the repository root failed because the module is in go/; the corrected Go commands and workspace clippy are running. The diff changes only := to = at the reported site.
Workspace clippy passed in 24.39 seconds. Go tests passed (ricemath.com/interp, 1.312 seconds); vet, lint, and formatting checks continue. Fixture manifest check passed for all 10 files; full gate remains delegated to the factory per the session rule.
