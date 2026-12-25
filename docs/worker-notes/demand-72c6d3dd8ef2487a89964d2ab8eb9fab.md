Run: bloat 3914>3000 and scope findings. Cause: diff vs base includes inherited src/uncertain.rs, spec/*.yaml, tests/uncertain.rs from INTERP-VALUES-WITH-UNCERTAINTY-RS (not merged; base lacks them).
Cannot drop them without breaking capi build; cannot edit them (owner rule). Asking owner: wait for that row to merge.
