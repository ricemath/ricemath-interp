Implement the fixed WebAssembly gate task within its five product paths.
Add native fixture call traces, Node bit replay, and declaration checks without dependencies.
Verify deliberate declaration and wasm integral faults, restore sources, then run the project gate.
Record counts, timings, and limitations here for the launcher commit; do not write git metadata.
Confirmed Node and wasm32 target installed; inspected fixture schema, ABI dispatch and wrapper declarations. Implementing checks first, then native replay trace.
Added both Node checks and native row dispatcher; initial types test fails as expected before module build. Running native replay and wasm build next.
Native replay exposed short Hermite y being masked by packed slopes; omit d after short y to preserve the documented grid/value-first validation. Full replay and declaration checks now running.
Deliberate missing bicubic declaration: check-types exits 1 with Functions f64 assertion; declaration restored.
Deliberate wasm32-only cubic integral limits exchange: replay exits 1 and names cubic_integral; source restored, rebuilding correct module next.
Positive checks: types 3 exports/9 declarations/41 members; replay 14059 calls (7210 f64, 6849 f32), 15 wrapper checks. Both scripts finish under one second.
Fault checks: missing bicubic declaration exits 1 in 0.050s; wasm-only swapped cubic integral limits exit 1 in 0.590s and identify cubic_integral. Both injected changes restored.
Full project gate running; documentation records exact protocol and measured counts. No core, wrapper, fixture or Cargo changes retained.
Full gate exit 0; elapsed 32.665s; added WebAssembly step 1.678s including corrected wasm release rebuild.
