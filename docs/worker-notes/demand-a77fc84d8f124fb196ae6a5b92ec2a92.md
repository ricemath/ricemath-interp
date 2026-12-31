Plan: pin libm =0.2.16; add plain_api/edge_inputs/properties/api_names tests for interp.
turn ~8: libm pinned; reading signatures for tests
turn ~12: wrote tests/plain_api.rs; compiling
turn ~16: plain_api done+committed; next edge_inputs
- 2026-12-31T01:08:28Z launcher: no commit for 60 s; 216 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-a77fc84d8f124fb196ae6a5b92ec2a92.md, tests/data/plain_api.tsv, tests/plain_api.rs.
turn ~21: wrote tests/edge_inputs.rs floats; compiling, then int tests, properties, api_names
turn ~30: edge float sweeps pass, src fixes in bspline/uncertain/rational; need int sweeps, properties, api_names, docs, changelog
- 2026-12-31T01:12:10Z launcher: no commit for 60 s; 438 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-a77fc84d8f124fb196ae6a5b92ec2a92.md, src/bspline.rs, src/fd_weights.rs, src/ndgrid.rs, src/rational.rs, src/scattered.rs, src/uncertain.rs, tests/data/plain_api.tsv, tests/edge_inputs.rs, tests/plain_api.rs.
- 2026-12-31T01:14:13Z launcher: no commit for 60 s; 561 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-a77fc84d8f124fb196ae6a5b92ec2a92.md, src/bspline.rs, src/fd_weights.rs, src/ndgrid.rs, src/rational.rs, src/scattered.rs, src/uncertain.rs, tests/data/plain_api.tsv, tests/edge_inputs.rs, tests/plain_api.rs.
- 2026-12-31T01:16:19Z launcher: no commit for 60 s; 688 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-a77fc84d8f124fb196ae6a5b92ec2a92.md, src/bspline.rs, src/fd_weights.rs, src/ndgrid.rs, src/rational.rs, src/scattered.rs, src/uncertain.rs, tests/data/plain_api.tsv, tests/edge_inputs.rs, tests/plain_api.rs.
- 2026-12-31T01:17:20Z launcher: no commit for 60 s; 748 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-a77fc84d8f124fb196ae6a5b92ec2a92.md, src/bspline.rs, src/fd_weights.rs, src/ndgrid.rs, src/rational.rs, src/scattered.rs, src/uncertain.rs, tests/data/plain_api.tsv, tests/edge_inputs.rs, tests/plain_api.rs.
turn ~38: edge tests all pass incl ints; fixed overflow in *_len, bspline_basis, covariance, rational finite; next properties, api_names, gaps, changelog
turn ~44: properties.rs written; next api_names, gaps, changelog, gate.d, sverif
turn ~54: api_names, gaps, changelog, gate.d step done; clippy clean; running wider tests + lint
- 2026-12-31T01:21:31Z launcher: no commit for 60 s; 999 s elapsed. Files changed so far: CHANGELOG.d/exact-libm-edge-property-pin-tests.md, Cargo.toml, docs/validation-gaps.tsv, docs/worker-notes/demand-a77fc84d8f124fb196ae6a5b92ec2a92.md, src/bspline.rs, src/fd_weights.rs, src/ndgrid.rs, src/rational.rs, src/scattered.rs, src/uncertain.rs, tests/api_names.rs, tests/data/plain_api.tsv.
- 2026-12-31T01:22:36Z launcher: no commit for 64 s; 1065 s elapsed. Files changed so far: CHANGELOG.d/exact-libm-edge-property-pin-tests.md, Cargo.toml, docs/validation-gaps.tsv, docs/worker-notes/demand-a77fc84d8f124fb196ae6a5b92ec2a92.md, src/bspline.rs, src/fd_weights.rs, src/ndgrid.rs, src/rational.rs, src/scattered.rs, src/uncertain.rs, tests/api_names.rs, tests/data/plain_api.tsv.
