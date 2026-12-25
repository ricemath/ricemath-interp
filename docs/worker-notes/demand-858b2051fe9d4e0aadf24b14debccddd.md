Start: review says gate exit 139 (R segfault at gate.sh:669 after rational tests). Plan: find which R test segfaults, fix R wrapper/C call.
- 2026-12-25T14:21:04Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-858b2051fe9d4e0aadf24b14debccddd.md.
- 2026-12-25T14:22:05Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-858b2051fe9d4e0aadf24b14debccddd.md.
Found: rm_r_nd linear3 gave 1-double out, core writes 4 -> heap overflow. Fixed with local o4[4]. Next: rebuild, rerun R tests, commit.
R tests all pass after fix. Committing.
