# Worker notes: crates.io package and release workflow
Plan: add `include` to Cargo.toml, `target/` to .gitignore, a gate step for `cargo package --list`,
node tests for that step and for a new release.yml, a checklist section, and the step-7 proof.
Why: owner wants a clean crates.io package with a red gate on extra files, and trusted publishing.
Tests that read tools/, spec/, docs/ or PLAN.md force extra include paths; find them with the step-7 proof.
- read AGENTS.md, Cargo.toml, gate.sh, gate-prerequisites.mjs, ci.yml; next: edit Cargo.toml and run the proof
- 2026-12-07T18:25:45Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .gitignore, Cargo.toml, docs/worker-notes/demand-cb8e2b8aabbd456abe441c4701b5443d.md.
- gate step, release.yml, node tests (53 pass), checklist done; NEEDS_OWNER.json for the include-list conflict; next: full gate
