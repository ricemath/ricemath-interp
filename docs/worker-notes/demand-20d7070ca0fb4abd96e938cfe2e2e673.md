Implement the JavaScript wrapper, declarations, package metadata, and WebAssembly documentation.
Read the existing ABI before mapping named calls and decode errors directly from module memory.
Validate the required Node examples and edge cases, then run tools/gate.sh.
Keep changes within the task files and this required progress record; leave git writes to the launcher.
ABI review complete: 17 names discovered at runtime; Node 22 and wasm target available. Initial import fails because wrapper is absent.
- 2026-12-01T10:34:14Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-20d7070ca0fb4abd96e938cfe2e2e673.md.
Wrapper, declarations, metadata, and documentation written. Checking required examples and all named members next.
- 2026-12-01T10:36:14Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-20d7070ca0fb4abd96e938cfe2e2e673.md, wasm/js/interp.d.ts, wasm/js/interp.js, wasm/js/package.json.
Release wasm build passed. Required Node output: 18 {"value":4.5,"dx":-1,"dy":3}.
Required error output: InterpError 7 outside_grid. Preserve these outputs in the launcher commit message.
Focused Node assertions passed for every named method in both precisions, typed-array inputs, end/outside options, decoded error fields, rejected calls, owned results, memory growth, and all load input forms.
Export, declaration member, and package metadata checks passed. tools/gate.sh exited 0 with final line GATE GREEN, including the installed microcontroller target.
Complete: all four task files are implemented and verified; no remaining work. Git writes and publishing were left to the launcher and owner.
