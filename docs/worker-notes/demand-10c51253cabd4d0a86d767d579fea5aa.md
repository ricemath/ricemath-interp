I will inspect the existing Ada bicubic port and its tests.
I will reduce the reported 463 lines to the 400-line budget without changing behavior.
I will run the focused Ada tests and the declared project gate.
The existing Ada suite builds. I found repeated Hermite argument handling; I will simplify it and retain all bicubic tests.
Both precision test groups pass in the existing AUnit suite. Formatting expands argument lists, so further savings must come from shared test setup and validation.
All 13 AUnit tests pass after refactoring. Shared slope workspace and property setup retain the original checks; I am verifying the final line count and full gate.
The final Ada change is 397 lines including the 27 registration lines, below 400. All 13 AUnit tests pass; the full gate is running.
The gate stopped in the Rust tracked-text audit: it scanned 8 files although this checkout tracks 388. I am checking cached test paths; Ada build, formatting and all 13 AUnit tests pass.
A fresh Rust rebuild also fails the tracked-text audit with only 8 files scanned; direct git lists 388. This prevents GATE GREEN and is outside the Ada change.
Finished: reduced the reported 463 lines to 397, retained all coverage, and passed Ada compilation, gnatformat, and all 13 AUnit tests. gnatcheck is unavailable; the full gate needs its tracked-file audit rerun in the factory environment.
