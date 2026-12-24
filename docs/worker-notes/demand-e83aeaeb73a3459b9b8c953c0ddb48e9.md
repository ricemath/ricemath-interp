start: read AGENTS/PLAN, check src for existing scattered/rbf code, then add rbf module
plan: new src/scattered.rs (rbf fit/eval, idw), oracle gen_scattered.py -> tests/scattered_data, tests/scattered.rs, specs, docs. checking Error variants use in capi
wrote src/scattered.rs, error variants, Float exp/ln; next: build, oracle, tests, spec, docs
module+oracle+tests pass; next clippy, specs, docs, commit
specs done; next docs (functions.md, expansion, PLAN, CHANGELOG), full cargo test
