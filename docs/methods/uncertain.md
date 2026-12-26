# Methods of src/uncertain.rs

All results are `(value, u)` pairs with `u` in the unit of `y`. The module is derived in this repository; no source was read.

Law used. If `S = sum_i L_i y_i + c` with constants `L_i` and `c`, and the errors of `y_i` have the mean 0, the variances `u_i^2` and the covariance matrix `V`, then `var S = E[(sum_i L_i (y_i - Y_i))^2] = L^T V L`, which is `sum_i L_i^2 u_i^2` when the `y_i` are independent, and the covariance of two results `S_1`, `S_2` of the same table is `L_1^T V L_2`, which is `sum_i L_1i L_2i u_i^2` for independent points. A query point with the uncertainty `u_xq`, independent of the table, adds `S'(xq)^2 u_xq^2` by the first-order Taylor term of `S(xq + e)`. The code reports `u = sqrt(var)`, and 0 when `var` is not above 0.

## influence_weights_linear

Calculates the weights `L_i(xq)` of `Linear` interpolation. Derivation: on the piece `i` with `t = (xq - x_i)/(x_(i+1) - x_i)` the value is `(1 - t) y_i + t y_(i+1)`; all other weights are 0, and `c = 0`. Steps: check the grid, the length of `out` (`n`), `xq` finite and inside the grid (`OutsideGrid` otherwise), find the piece, fill `out` with 0 and set the two weights. The weights sum to 1.

## linear_u

The value and `u` of linear interpolation for independent `u_y`. It is `linear_u_xq` with `u_xq = 0`; the result is `sqrt((1 - t)^2 u_i^2 + t^2 u_(i+1)^2)` by the law above.

## linear_u_xq

As `linear_u`, with an uncertain query point. Steps: check `x`, `y`, `u_y` (finite, not negative), `u_xq` (finite, not negative); value and slope from `Linear` (the slope is the derivative of the piece, `dy/h`); `var = ((1-t) u_i)^2 + (t u_(i+1))^2 + (slope u_xq)^2`. Derivation: the law above with the two weights and the Taylor term.

## linear_u_cov

As `linear_u` with a covariance matrix `cov` (`n x n`, row-major, finite, each used diagonal entry not negative). Only the 2 x 2 block of the two table points of the piece matters, because all other weights are 0: `var = a^2 C_ii + b^2 C_(i+1,i+1) + a b (C_(i,i+1) + C_(i+1,i))` with `a = 1 - t`, `b = t`. This is `L^T V L` for two non-zero weights. The length of `cov` must be `n^2` (`LengthMismatch`). The code does not check that `cov` is symmetric or positive semi-definite.

## covariance_between_linear

The covariance of the interpolated values at `xq1` and `xq2` from independent `u_y`: `sum_k L_k(xq1) L_k(xq2) u_k^2`. Only the knots from the lowest piece to one past the highest piece can have both weights non-zero, so the code sums over `k` from `min(i1, i2)` to `min(max(i1, i2) + 1, n - 1)`. Both points must be inside the grid (`OutsideGrid`). For `xq1 = xq2` it equals `linear_u(...)^2`.

## influence_weights_cubic

Calculates `L_i(xq)` of the cubic spline of `cubic_spline_slopes` with the end condition `end`. Derivation: the slopes are the solution of a linear system whose matrix depends only on `x`, and whose right side is linear in `y` plus a constant from the end values (zero for `Natural` and `NotAKnot`); the Hermite value at `xq` is linear in `y` and `d`. So `S(xq) = sum_i L_i y_i + c`. Setting `y = 0` gives `c`; setting `y = e_j` gives `c + L_j`. Steps: check the grid, `out` of length `n`, `work` of at least `3 n`, and `xq`; one solve for the offset `c` and one solve for each `j`, each followed by the Hermite value (`PiecewiseCubic` with `Extrapolate::Error`, so `xq` outside the grid gives `OutsideGrid`); `out[j] = value_j - c`. The cost is `n` solves of cost `n`.

## cubic_u

`cubic_u_xq` with `u_xq = 0`.

## cubic_u_xq

The value and `u` of the cubic spline for independent `u_y` and an uncertain query point. Steps: check `x`, `y`, `u_y`, `u_xq`, `work` (at least `4 n`); weights as `influence_weights_cubic`; value and derivative of the spline at `xq`; `var = sum_i (L_i u_i)^2 + (S' u_xq)^2` by the law above.

## cubic_u_cov

As `cubic_u` with a covariance matrix: `var = L^T V L`, with the weights as above and `V = cov` (`n x n`, row-major, finite, diagonal not negative, `LengthMismatch` when the length is not `n^2`). The code does not check symmetry or positive semi-definiteness.

## covariance_between_cubic

`sum_k L_k(xq1) L_k(xq2) u_k^2` with the weights of the two query points from `influence_weights_cubic` and independent `u_y`; `work` needs `5 n`. By the law above, it is the covariance of the two spline values.

## pchip_u

The value of the PCHIP curve at `xq` with `u` from the sensitivities, and a flag `rule_switch`. PCHIP is not linear in `y` (its slope rule switches), so the first-order law uses `c_j = dS/dy_j`, found by the central difference `c_j = (S(y_j + u_j) - S(y_j - u_j))/(2 u_j)` with the step `u_j`. Then `var = sum_j (c_j u_j)^2` (+ `(S' u_xq)^2` for `pchip_u_xq`), the law above with the weights `c_j`. Only the points that can change the value on the piece `i` count: `y_(i-1)` to `y_(i+2)` (the slope of a knot depends on its two neighbours). A point with `u_j = 0` is skipped. The flag is true when, for some point, the forward difference `(S(y_j + u_j) - S(y_j))/u_j` and the backward difference differ by more than 10 % of the larger one and by more than a noise floor `1000 eps (|S_0| + |S_+| + |S_-|)/u_j`; then the linear propagation is not reliable (sample the table instead). Steps: check `x`, `y`, `u_y`, `u_xq`, `xq` and `work` (at least `3 n`); compute the curve, then two curves for each point; `u = sqrt(var)`. The 10 % threshold is a choice of this code, not derived.

## pchip_u_xq

As `pchip_u` with `u_xq`: adds `(S'(xq) u_xq)^2` to the variance, with `S'` the derivative of the PCHIP curve.

## akima_u

As `pchip_u` with the Akima slopes of `akima_slopes`; the points that count are `y_(i-2)` to `y_(i+3)` (the Akima slope of a knot depends on two neighbours on each side).

## akima_u_xq

As `akima_u` with `u_xq`: adds `(S'(xq) u_xq)^2`.
