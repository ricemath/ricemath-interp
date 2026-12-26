# Methods of src/cubic.rs

On the piece `i` with `h = x_(i+1) - x_i`, `u = t - x_i` and `delta = (y_(i+1) - y_i)/h`, the cubic Hermite polynomial is the unique cubic `p` with `p(x_i) = y_i`, `p(x_(i+1)) = y_(i+1)`, `p'(x_i) = d_i`, `p'(x_(i+1)) = d_(i+1)`.

## PiecewiseCubic::new

Stores the slices `x`, `y`, `d` and the extrapolation rule after the checks of `check_grid` (at least 2 knots) and `check_values` for `y` and `d`. It calculates nothing else. A definition.

## PiecewiseCubic accessors

`knots`, `values`, `slopes` and `extrapolate` return what `new` stored. A definition; they cannot fail.

## PiecewiseCubic::eval

Derivation. Write `p(u) = y_i + d_i u + c2 u^2 + c3 u^3`. The conditions at `u = 0` hold by construction. At `u = h`: `y_i + d_i h + c2 h^2 + c3 h^3 = y_(i+1)` and `d_i + 2 c2 h + 3 c3 h^2 = d_(i+1)`. Solve the two equations: `c2 = (3 delta - 2 d_i - d_(i+1))/h` and `c3 = (d_i + d_(i+1) - 2 delta)/h^2`. The code finds the piece with `find_interval`, computes `c2`, `c3`, and returns `[p, p', p'']` with `p = y_i + u (d_i + u (c2 + u c3))`, `p' = d_i + u (2 c2 + 3 c3 u)`, `p'' = 2 c2 + 6 c3 u`. When `h^2` or the coefficients would overflow or underflow, the code uses the same polynomial in `s = u/h` with divisions by `h`. A point outside the grid follows the `Extrapolate` rule: an error, or the end piece continues.

## PiecewiseCubic::value

The first entry of `eval`; see `PiecewiseCubic::eval`.

## PiecewiseCubic::derivative

The second entry of `eval`; see `PiecewiseCubic::eval`.

## PiecewiseCubic::second_derivative

The third entry of `eval`; see `PiecewiseCubic::eval`.

## PiecewiseCubic::integral

Derivation. Integrate `p` of `PiecewiseCubic::eval` from `0` to `u`: `u (y_i + u (d_i/2 + u (c2/3 + u c3/4)))`. For a whole piece (`u = h`) this equals `h (y_i + y_(i+1))/2 + h^2 (d_i - d_(i+1))/12`. The code adds the whole pieces between `a` and `b` and the parts of the end pieces, and gives the negative when `a > b`. Points outside the grid follow the `Extrapolate` rule.
