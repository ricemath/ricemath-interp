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
