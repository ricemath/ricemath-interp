# Methods of src/bspline.rs

The basis is the Cox-de Boor recurrence. The spec cites de Boor, A Practical Guide to Splines (and Cox 1972, de Boor 1972, Boehm 1980); nobody read these for this register, so each function below is in the gap list.

## bspline_work_len

Gives the size of the banded storage that the fitting functions need for `n_coef` coefficients and the order `k`. A definition of the storage of this module; the value is in the doc comment of the code.

## bspline_basis

Calculates the `k` non-zero basis values at `x`: `B_(j,0) = 1` on `[t_j, t_(j+1))`; `B_(j,p) = (x - t_j)/(t_(j+p) - t_j) B_(j,p-1) + (t_(j+p+1) - x)/(t_(j+p+1) - t_(j+1)) B_(j+1,p-1)`. A term with a zero denominator is 0. The code finds the knot span, then raises the degree step by step. Returns the index of the first non-zero value.

## bspline_basis_derivs

Calculates the derivatives of the basis up to a given order with `B'_(j,p) = p (B_(j,p-1)/(t_(j+p) - t_j) - B_(j+1,p-1)/(t_(j+p+1) - t_(j+1)))`, applied `r` times.

## bspline_value

Calculates `sum_j c_j B_j(x)` from the non-zero basis values at `x`. Errors: bad knots, bad length of `c`, `x` outside the knot range.

## bspline_derivative

Calculates a derivative of the spline by differencing the coefficients (`B'` formula of `bspline_basis_derivs`) and then evaluating the lower-degree spline.

## bspline_integral

Calculates the integral from `a` to `b` using `sum_(m >= j) B_(m,k+1)` with the derivative `(k+1) B_(j,k)/(t_(j+k+1) - t_j)`: `F = sum_j c_j (t_(j+k+1) - t_j)/(k+1) sum_(m >= j) B_(m,k+1)`, and `F(b) - F(a)`.

## bspline_insert_knot

Inserts the knot `x` in the span `i`: `c'_j = a_j c_j + (1 - a_j) c_(j-1)` with `a_j = (x - t_j)/(t_(j+k) - t_j)` for `i-k < j <= i`; the other coefficients are copied. The curve does not change.

## bspline_interpolate_knots

Finds the coefficients so that the spline takes the given values `y` at the given sites, for the knots that the caller gives: it fills the banded matrix of basis values and solves it. The Schoenberg-Whitney condition decides whether the system can be solved. Error when it cannot.

## bspline_interpolate

As `bspline_interpolate_knots` with not-a-knot knots that the function builds from the data sites.

## bspline_interpolate_end

As `bspline_interpolate` with end conditions given by the caller, which add rows to the banded system.

## bspline_least_squares

Finds the coefficients that minimise the sum of squares of the residuals: it builds the normal equations from the basis values (banded) and solves them.
