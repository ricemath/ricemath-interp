test_that("the library version is a string", {
  expect_match(interp_version(), "^[0-9]+\\.[0-9]+")
})

test_that("a straight line and its integral agree with the C library", {
  x <- c(0, 1, 2, 4)
  y <- c(0, 2, 2, 6)
  expect_equal(linear_eval(x, y, 3), 4)
  expect_equal(linear_integral(x, y, 0, 4), 1 + 2 + 8)
  expect_equal(linear_values_sorted(x, y, c(0.5, 1.5, 3)), c(1, 2, 4))
})

test_that("cubic pieces reproduce a cubic spline through the points", {
  x <- c(0, 1, 2, 3, 4)
  y <- x^2
  d <- cubic_spline_slopes(x, y)
  expect_equal(d, 2 * x, tolerance = 1e-12)
  expect_equal(cubic_eval(x, y, d, 2.5), 6.25, tolerance = 1e-12)
  expect_equal(cubic_integral(x, y, d, 0, 4), 64 / 3, tolerance = 1e-12)
  expect_equal(cubic_values_sorted(x, y, d, c(0.5, 3.5)), c(0.25, 12.25), tolerance = 1e-12)
  expect_length(pchip_slopes(x, y), 5L)
  expect_length(akima_slopes(x, y), 5L)
  expect_length(makima_slopes(x, y), 5L)
})

test_that("grids work with z[i, j] at (x[i], y[j])", {
  x <- c(0, 1); y <- c(0, 1, 2)
  z <- outer(x, y, function(a, b) 1 + 2 * a + 3 * b)
  expect_equal(bilinear(x, y, z, 0.5, 1.5), 1 + 1 + 4.5)
  s <- bicubic_slopes(x, y, z)
  expect_equal(bicubic(x, y, z, s, 0.5, 1.5), 6.5, tolerance = 1e-12)
})

test_that("input the C library rejects gives an R error and the session goes on", {
  e <- tryCatch(check_grid(c(0, 2, 1)), error = function(e) e)
  expect_s3_class(e, "ricemath_interp_error")
  expect_s3_class(e, "ricemath_interp_not_increasing")
  expect_equal(e$field, "x")
  expect_error(check_grid(1), class = "ricemath_interp_too_few_points")
  expect_error(check_values(c(1, NaN)), class = "ricemath_interp_not_finite")
  expect_error(linear_eval(c(0, 1), c(0, 1), 5), class = "ricemath_interp_error")
  expect_equal(linear_eval(c(0, 1), c(0, 1), 5, "end_piece"), 5)
  expect_error(linear_eval(c(0, 1), c(0, 1, 2), 0.5), class = "ricemath_interp_length_mismatch")
  expect_error(bilinear(0:1, 0:1, matrix(0, 3, 3), 0.5, 0.5), class = "ricemath_interp_length_mismatch")
  expect_error(pchip_slopes("a", 1), class = "ricemath_interp_invalid_input")
  expect_equal(find_interval(c(0, 1, 2), 1.5), 1L)
})
