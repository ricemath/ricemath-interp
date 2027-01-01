# Number-form generation limits

The plain generic functions retain their native `f32` support. Formula cells remain empty because these algorithms select cases, traverse variable-length data, or use operations beyond the exact-expression grammar.

The following ratio adapters are disabled by the inventory when generated code or tests cannot pass the build. The generator was not edited by this task.

| Function | Generator limitation |
|---|---|
| `aaa::aaa_fit` | generated tests leave unused mutable f32 buffers under -D warnings |
| `akima::akima_slopes` | generated tests leave unused mutable f32 buffers under -D warnings |
| `akima::makima_slopes` | generated tests leave unused mutable f32 buffers under -D warnings |
| `bicubic::bicubic_slopes` | generated tests leave unused mutable f32 buffers under -D warnings |
| `bicubic::bicubic` | generator omits the Extrapolate import |
| `bilinear::bilinear` | generator omits the Extrapolate import |
| `bspline::bspline_basis` | generated tests leave unused mutable f32 buffers under -D warnings |
| `bspline::bspline_basis_derivs` | generated tests leave unused mutable f32 buffers under -D warnings |
| `bspline::bspline_insert_knot` | generated tests leave unused mutable f32 buffers under -D warnings |
| `bspline::bspline_interpolate_knots` | generated tests leave unused mutable f32 buffers under -D warnings |
| `bspline::bspline_interpolate` | generated tests leave unused mutable f32 buffers under -D warnings |
| `bspline::bspline_interpolate_end` | generated tests leave unused mutable f32 buffers under -D warnings |
| `bspline::bspline_least_squares` | generated tests leave unused mutable f32 buffers under -D warnings |
| `fd_weights::fd_weights` | generated tests leave unused mutable f32 buffers under -D warnings |
| `fd_weights::fd_weights_all_orders` | generated tests leave unused mutable f32 buffers under -D warnings |
| `fd_weights::derivative_sampled` | generated tests leave unused mutable f32 buffers under -D warnings |
| `ndgrid::linear_nd_grad` | generated tests leave unused mutable f32 buffers under -D warnings |
| `ndgrid::tricubic_slopes` | generated tests leave unused mutable f32 buffers under -D warnings |
| `ndgrid::tricubic` | generated test scratch has only 64 slots but inputs need at least 70 |
| `pchip::pchip_slopes` | generated tests leave unused mutable f32 buffers under -D warnings |
| `periodic::periodic_spline_slopes` | generated tests leave unused mutable f32 buffers under -D warnings |
| `rational::floater_hormann_weights` | generated tests leave unused mutable f32 buffers under -D warnings |
| `rational::floater_hormann` | generated tests leave unused mutable f32 buffers under -D warnings |
| `scattered::rbf_fit` | generated tests leave unused mutable f32 buffers under -D warnings |
| `smoothing::smoothing_spline_lambda` | generated tests leave unused mutable f32 buffers under -D warnings |
| `smoothing::smoothing_spline_sse` | generated tests leave unused mutable f32 buffers under -D warnings |
| `smoothing::smoothing_spline_gcv` | generated tests leave unused mutable f32 buffers under -D warnings |
| `spline::cubic_spline_slopes` | generated tests leave unused mutable f32 buffers under -D warnings |
| `uncertain::influence_weights_linear` | generated tests leave unused mutable f32 buffers under -D warnings |
| `uncertain::influence_weights_cubic` | generated tests leave unused mutable f32 buffers under -D warnings |
| `uncertain::cubic_u` | generated tests leave unused mutable f32 buffers under -D warnings |
| `uncertain::cubic_u_cov` | generated tests leave unused mutable f32 buffers under -D warnings |
| `uncertain::cubic_u_xq` | generated tests leave unused mutable f32 buffers under -D warnings |
| `uncertain::covariance_between_cubic` | generated tests leave unused mutable f32 buffers under -D warnings |
| `uncertain::pchip_u` | generated tests leave unused mutable f32 buffers under -D warnings |
| `uncertain::pchip_u_xq` | generated tests leave unused mutable f32 buffers under -D warnings |
| `uncertain::akima_u` | generated tests leave unused mutable f32 buffers under -D warnings |
| `uncertain::akima_u_xq` | generated tests leave unused mutable f32 buffers under -D warnings |

## Uncertainty for variable-length inputs

The following functions use the list-input exception. Use Monte Carlo of the
caller: sample the measured data jointly, repeat the plain computation, and
estimate the spread of the outputs. Preserve any known correlations when
sampling fitted states. These reasons apply to the full input, rather than to
only the coefficients with every knot, point and setting held exact.

| Functions | Why the full input is not a sum or mean with a simple derivative |
|---|---|
| `aaa::aaa_eval` | The variable-length state contains support points, values and weights. Evaluation divides two sums; fitted state entries can be correlated. |
| `bspline::bspline_value`, `bspline::bspline_derivative`, `bspline::bspline_integral` | Coefficients enter linearly for fixed knots, but the full input also contains a variable-length knot vector that defines the basis and its intervals. |
| `rational::barycentric_rational_eval`, `rational::barycentric_rational_derivative`, `rational::floater_hormann` | Evaluation divides weighted sums over variable-length grids, values and weights. Floater-Hormann also derives its weights from the grid. |
| `scattered::rbf_fit`, `scattered::rbf_value` | Fitting solves a coupled system over variable-length point and value lists. Evaluation uses that fitted state and kernel distances from the point lists; fitted coefficients can be correlated. |
| `smoothing::smoothing_spline_lambda`, `smoothing::smoothing_spline_sse` | Both solve a coupled system over variable-length grids, values and optional weights, returning fitted values and slopes. The SSE form also searches for the smoothing parameter. |

The twelve propagation and covariance functions in `uncertain` already implement
uncertainty calculations. Their inventory reasons retain that distinction;
propagating uncertainty a second time is not an additional number form.
