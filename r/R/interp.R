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
