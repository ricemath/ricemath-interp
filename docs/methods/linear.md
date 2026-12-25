# Methods of src/linear.rs

On the piece `i` with `h = x_(i+1) - x_i`, `s = (t - x_i)/h` and `dy = y_(i+1) - y_i`, the broken line is the unique polynomial of degree 1 with `p(x_i) = y_i` and `p(x_(i+1)) = y_(i+1)`.

## Linear::new

Checks the knots with `check_grid` (at least 2, finite, strictly increasing), then the values with `check_values` (length of `x`, finite), and stores the two slices and the extrapolation rule. It calculates nothing else. A definition.

## Linear accessors

`knots`, `values` and `extrapolate` return what `new` stored. A definition; they cannot fail.

## Linear::eval

Derivation. A polynomial of degree 1 is `p(u) = a + b u` with `u = t - x_i`. The condition `p(0) = y_i` gives `a = y_i`. The condition `p(h) = y_(i+1)` gives `b = dy/h`. So `p = y_i + s dy` and `p' = dy/h`. The code finds the piece with `locate`, which applies the `Extrapolate` rule (an error `OutsideGrid`, or the end piece continues), computes `h`, `dy` and `s`, and returns `[p, p']`. Each result must be finite, or the error is `OutOfRange` (name `value`). At an interior knot the piece on the right is used, so the derivative there is the slope on the right.

## Linear::value

The first entry of `eval`; see `Linear::eval`.

## Linear::derivative

The second entry of `eval`; see `Linear::eval`.

## Linear::integral

Derivation. On one piece the integral of `p` from `x_i` to `x_i + u` is `u (y_i + (u/h) dy / 2)`: integrate `y_i + (v/h) dy` over `v` from 0 to `u`. For a whole piece (`u = h`) this is `h (y_i + y_(i+1))/2`, the trapezoid. The code checks both limits with `locate`. For `b < a` it returns the negative of the integral from `b` to `a`. For two limits in one piece it subtracts the two partial integrals. Otherwise it adds the rest of the first piece (whole piece minus the part up to `a`), the whole pieces in between, and the part of the last piece up to `b`. The result must be finite, or the error is `OutOfRange`.
