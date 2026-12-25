# Methods of src/smoothing.rs

The cubic smoothing spline `g` minimises `sum_i w_i (y_i - g(x_i))^2 + lambda integral g''(x)^2 dx` for `n >= 3` points. Units: `x` in one unit, `y` and `g` in another, `w` in 1 per `y^2`, `lambda` in `x^3 w`. The module doc of `src/smoothing.rs` gives the equations: the natural cubic spline through `g`, `R gamma = Q^T g`, and `(R + lambda Q^T W^-1 Q) gamma = Q^T y`, with a 5-band symmetric positive definite matrix solved by `L D L^T`.

## SmoothingFit accessors

`lambda`, `edf` and `sse` return the three numbers that the fit stored: the `lambda` used, the effective degrees of freedom `n - dof_res` (the trace of the hat matrix) and the weighted squared error `sum w_i (y_i - g_i)^2`. A definition; they cannot fail.

## smoothing_spline_work_len

`7 n`, with a saturating multiplication: the size of the banded storage of the solve (the fit itself uses `7 (n - 2)` values). A definition of the storage layout; it has no source.

## smoothing_spline_lambda

Calculates the fit for a given `lambda >= 0`. Steps: check `x`, `y`, the weights (each above 0), the lengths of `fit`, `slopes` and `work`, and `lambda` (finite, not negative); solve the banded system for `gamma` and the quantities `sse` and `dof_res`; then `g_i = y_i - lambda (W^-1 Q gamma)_i` and the slopes at the knots from the secants of `g` and `gamma`: `d_i = s_i - h_i (2 gamma_i + gamma_(i+1))/6`, and for the last knot `d = s + h (gamma_(n-2) + 2 gamma_(n-1))/6`. A fit or slope that is not finite gives `OutOfRange` (name `fit`). The time is proportional to `n`. Sources: Reinsch (1967) and Green and Silverman (1994) give the penalised least-squares form; nobody read them for this register, so the function stays in the gap list.

## smoothing_spline_sse

Finds the `lambda` whose weighted squared error equals `target`. The error grows with `lambda` from 0 (interpolation) to that of the weighted least-squares line, so the `lambda` is unique. Steps: check the inputs and `target` (finite, above 0); take the scale `lambda_0` (ratio of the traces of `R` and `Q^T W^-1 Q`) and the range `lambda_0 10^-d` to `lambda_0 10^d`, with `d = mantissa digits / 4` (13 for `f64`, 6 for `f32`); if the error at the low end is not below `target`, or the error at the high end is not above it, return `InvalidInput` (name `target`); else do 100 halvings of `log lambda` (the geometric mean of the ends) and solve once at the result. Sources as `smoothing_spline_lambda`; the gap stays.

## smoothing_spline_gcv

Minimises the score `V(lambda) = n sse / (n - edf)^2` (with `n - edf = dof_res`). Steps: scan `lambda` at `4 d + 1` points, two for each decade from `lambda_0 10^-d` to `lambda_0 10^d`, with a point whose `dof_res` is not above 0 given the largest number (it is not chosen); then narrow the interval around the best point with 30 halvings; solve once at the result. If the best point is an end of the range, that end is returned. Source: the score is the one of Craven and Wahba, published in Numerische Mathematik 31, 377-403. The code and the spec say 1979; Crossref gives 1978 (volume 31, issue 4). The work `craven1979` keeps the key of the spec and the year of Crossref. Nobody read it for this register; the gap stays.
