Implement the bilinear row within its assigned source, test, and spec files.
Read the repository plan, provenance, stub, and oracle formulas before implementation.
First prove the new replay tests fail against the stub, then add the implementation and properties.
Run the focused Rust tests and the declared gate, preserving fixtures and shared code.
Confirmed the new replay tests fail with the missing bilinear import; read the oracle operation order and now implement the function and route P properties.
All six initial focused tests passed, including 140 replay rows and 17 error rows per type; added overflow checks for value and each partial, then started the full gate.
Finished: gate exited 0 with GATE GREEN; seven bilinear tests, doctest, clippy, fixture/spec checks, and host no_std tests passed. Microcontroller build was skipped because its target is absent. Only the assigned three row files and required worker notes changed; shared code, tools, and fixtures remain unchanged.
