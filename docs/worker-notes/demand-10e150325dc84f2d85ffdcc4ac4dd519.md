I will inspect the repository plan and the listed C API and WebAssembly lint sites.
I will preserve public signatures and arithmetic order while replacing the listed lint exceptions.
I will update only the matching baseline counts and record focused checks and the project gate.
Removing the seven expectations exposed macro-generated C tests, not detail_layout alone; clippy now provides the failing regression check. I will type the test data and call tables, split the batch/grid cases, and check count conversion boundaries.
All seven listed exceptions are removed and both baseline rows are gone. Workspace clippy, the lint inventory check, and all C API/WebAssembly Rust tests pass, including count boundary tests; formatting was corrected before the full gate.
The full gate passed prerequisite checks, fixture hashes, documentation, formatting, clippy, and lint policy; workspace tests are in progress. Comparing against the authorized base confirms no changes to the public API files and exactly seven fewer baseline exceptions.
