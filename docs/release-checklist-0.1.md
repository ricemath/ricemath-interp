# Release 0.1.0: owner checklist

Release preparation is complete. Nothing has been published; `publish = false` stays
in Cargo.toml until the owner performs these steps. No publish command or tag was run
while preparing this checklist.

1. Decide the licence under plan decision D46. The current metadata and licence files
   use `MIT OR Apache-2.0`; confirm that choice before publishing.
2. Resolve the open decisions recorded in PLAN.md: Akima and makima use the exact-zero
   weight rule (I9); periodic extrapolation continues the end piece instead of repeating
   the period (I5); bicubic is the not-a-knot tensor spline (I10). Confirm these choices
   or arrange changes and validation before continuing.
3. Remove `publish = false` from Cargo.toml after the decisions are settled.
4. Run `nice -n 10 tools/gate.sh`. Require exit status 0 and final line `GATE GREEN`.
   Review any skipped target check and the declared MSRV limitation in PLAN.md.
5. From a clean release checkout, run `cargo package --offline --locked --list`.
   Review the complete package contents, including licences and the files below.
6. Run `cargo publish --dry-run` and inspect its result. This step is for the owner;
   it was not run during release preparation.
7. Run `cargo publish` for the first publish of version 0.1.0.
8. Tag the published release commit `v0.1.0`.

## Package contents observed during preparation

Command: `cargo package --offline --locked --list --allow-dirty`.
The list below records that command's stdout; Cargo.toml.orig is Cargo's generated
copy of the original manifest.

`tests/fixtures/` and `tools/` are both included in this package listing.

- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-b65d139f268044a1b2564366a45edccf.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/akima_slopes.yaml`
- `spec/bicubic.yaml`
- `spec/bicubic_slopes.yaml`
- `spec/bilinear.yaml`
- `spec/check_grid.yaml`
- `spec/check_values.yaml`
- `spec/cubic_spline_slopes.yaml`
- `spec/cubic_values_sorted.yaml`
- `spec/end_condition.yaml`
- `spec/extrapolate.yaml`
- `spec/find_interval.yaml`
- `spec/linear.yaml`
- `spec/linear_values_sorted.yaml`
- `spec/makima_slopes.yaml`
- `spec/pchip_slopes.yaml`
- `spec/periodic_spline_slopes.yaml`
- `spec/piecewise_cubic.yaml`
- `src/akima.rs`
- `src/batch.rs`
- `src/bicubic.rs`
- `src/bilinear.rs`
- `src/cubic.rs`
- `src/error.rs`
- `src/float.rs`
- `src/grid.rs`
- `src/lib.rs`
- `src/linear.rs`
- `src/pchip.rs`
- `src/periodic.rs`
- `src/spline.rs`
- `tests/akima.rs`
- `tests/batch.rs`
- `tests/bicubic.rs`
- `tests/bilinear.rs`
- `tests/common/mod.rs`
- `tests/cubic.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/grid2d.tsv`
- `tests/fixtures/grid2d_f32.tsv`
- `tests/fixtures/integrals.tsv`
- `tests/fixtures/integrals_f32.tsv`
- `tests/fixtures/points.tsv`
- `tests/fixtures/points_f32.tsv`
- `tests/fixtures/slopes.tsv`
- `tests/fixtures/slopes_f32.tsv`
- `tests/fixtures.rs`
- `tests/linear.rs`
- `tests/pchip.rs`
- `tests/periodic.rs`
- `tests/replay_guard.rs`
- `tests/spline.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/oracle/README.md`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/methods.py`

## crates.io package

`Cargo.toml` now holds an `include` list, so the list above is the old package. The gate step
`crates.io package: file list and size` checks the output of
`cargo package --list --allow-dirty --offline`. Its output line on this repository:

    crates.io package: 58 files, archive 501183 bytes

Extra paths of the `include` list (the tuple `EXTRA` of the gate step): none. Open point for
the owner: several tests read files outside the list (see the proof below), and one test needs
a git checkout, so no `include` list can make the packed copy pass all tests.

Trusted publishing, owner steps after the first publish by hand:

1. crates.io, crate `ricemath-interp`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-interp-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: add the environment `crates-io` with
   required reviewers.
3. A later version: set the version in `Cargo.toml`, keep the gate green, push the tag
   `v<version>`. The workflow `.github/workflows/release.yml` checks, then publishes only a
   version that is not on crates.io.

Proof, run once (not a gate step), with the include list above and no extra path:

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.04s`` (pass).
- `cargo test --offline` in a copy of `package/ricemath-interp-0.1.0/` of the target folder in
  a temporary folder outside the repository (removed after the run), last line:
  ``error: test failed, to rerun pass `--test doc_examples` `` (fail).
  With `--no-fail-fast` these test files fail: `doc_examples` (reads `docs/guide/`, and the
  README links reach `docs/`, `spec/`, `capi/`, `wasm/`, `PLAN.md`), `fn_docs` (`tools/lint/`,
  `spec/`, `PLAN.md`), `lint_standard` (`tools/lint/`, `tools/oracle/`), `oracle_density`
  (`tools/oracle/`) and `sverif` (`docs/sverif/report.md`, and `git ls-files`, which needs a
  git checkout). All other test files pass.
