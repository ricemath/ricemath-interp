# Methods of src/spline.rs

## cubic_spline_slopes

Calculates the slopes `d_i` of the cubic spline with continuous value, slope and second derivative (C2), for an end condition that the caller chooses. Symbols: `h_i = x_(i+1) - x_i`, `s_i = (y_(i+1) - y_i)/h_i`, `d_i` in `y` per `x`.

Derivation. On the piece `i` the Hermite cubic with the end slopes `d_i` and `d_(i+1)` has the second derivative `(6 s_i - 4 d_i - 2 d_(i+1))/h_i` at `x_i` and `(-6 s_i + 2 d_i + 4 d_(i+1))/h_i` at `x_(i+1)` (differentiate the cubic of `docs/methods/cubic.md#piecewisecubiceval` twice). Continuity of the second derivative at the interior knot `x_i` equates the value of the piece `i-1` at its right end and of the piece `i` at its left end. Multiply by `h_(i-1) h_i / 2`:

`h_i d_(i-1) + 2 (h_(i-1) + h_i) d_i + h_(i-1) d_(i+1) = 3 (h_i s_(i-1) + h_(i-1) s_i)`.

The end rows, with `s = s_0` and `h = h_0` at the left end (the right end uses `s_(n-2)` and `h_(n-2)`):
- `Clamped`: `d_0 = left` and `d_(n-1) = right`.
- `Natural` (second derivative 0): `2 d_0 + d_1 = 3 s`, and `d_(n-2) + 2 d_(n-1) = 3 s`.
- `SecondDerivative` with the values `l` and `r`: setting the second derivative at the end equal to the value gives `2 d_0 + d_1 = 3 s - l h/2` and `d_(n-2) + 2 d_(n-1) = 3 s + r h/2`.
- `NotAKnot`: the third derivative `6 (d_i + d_(i+1) - 2 s_i)/h_i^2` of the Hermite cubic is equal for the pieces 0 and 1: `h_1^2 (d_0 + d_1 - 2 s_0) = h_0^2 (d_1 + d_2 - 2 s_1)`. Add `h_0` times the interior row of knot 1 to remove `d_2`, and divide by `h_0 + h_1`: `h_1 d_0 + (h_0 + h_1) d_1 = ((3 h_0 + 2 h_1) h_1 s_0 + h_0^2 s_1)/(h_0 + h_1)`. The right end is the mirror of this row.

Steps of the code. It checks `x`, `y`, the end values, the length of `d` and the length of `work`, in this order. With not-a-knot and `n = 2` it sets all slopes to `s_0` (the line). With not-a-knot and `n = 3` it sets the slopes of the parabola through the three points. Otherwise it builds the tridiagonal row `(a_i, b_i, c_i, r_i)` of each knot on demand and solves the system with the Thomas algorithm, which is Gaussian elimination without pivoting on a tridiagonal matrix: a forward sweep stores `c_i/den_i` in `work` and `(r_i - a_i d_(i-1))/den_i` in `d`, with `den_i = b_i - a_i work_(i-1)`; a backward sweep does `d_i -= work_i d_(i+1)`. At the end it checks that every slope is finite.

Range and errors: at least 2 knots; `TooFewPoints`, `NotFinite`, `NotIncreasing`, `LengthMismatch`, `InvalidInput` (name `end`), `BufferTooShort` (name `work`), `OutOfRange` (name `d`). The row has no zero pivot for positive `h_i` in the cases of the four end conditions of this code, but the code does not prove that; a non-finite slope is reported.
