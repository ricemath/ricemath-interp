Fixed the version of libm to `=0.2.16`, so that all ricemath libraries use the same one. Added tests for the bits of the plain calls (`tests/plain_api.rs`), for edge inputs (`tests/edge_inputs.rs`), for laws with a fixed seed (`tests/properties.rs`) and for the names of the functions (`tests/api_names.rs`). The edge tests found these faults, and each one now gives an error (`Error::OutOfRange`) or a saturated count in place of a panic or a NaN:
- `bspline_basis` and `bspline_basis_derivs` gave inf or NaN for a knot gap that is subnormal.
- `covariance_between_linear` and `covariance_between_cubic` gave NaN for a huge `u_y`.
- `barycentric_rational_eval`, `barycentric_rational_derivative` and `floater_hormann` gave NaN for a subnormal knot gap.
- `bspline_work_len`, `tricubic_slopes_len`, `rbf_tail_len` and `fd_stencil_uniform` overflowed (panic in a debug build) for a huge whole number; the lengths now saturate at `usize::MAX`.
- `idw_value` took a very long time for a huge `power`; it stops when the weight is 0. The result is the same.
