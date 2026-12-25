#' Interpolation through the ricemath-interp C library.
#'
#' Every function takes plain numeric vectors and returns a number or a numeric
#' vector. A rejected input stops with an error of class
#' `ricemath_interp_error`; the condition holds `code`, `kind`, `name`,
#' `field` and `reason`.
#'
#' @name ricemathinterp
#' @useDynLib ricemathinterp, .registration = TRUE
NULL

.unpack <- function(res) {
  if (res$code != 0L) {
    cond <- structure(
      class = c(paste0("ricemath_interp_", res$name), "ricemath_interp_error", "error", "condition"),
      list(
        message = paste0(res$name, if (nzchar(res$field)) paste0(" (", res$field, ")") else "",
                         ": ", res$reason),
        call = NULL, code = res$code, kind = res$kind, name = res$name,
        field = res$field, reason = res$reason
      )
    )
    stop(cond)
  }
  res$value
}

.num <- function(v, what) {
  if (!is.numeric(v)) {
    stop(structure(class = c("ricemath_interp_invalid_input", "ricemath_interp_error", "error", "condition"),
                   list(message = paste0("invalid_input (", what, "): not a number vector"), call = NULL,
                        code = 6L, kind = 6L, name = "invalid_input", field = what,
                        reason = "not a number vector")))
  }
  as.double(v)
}

.same_length <- function(x, y) {
  if (length(x) != length(y)) {
    stop(structure(class = c("ricemath_interp_length_mismatch", "ricemath_interp_error", "error", "condition"),
                   list(message = "length_mismatch (y): x and y need the same length", call = NULL,
                        code = 4L, kind = 4L, name = "length_mismatch", field = "y",
                        reason = "x and y need the same length")))
  }
}

.ext <- function(extrapolate) {
  match.arg(extrapolate, c("error", "end_piece")) == "end_piece"
}

.slopes <- function(kind, x, y, end = "not_a_knot", left = 0, right = 0) {
  x <- .num(x, "x"); y <- .num(y, "y"); .same_length(x, y)
  ends <- c("not_a_knot", "natural", "clamped", "second_derivative")
  .unpack(.Call(rm_r_slopes, kind, x, y, match(match.arg(end, ends), ends) - 1L,
                as.double(left), as.double(right)))
}

#' Version of the C library.
#' @export
interp_version <- function() .Call(rm_r_version)

#' Check a list of knots.
#' @param x knots.
#' @param min_points least number of knots.
#' @return `TRUE` invisibly; an error when the list is not good.
#' @export
check_grid <- function(x, min_points = 2) {
  .unpack(.Call(rm_r_check, 0L, .num(x, "x"), as.double(min_points)))
  invisible(TRUE)
}

#' Check that values are finite numbers.
#' @param v values.
#' @return `TRUE` invisibly; an error when a value is not finite.
#' @export
check_values <- function(v) {
  .unpack(.Call(rm_r_check, 1L, .num(v, "v"), 0))
  invisible(TRUE)
}

#' Find the piece that holds a point.
#' @param x knots, at least 2, increasing (not checked).
#' @param t the point.
#' @return the number of the piece, counted from 0.
#' @export
find_interval <- function(x, t) as.integer(.unpack(.Call(rm_r_check, 2L, .num(x, "x"), as.double(t))))

#' Slopes at the knots.
#' @param x,y knots and values.
#' @param end end rule: "not_a_knot", "natural", "clamped" or "second_derivative".
#' @param left,right numbers for the last two end rules.
#' @return the slope at each knot.
#' @export
cubic_spline_slopes <- function(x, y, end = "not_a_knot", left = 0, right = 0) {
  .slopes(0L, x, y, end, left, right)
}

#' @rdname cubic_spline_slopes
#' @export
periodic_spline_slopes <- function(x, y) .slopes(1L, x, y)

#' @rdname cubic_spline_slopes
#' @export
pchip_slopes <- function(x, y) .slopes(2L, x, y)

#' @rdname cubic_spline_slopes
#' @export
akima_slopes <- function(x, y) .slopes(3L, x, y)

#' @rdname cubic_spline_slopes
#' @export
makima_slopes <- function(x, y) .slopes(4L, x, y)

.curve <- function(op, x, y, d, extrapolate, a, b = 0) {
  x <- .num(x, "x"); y <- .num(y, "y"); .same_length(x, y)
  if (!is.null(d)) { d <- .num(d, "d"); .same_length(x, d) }
  if (length(a) != 1L || length(b) != 1L) {
    stop("a and b must be single numbers; use linear_values_sorted for many points")
  }
  .unpack(.Call(rm_r_curve, op, x, y, d, as.integer(.ext(extrapolate)), as.double(a), as.double(b)))
}

#' Straight lines between points: value at one point.
#' @param x,y knots and values.
#' @param t the point.
#' @param extrapolate "error" or "end_piece".
#' @export
linear_eval <- function(x, y, t, extrapolate = "error") .curve(0L, x, y, NULL, extrapolate, t)

#' Straight lines between points: integral from a to b.
#' @param x,y knots and values.
#' @param a,b limits.
#' @param extrapolate "error" or "end_piece".
#' @export
linear_integral <- function(x, y, a, b, extrapolate = "error") .curve(1L, x, y, NULL, extrapolate, a, b)

#' Cubic pieces: value at one point.
#' @param x,y,d knots, values and slopes at the knots.
#' @param t the point.
#' @param extrapolate "error" or "end_piece".
#' @export
cubic_eval <- function(x, y, d, t, extrapolate = "error") .curve(2L, x, y, d, extrapolate, t)

#' Cubic pieces: integral from a to b.
#' @param x,y,d knots, values and slopes at the knots.
#' @param a,b limits.
#' @param extrapolate "error" or "end_piece".
#' @export
cubic_integral <- function(x, y, d, a, b, extrapolate = "error") .curve(3L, x, y, d, extrapolate, a, b)

.sorted <- function(op, x, y, d, t, extrapolate) {
  x <- .num(x, "x"); y <- .num(y, "y"); .same_length(x, y)
  if (!is.null(d)) { d <- .num(d, "d"); .same_length(x, d) }
  .unpack(.Call(rm_r_sorted, op, x, y, d, as.integer(.ext(extrapolate)), .num(t, "t")))
}

#' Straight lines: values at many points in increasing order.
#' @param x,y knots and values.
#' @param t points, in increasing order.
#' @param extrapolate "error" or "end_piece".
#' @export
linear_values_sorted <- function(x, y, t, extrapolate = "error") .sorted(0L, x, y, NULL, t, extrapolate)

#' Cubic pieces: values at many points in increasing order.
#' @param x,y,d knots, values and slopes.
#' @param t points, in increasing order.
#' @param extrapolate "error" or "end_piece".
#' @export
cubic_values_sorted <- function(x, y, d, t, extrapolate = "error") .sorted(1L, x, y, d, t, extrapolate)

.grid <- function(op, x, y, z, slopes, px, py, extrapolate) {
  x <- .num(x, "x"); y <- .num(y, "y")
  if (!is.matrix(z) || nrow(z) != length(x) || ncol(z) != length(y)) {
    stop(structure(class = c("ricemath_interp_length_mismatch", "ricemath_interp_error", "error", "condition"),
                   list(message = "length_mismatch (z): z must be a matrix with length(x) rows and length(y) columns",
                        call = NULL, code = 4L, kind = 4L, name = "length_mismatch", field = "z",
                        reason = "z must be a matrix with length(x) rows and length(y) columns")))
  }
  .num(z, "z"); zz <- as.double(t(z))
  sl <- if (is.null(slopes)) 0 else .num(slopes, "slopes")
  .unpack(.Call(rm_r_grid, op, x, y, zz, sl, as.double(px), as.double(py), as.integer(.ext(extrapolate))))
}

#' Bilinear value on a grid.
#' @param x,y knots of the two axes.
#' @param z matrix with `length(x)` rows and `length(y)` columns.
#' @param px,py the point.
#' @param extrapolate "error" or "end_piece".
#' @export
bilinear <- function(x, y, z, px, py, extrapolate = "error") .grid(0L, x, y, z, NULL, px, py, extrapolate)

#' Slopes of a bicubic grid.
#' @param x,y knots of the two axes.
#' @param z matrix with `length(x)` rows and `length(y)` columns.
#' @return a numeric vector to give to `bicubic`.
#' @export
bicubic_slopes <- function(x, y, z) .grid(1L, x, y, z, NULL, 0, 0, "error")

#' Bicubic value on a grid.
#' @param x,y knots of the two axes.
#' @param z matrix with `length(x)` rows and `length(y)` columns.
#' @param slopes the result of `bicubic_slopes`.
#' @param px,py the point.
#' @param extrapolate "error" or "end_piece".
#' @export
bicubic <- function(x, y, z, slopes, px, py, extrapolate = "error") .grid(2L, x, y, z, slopes, px, py, extrapolate)

# ---- B-splines and smoothing splines (double precision only: R numbers are doubles) ----

#' Basis functions of a B-spline.
#' @param t knots, not decreasing; a spline of degree `k` with `n` coefficients has `n + k + 1` knots.
#' @param k degree, 0 to 7.
#' @param x the point, inside the knots.
#' @return a list with `values` (the `k + 1` basis values) and `span` (the span index, counted from 0).
#' @export
bspline_basis <- function(t, k, x) .unpack(.Call(rm_r_bs_basis, .num(t, "t"), as.integer(k), as.double(x), -1L))

#' Basis functions and their derivatives of orders 0 to `order`.
#' @inheritParams bspline_basis
#' @param order highest derivative order.
#' @return a list with `values` (row r holds the derivative of order r, by rows) and `span`.
#' @export
bspline_basis_derivs <- function(t, k, x, order) {
  .unpack(.Call(rm_r_bs_basis, .num(t, "t"), as.integer(k), as.double(x), as.integer(order)))
}

#' Value of a B-spline.
#' @inheritParams bspline_basis
#' @param c coefficients.
#' @return the value at `x`.
#' @export
bspline_value <- function(t, c, k, x) {
  .unpack(.Call(rm_r_bs_eval, 0L, .num(t, "t"), .num(c, "c"), as.integer(k), as.double(x), 0, 0L, 0L))
}

#' Derivative of a B-spline.
#' @inheritParams bspline_value
#' @param order derivative order.
#' @param extrapolate "error" or "end_piece".
#' @return the derivative at `x`.
#' @export
bspline_derivative <- function(t, c, k, x, order, extrapolate = "error") {
  .unpack(.Call(rm_r_bs_eval, 1L, .num(t, "t"), .num(c, "c"), as.integer(k), as.double(x), 0,
                as.integer(order), as.integer(.ext(extrapolate))))
}

#' Integral of a B-spline.
#' @inheritParams bspline_value
#' @param a,b limits.
#' @return the integral from `a` to `b`.
#' @export
bspline_integral <- function(t, c, k, a, b) {
  .unpack(.Call(rm_r_bs_eval, 2L, .num(t, "t"), .num(c, "c"), as.integer(k), as.double(a), as.double(b), 0L, 0L))
}

#' Insert a knot.
#' @inheritParams bspline_value
#' @return a list with the new knots `t` and coefficients `c`; the curve does not change.
#' @export
bspline_insert_knot <- function(t, c, k, x) {
  .unpack(.Call(rm_r_bs_insert, .num(t, "t"), .num(c, "c"), as.integer(k), as.double(x)))
}

.fit <- function(op, t, x, y, k, end = 0L, left = numeric(0), right = numeric(0)) {
  x <- .num(x, "x"); y <- .num(y, "y"); .same_length(x, y)
  .unpack(.Call(rm_r_bs_fit, op, .num(t, "t"), x, y, as.integer(k), as.integer(end),
                .num(left, "left"), .num(right, "right")))
}

#' Coefficients of the spline on given knots through the points.
#' @param t knots.
#' @param x,y points.
#' @param k degree.
#' @return a list with `t` and `c`.
#' @export
bspline_interpolate_knots <- function(t, x, y, k) .fit(0L, t, x, y, k)

#' Interpolating spline with not-a-knot ends.
#' @inheritParams bspline_interpolate_knots
#' @return a list with the knots `t` and coefficients `c`.
#' @export
bspline_interpolate <- function(x, y, k) .fit(1L, numeric(0), x, y, k)

#' Interpolating spline with an end rule.
#' @inheritParams bspline_interpolate
#' @param end "not_a_knot", "natural" or "clamped" (odd degree).
#' @param left,right the `(k - 1) / 2` end derivatives for "clamped".
#' @return a list with `t` and `c`.
#' @export
bspline_interpolate_end <- function(x, y, k, end = "not_a_knot", left = numeric(0), right = numeric(0)) {
  ends <- c("not_a_knot", "natural", "clamped")
  .fit(2L, numeric(0), x, y, k, match(match.arg(end, ends), ends) - 1L, left, right)
}

#' Least-squares spline on given knots.
#' @inheritParams bspline_interpolate_knots
#' @return a list with `t` and `c`.
#' @export
bspline_least_squares <- function(t, x, y, k) .fit(3L, t, x, y, k)

.smooth <- function(op, x, y, w, param) {
  x <- .num(x, "x"); y <- .num(y, "y"); .same_length(x, y)
  if (!is.null(w)) w <- .num(w, "w")
  .unpack(.Call(rm_r_smooth, op, x, y, w, as.double(param)))
}

#' Smoothing spline with a given penalty.
#' @param x,y data.
#' @param lambda penalty, at least 0.
#' @param w weights, or `NULL` for unit weights.
#' @return a list with `fit`, `slopes`, `lambda`, `edf` and `sse`.
#' @export
smoothing_spline_lambda <- function(x, y, lambda, w = NULL) .smooth(0L, x, y, w, lambda)

#' Smoothing spline with a given weighted squared error.
#' @inheritParams smoothing_spline_lambda
#' @param target the weighted squared error.
#' @return as `smoothing_spline_lambda`.
#' @export
smoothing_spline_sse <- function(x, y, target, w = NULL) .smooth(1L, x, y, w, target)

#' Smoothing spline with the penalty chosen by cross-validation.
#' @inheritParams smoothing_spline_lambda
#' @return as `smoothing_spline_lambda`.
#' @export
smoothing_spline_gcv <- function(x, y, w = NULL) .smooth(2L, x, y, w, 0)

# ---- Floater-Hormann rational interpolation (double precision only: R numbers are doubles) ----

.rat <- function(op, x, y = 0, w = 0, d = 0L, t = 0, extrapolate = "error") {
  .unpack(.Call(rm_r_rational, as.integer(op), .num(x, "x"), .num(y, "y"), .num(w, "w"), as.integer(d),
                as.double(t), as.integer(.ext(extrapolate))))
}

#' Weights of the Floater-Hormann rational interpolant.
#' @param x nodes, strictly increasing.
#' @param d blending degree, 0 to `length(x) - 1`; 3 is a good start.
#' @return one weight for each node.
#' @export
floater_hormann_weights <- function(x, d) .rat(0L, x, d = d)

#' Value of the rational interpolant with given weights.
#' @inheritParams floater_hormann_weights
#' @param y values at the nodes.
#' @param w the weights of `floater_hormann_weights`.
#' @param t the point.
#' @param extrapolate "error" or "end_piece".
#' @return the value at `t`.
#' @export
barycentric_rational_eval <- function(x, y, w, t, extrapolate = "error") .rat(1L, x, y, w, t = t, extrapolate = extrapolate)

#' First derivative of the rational interpolant with given weights.
#' @inheritParams barycentric_rational_eval
#' @return the derivative at `t`.
#' @export
barycentric_rational_derivative <- function(x, y, w, t, extrapolate = "error") {
  .rat(2L, x, y, w, t = t, extrapolate = extrapolate)
}

#' Floater-Hormann rational interpolant: weights and value in one call.
#' @inheritParams barycentric_rational_eval
#' @param d blending degree, 0 to `length(x) - 1`.
#' @return the value at `t`.
#' @export
floater_hormann <- function(x, y, d, t, extrapolate = "error") .rat(3L, x, y, d = d, t = t, extrapolate = extrapolate)

# ---- AAA rational approximation ----

#' Fit an AAA rational approximation.
#' @param z,f samples; `z` has all different values.
#' @param tolerance relative tolerance.
#' @param max_degree largest number of support points, 1 to 60.
#' @return a numeric vector `fit` (support points, their values and the weights) to give to `aaa_eval`.
#' @export
aaa_fit <- function(z, f, tolerance = 1e-13, max_degree = 20L) {
  z <- .num(z, "z"); f <- .num(f, "f"); .same_length(z, f)
  .unpack(.Call(rm_r_aaa, 0L, z, f, as.double(tolerance), as.integer(max_degree), NULL))
}

#' Value of an AAA approximation.
#' @param fit the result of `aaa_fit`.
#' @param x the point.
#' @export
aaa_eval <- function(fit, x) .unpack(.Call(rm_r_aaa, 1L, as.double(x), NULL, 0, 1L, .num(fit, "fit")))

# ---- Finite-difference weights ----

.fd <- function(op, x = numeric(0), y = NULL, u = NULL, a = 0, i1 = 0L, i2 = 0L, i3 = 0L) {
  .unpack(.Call(rm_r_fd, op, .num(x, "x"), if (is.null(y)) NULL else .num(y, "y"),
                if (is.null(u)) NULL else .num(u, "u"), as.double(a), as.integer(i1), as.integer(i2), as.integer(i3)))
}

#' Weights of the derivative of one order at a point, for given nodes.
#' @param x0 the point.
#' @param nodes the nodes.
#' @param order derivative order.
#' @return one weight for each node.
#' @export
fd_weights <- function(x0, nodes, order) .fd(0L, nodes, a = x0, i1 = order)

#' Weights of all orders from 0 to `max_order`.
#' @inheritParams fd_weights
#' @param max_order highest order.
#' @return a matrix with `max_order + 1` rows (one for each order) and one column for each node.
#' @export
fd_weights_all_orders <- function(x0, nodes, max_order) {
  v <- .fd(1L, nodes, a = x0, i1 = max_order)
  matrix(v, nrow = as.integer(max_order) + 1L, byrow = TRUE)
}

#' Weights of a standard stencil on spacing 1.
#' @param order derivative order.
#' @param accuracy accuracy order.
#' @param kind "central", "forward" or "backward".
#' @export
fd_stencil_uniform <- function(order, accuracy, kind = "central") {
  kinds <- c("central", "forward", "backward")
  .fd(2L, i1 = order, i2 = accuracy, i3 = match(match.arg(kind, kinds), kinds) - 1L)
}

#' Derivative of sampled data at every sample.
#' @param x,y samples.
#' @param order derivative order.
#' @param points number of points of each stencil.
#' @export
derivative_sampled <- function(x, y, order = 1L, points = 3L) {
  x <- .num(x, "x"); y <- .num(y, "y"); .same_length(x, y)
  .fd(3L, x, y, i1 = order, i2 = points)
}

#' Derivative of sampled data at one point.
#' @inheritParams derivative_sampled
#' @param xq the point, inside the data.
#' @export
derivative_at <- function(x, y, xq, order = 1L, points = 3L) {
  x <- .num(x, "x"); y <- .num(y, "y"); .same_length(x, y)
  .fd(4L, x, y, a = xq, i1 = order, i2 = points)
}

#' Derivative of sampled data with uncertainty at every sample.
#' @inheritParams derivative_sampled
#' @param u_y uncertainty of each value of `y`.
#' @return a list with `value` and `uncertainty`.
#' @export
derivative_sampled_u <- function(x, y, u_y, order = 1L, points = 3L) {
  x <- .num(x, "x"); y <- .num(y, "y"); .same_length(x, y)
  .fd(5L, x, y, u_y, i1 = order, i2 = points)
}

#' Derivative of sampled data with uncertainty at one point.
#' @inheritParams derivative_at
#' @param u_y uncertainty of each value of `y`.
#' @return `c(value, uncertainty)`.
#' @export
derivative_at_u <- function(x, y, u_y, xq, order = 1L, points = 3L) {
  x <- .num(x, "x"); y <- .num(y, "y"); .same_length(x, y)
  .fd(6L, x, y, u_y, a = xq, i1 = order, i2 = points)
}

#' Noise gain `sqrt(sum(w^2))` of a table of weights.
#' @param weights the weights.
#' @export
noise_gain <- function(weights) .fd(7L, weights)

# ---- Values with uncertainty, covariance and influence weights ----

.unc <- function(op, x, y = NULL, u = NULL, q = 0, end = "not_a_knot", left = 0, right = 0) {
  x <- .num(x, "x")
  if (!is.null(y)) { y <- .num(y, "y"); .same_length(x, y) }
  if (!is.null(u)) u <- .num(u, "u")
  ends <- c("not_a_knot", "natural", "clamped", "second_derivative")
  e <- c(match(match.arg(end, ends), ends) - 1, as.double(left), as.double(right))
  .unpack(.Call(rm_r_unc, as.integer(op), x, y, u, as.double(q), e))
}

#' Linear interpolation with uncertainty.
#' @param x,y knots and values.
#' @param u_y uncertainty of each value (independent).
#' @param xq the point.
#' @return `c(value, uncertainty)`.
#' @export
linear_u <- function(x, y, u_y, xq) .unc(0L, x, y, u_y, xq)

#' @rdname linear_u
#' @param cov covariance matrix of `y`, `length(x)` by `length(x)`.
#' @export
linear_u_cov <- function(x, y, cov, xq) .unc(1L, x, y, as.double(t(cov)), xq)

#' @rdname linear_u
#' @param u_xq uncertainty of the point.
#' @export
linear_u_xq <- function(x, y, u_y, xq, u_xq) .unc(2L, x, y, u_y, c(xq, u_xq))

#' Covariance of two linear values.
#' @param x knots.
#' @param u_y uncertainty of each value.
#' @param xq1,xq2 the two points.
#' @export
covariance_between_linear <- function(x, u_y, xq1, xq2) .unc(3L, x, NULL, u_y, c(xq1, xq2))

#' Cubic spline value with uncertainty.
#' @inheritParams linear_u
#' @param end end rule: "not_a_knot", "natural", "clamped" or "second_derivative".
#' @param left,right numbers for the last two end rules.
#' @return `c(value, uncertainty)`.
#' @export
cubic_u <- function(x, y, u_y, xq, end = "not_a_knot", left = 0, right = 0) .unc(4L, x, y, u_y, xq, end, left, right)

#' @rdname cubic_u
#' @param cov covariance matrix of `y`.
#' @export
cubic_u_cov <- function(x, y, cov, xq, end = "not_a_knot", left = 0, right = 0) {
  .unc(5L, x, y, as.double(t(cov)), xq, end, left, right)
}

#' @rdname cubic_u
#' @param u_xq uncertainty of the point.
#' @export
cubic_u_xq <- function(x, y, u_y, xq, u_xq, end = "not_a_knot", left = 0, right = 0) {
  .unc(6L, x, y, u_y, c(xq, u_xq), end, left, right)
}

#' Covariance of two cubic spline values.
#' @inheritParams covariance_between_linear
#' @inheritParams cubic_u
#' @export
covariance_between_cubic <- function(x, u_y, xq1, xq2, end = "not_a_knot", left = 0, right = 0) {
  .unc(7L, x, NULL, u_y, c(xq1, xq2), end, left, right)
}

#' PCHIP value with uncertainty.
#' @inheritParams linear_u
#' @return `c(value, uncertainty)`; the attribute `rule_switch` is 1 when the slope rule switches.
#' @export
pchip_u <- function(x, y, u_y, xq) .unc(8L, x, y, u_y, xq)

#' @rdname pchip_u
#' @param u_xq uncertainty of the point.
#' @export
pchip_u_xq <- function(x, y, u_y, xq, u_xq) .unc(9L, x, y, u_y, c(xq, u_xq))

#' Akima value with uncertainty.
#' @inheritParams pchip_u
#' @export
akima_u <- function(x, y, u_y, xq) .unc(10L, x, y, u_y, xq)

#' @rdname akima_u
#' @param u_xq uncertainty of the point.
#' @export
akima_u_xq <- function(x, y, u_y, xq, u_xq) .unc(11L, x, y, u_y, c(xq, u_xq))

#' Weights of the table values for linear interpolation at a point.
#' @param x knots.
#' @param xq the point.
#' @export
influence_weights_linear <- function(x, xq) .unc(12L, x, q = xq)

#' Weights of the table values for the cubic spline at a point.
#' @inheritParams influence_weights_linear
#' @inheritParams cubic_u
#' @export
influence_weights_cubic <- function(x, xq, end = "not_a_knot", left = 0, right = 0) {
  .unc(13L, x, q = xq, end = end, left = left, right = right)
}

# ---- Grids in 3 and more dimensions, and scattered points ----

.need_len <- function(v, n, what) {
  if (length(v) != n) {
    stop(structure(class = c("ricemath_interp_length_mismatch", "ricemath_interp_error", "error", "condition"),
                   list(message = paste0("length_mismatch (", what, "): need ", n, " numbers"), call = NULL,
                        code = 4L, kind = 4L, name = "length_mismatch", field = what,
                        reason = paste0("need ", n, " numbers"))))
  }
}

.outside <- function(outside) match(match.arg(outside, c("error", "edge", "extend")), c("error", "edge", "extend")) - 1L

# axes: list of numeric vectors; z: array with one dimension for each axis (R order); passed row-major.
.nd <- function(op, axes, z = NULL, p = NULL, s = NULL, outside = "error") {
  if (!is.list(axes)) axes <- list(axes)
  axes <- lapply(axes, .num, what = "axes")
  zz <- numeric(0)
  if (!is.null(z)) {
    d <- if (is.null(dim(z))) length(z) else dim(z)
    z <- array(.num(z, "z"), dim = d)
    if (!identical(as.integer(d), as.integer(lengths(axes)))) {
      stop(structure(class = c("ricemath_interp_length_mismatch", "ricemath_interp_error", "error", "condition"),
                     list(message = "length_mismatch (z): z must have one dimension for each axis", call = NULL,
                          code = 4L, kind = 4L, name = "length_mismatch", field = "z",
                          reason = "z must have one dimension for each axis")))
    }
    zz <- as.double(if (length(d) > 1L) aperm(z, rev(seq_along(d))) else z)
  }
  if (!is.null(p) && op != 4L) .need_len(p, length(axes), "p")
  .unpack(.Call(rm_r_nd, as.integer(op), unlist(axes), as.double(lengths(axes)), zz,
                if (is.null(p)) numeric(0) else .num(p, "p"), if (is.null(s)) NULL else .num(s, "s"),
                .outside(outside), c(0, 0)))
}

#' Linear interpolation on a grid in any number of dimensions (1 to 8).
#' @param axes list of the knots of each axis.
#' @param z array with one dimension for each axis.
#' @param p the point: one number for each axis.
#' @param outside "error", "edge" or "extend".
#' @export
linear_nd <- function(axes, z, p, outside = "error") .nd(0L, axes, z, p, outside = outside)

#' Linear interpolation with the gradient.
#' @inheritParams linear_nd
#' @return a numeric vector: the value, then the partial derivative for each axis.
#' @export
linear_nd_grad <- function(axes, z, p, outside = "error") .nd(1L, axes, z, p, outside = outside)

#' Nearest value on a grid.
#' @inheritParams linear_nd
#' @export
nearest_nd <- function(axes, z, p, outside = "error") .nd(2L, axes, z, p, outside = outside)

#' Trilinear value on a grid with 3 axes.
#' @param x,y,w the three axes.
#' @param z array with `length(x)`, `length(y)` and `length(w)` as dimensions.
#' @param p the point: 3 numbers.
#' @param outside "error", "edge" or "extend".
#' @export
linear3 <- function(x, y, w, z, p, outside = "error") .nd(3L, list(x, y, w), z, p, outside = outside)

#' Slopes of a tricubic grid.
#' @inheritParams linear3
#' @return a numeric vector to give to `tricubic`.
#' @export
tricubic_slopes <- function(x, y, w, z) .nd(4L, list(x, y, w), z)

#' Tricubic value on a grid with 3 axes.
#' @inheritParams linear3
#' @param slopes the result of `tricubic_slopes`.
#' @return a numeric vector: the value and the partial derivatives for x, y and w.
#' @export
tricubic <- function(x, y, w, z, slopes, p, outside = "error") .nd(5L, list(x, y, w), z, p, slopes, outside)

.kernels <- c("thin_plate", "cubic", "gaussian", "multiquadric")

.sc <- function(op, first, dim, pts, s, p = numeric(0), shape = 1, smoothing = 0) {
  .unpack(.Call(rm_r_nd, as.integer(op), NULL, numeric(0), .num(pts, "pts"), .num(p, "p"), .num(s, "s"),
                as.integer(c(first, dim)), c(as.double(shape), as.double(smoothing))))
}

.kernel <- function(kernel) match(match.arg(kernel, .kernels), .kernels) - 1L

#' Fit a radial basis function interpolant.
#' @param pts points, a matrix with one row for each point and `dim` columns (1 to 3).
#' @param y the value at each point.
#' @param kernel "thin_plate", "cubic", "gaussian" or "multiquadric".
#' @param shape shape number of the kernel.
#' @param smoothing smoothing number, at least 0.
#' @return the coefficients to give to `rbf_value`.
#' @export
rbf_fit <- function(pts, y, kernel = "cubic", shape = 1, smoothing = 0) {
  pts <- as.matrix(pts)
  .sc(6L, .kernel(kernel), ncol(pts), as.double(t(pts)), y, shape = shape, smoothing = smoothing)
}

#' Value of a radial basis function interpolant.
#' @inheritParams rbf_fit
#' @param coef the result of `rbf_fit`.
#' @param p the point: `ncol(pts)` numbers.
#' @export
rbf_value <- function(pts, coef, p, kernel = "cubic", shape = 1) {
  pts <- as.matrix(pts)
  .need_len(p, ncol(pts), "p")
  .sc(7L, .kernel(kernel), ncol(pts), as.double(t(pts)), coef, p, shape)
}

#' Inverse-distance weighting.
#' @inheritParams rbf_fit
#' @param p the point.
#' @param power 1 or more.
#' @export
idw_value <- function(pts, y, p, power = 2L) {
  pts <- as.matrix(pts)
  .need_len(p, ncol(pts), "p")
  .sc(8L, power, ncol(pts), as.double(t(pts)), y, p)
}
