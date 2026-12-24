# Replay of tests/bspline_data and tests/smoothing_data, and one invalid input per group.
root <- normalizePath(file.path(testthat::test_path(), "..", "..", "..", "tests"))
eps <- 2.220446049250313e-16
rows <- function(file, kind) {
  lines <- readLines(file.path(root, file))
  lines <- lines[!startsWith(lines, "#")]
  Filter(function(r) r[1] == kind, strsplit(lines, "\t", fixed = TRUE))
}
lst <- function(s) if (nzchar(s)) as.numeric(strsplit(s, ";", fixed = TRUE)[[1]]) else numeric(0)
near <- function(got, want, scale, k) abs(got - want) <= k * eps * max(scale, 1)

test_that("value and integral rows replay", {
  for (r in rows("bspline_data/bspline.tsv", "value")) {
    cc <- lst(r[4]); ord <- as.integer(r[6])
    got <- bspline_derivative(lst(r[3]), cc, as.integer(r[2]), as.numeric(r[5]), ord)
    expect_true(near(got, as.numeric(r[7]), max(abs(cc)) * 16^ord, 256))
  }
  for (r in rows("bspline_data/bspline.tsv", "integral")) {
    cc <- lst(r[4]); ab <- lst(r[5])
    expect_true(near(bspline_integral(lst(r[3]), cc, as.integer(r[2]), ab[1], ab[2]), as.numeric(r[7]), max(abs(cc)), 256))
  }
})

test_that("smoothing rows replay", {
  for (r in rows("smoothing_data/smoothing.tsv", "lam")) {
    x <- lst(r[3]); y <- lst(r[4]); w <- lst(r[5])
    f <- smoothing_spline_lambda(x, y, as.numeric(r[6]), if (length(w)) w else NULL)
    want <- lst(r[7])
    expect_true(all(abs(f$fit - want) <= 4096 * eps * max(abs(y), 1)))
    expect_true(near(f$edf, as.numeric(r[8]), length(x), 4096))
  }
})

test_that("interpolation, the page example and invalid inputs", {
  fit <- bspline_interpolate(0:4, c(1, 3, 2, 5, 4), 3L)
  expect_equal(bspline_value(fit$t, fit$c, 3L, 2), 2, tolerance = 1e-12)
  expect_equal(bspline_value(c(0, 0, 1, 1), c(0, 1), 1L, 0.25), 0.25)
  expect_length(smoothing_spline_gcv(0:4, c(1, 3, 2, 5, 4))$fit, 5L)
  expect_error(bspline_value(c(0, 0, 1, 1), c(0, 1), 1L, 5), class = "ricemath_interp_outside_grid")
  expect_error(bspline_value(c(0, 0, 1, 1), c(0, 1), 9L, 0.5), class = "ricemath_interp_invalid_input")
  expect_error(smoothing_spline_lambda(0:2, c(1, 2, 3), -1), class = "ricemath_interp_invalid_input")
})
