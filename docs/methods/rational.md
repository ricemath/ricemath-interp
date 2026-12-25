# Methods of src/rational.rs

## floater_hormann_weights

Computes the weights `w_k = sum over i from max(0, k-d) to min(k, n-d) of (-1)^i prod over j = i..i+d, j != k of 1/(x_k - x_j)` for the points `x` (n+1 points, degree `d`). Each factor is scaled by the mean step `h` to avoid overflow. Errors: bad grid, `d` too large, bad length of `w`. Source: Floater and Hormann (2007); the register has no locator because nobody read it.

## barycentric_rational_eval

Evaluates `r(t) = (sum_k w_k y_k/(t - x_k)) / (sum_k w_k/(t - x_k))`. At `t = x_k` it returns `y_k` (no division by zero). Source: Floater and Hormann (2007), not read.

## barycentric_rational_derivative

Evaluates `r'(t) = (sum_k w_k (r(t) - y_k)/(t - x_k)^2) / (sum_k w_k/(t - x_k))`. At a node `x_i`: `r'(x_i) = -(1/w_i) sum over k != i of w_k (y_i - y_k)/(x_i - x_k)`. Source: Floater and Hormann (2007), not read.

## floater_hormann

Calculates the weights as in `floater_hormann_weights`, then the value as in `barycentric_rational_eval`, at one point `t`. Source: Floater and Hormann (2007), not read.
