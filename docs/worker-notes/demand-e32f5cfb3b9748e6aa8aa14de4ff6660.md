Start: gate package test fails: tests/aaa.rs and tests/common need tests/fixtures not in package. Fix Cargo.toml include / move tests.
Cause: stale cached test binaries in target/package-test with old CARGO_MANIFEST_DIR. Fix: gate clears that dir before the test.
Step passes alone: 384 tests. Committing.
