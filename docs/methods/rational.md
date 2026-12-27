# Methods of src/rational.rs

Symbols: nodes `x_0 < ... < x_n`, values `y_k`, weights `w_k`, degree `d` with `0 <= d <= n`. The rational function is `r(t) = N(t)/D(t)` with `N = sum_k w_k y_k/(t - x_k)` and `D = sum_k w_k/(t - x_k)`.

## floater_hormann_weights

Computes the weights `w_k = sum over i from max(0, k-d) to min(k, n-d) of (-1)^i prod over j = i..i+d, j != k of 1/(x_k - x_j)` for the points `x` (n+1 points, degree `d`). Each factor is scaled by the mean step `h` to avoid overflow (a common factor `h^d` of every term of every weight; it cancels in `r = N/D`). Errors: bad grid, `d` too large, bad length of `w`.

Derivation: For `i = 0..n-d` let `p_i` be the polynomial of degree at most `d` through `(x_j, y_j)`, `j = i..i+d`. Its barycentric form is `p_i(t) = sum_{k=i}^{i+d} v_(i,k) y_k/(t - x_k) / sum_{k=i}^{i+d} v_(i,k)/(t - x_k)`, and the denominator is 1 (the weights sum of a polynomial interpolant of the constant 1 gives 1), so `p_i(t) = L_i(t) sum_k v_(i,k) y_k/(t - x_k)` with `L_i(t) = prod_{j=i}^{i+d} (t - x_j)` and `v_(i,k) = prod_{j=i..i+d, j != k} 1/(x_k - x_j)`. The code blends the `p_i` with the factors `lambda_i(t) = (-1)^i/L_i(t)`: `r = sum_i lambda_i p_i / sum_i lambda_i`. In the numerator `lambda_i p_i = (-1)^i sum_{k=i}^{i+d} v_(i,k) y_k/(t - x_k)`. Collect the terms with the same `1/(t - x_k)`: the index `i` runs over `i <= k <= i+d` and `0 <= i <= n-d`, that is `max(0, k-d) <= i <= min(k, n-d)`. So the numerator is `sum_k w_k y_k/(t - x_k)` with `w_k = sum_i (-1)^i v_(i,k)`, the formula of the code. The denominator `sum_i lambda_i` is the same sum with every `y_k` set to 1 (each `p_i` then equals 1), so it is `sum_k w_k/(t - x_k)`. This gives `r = N/D`. If the data are values of a polynomial `q` of degree at most `d`, every `p_i = q`, so `r = q sum lambda_i / sum lambda_i = q`: all polynomials of degree `d` are reproduced. That `D` has no zero in the real line (no real pole) is a theorem of the Floater and Hormann paper; it is not proved here, and the code does not rely on it except that it reports an error if `D` is 0.

## barycentric_rational_eval

Evaluates `r(t) = (sum_k w_k y_k/(t - x_k)) / (sum_k w_k/(t - x_k))`. At `t = x_k` it returns `y_k` (no division by zero).

Derivation: Let `t` differ from every node. Multiply `N` and `D` by `t - x_i`: `(t - x_i) N = w_i y_i + (t - x_i) sum_{k != i} w_k y_k/(t - x_k)` and `(t - x_i) D = w_i + (t - x_i) sum_{k != i} w_k/(t - x_k)`. Let `t -> x_i`: the sums stay finite, so `r(t) -> w_i y_i / w_i = y_i` when `w_i != 0`. So the code returns `y_i` at a node, and the function interpolates. The weights from `floater_hormann_weights` are not 0 (they alternate in sign), so the limit holds.

## barycentric_rational_derivative

Evaluates `r'(t) = (sum_k w_k (r(t) - y_k)/(t - x_k)^2) / (sum_k w_k/(t - x_k))`. At a node `x_i`: `r'(x_i) = -(1/w_i) sum over k != i of w_k (y_i - y_k)/(x_i - x_k)`.

Derivation: From `r D = N` we get `r' D + r D' = N'`, so `r' = (N' - r D')/D`. With `N' = -sum w_k y_k/(t - x_k)^2` and `D' = -sum w_k/(t - x_k)^2`: `N' - r D' = sum_k w_k (r - y_k)/(t - x_k)^2`. This is the formula of the code away from nodes. At a node `x_i` write `r - y_i = (N - y_i D)/D = sum_{k != i} w_k (y_k - y_i)/(t - x_k) / D`, because the `k = i` terms cancel. Since `D ~ w_i/(t - x_i)` as `t -> x_i`, `(r(t) - y_i)/(t - x_i) -> sum_{k != i} w_k (y_k - y_i)/(x_i - x_k) / w_i`. That limit is `r'(x_i)`; it equals `-(1/w_i) sum_{k != i} w_k (y_i - y_k)/(x_i - x_k)`, the formula of the code.

## floater_hormann

Calculates the weights as in `floater_hormann_weights`, then the value as in `barycentric_rational_eval`, at one point `t`. The proofs of those two sections apply without change.
