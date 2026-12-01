Task: finish the remaining how-to guides and guide index.
Compare README task groups with part 1 pages and use repository specs for claims.
Add runnable public-API examples and verify local links.
Run focused documentation tests and the declared project gate.
Confirmed five existing pages; only the rectilinear grid task remains. Added coverage and link checks before writing the missing page and index.
Observed three expected failures for missing documentation. Wrote the grid guide, six-page index and runnable example; corrected the coverage check to exclude the index self-link.
All 12 focused documentation tests pass in under one second; all local README and guide links resolve. Full gate is running; fixture, spec, documentation, formatting and clippy checks have passed.
Complete: all six README task groups have guide pages and question mappings. All 12 documentation tests passed; the full tools/gate.sh run ended GATE GREEN, including C and WebAssembly checks.
