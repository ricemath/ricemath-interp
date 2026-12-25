# Floater-Hormann functions: the exact cubic of the Rust tests (value 1e-11, derivative 1e-9), invalid input.
x <- c(0.0, 0.3, 0.5, 1.1, 1.4, 2.0, 2.7)
p <- function(t) 1 - 2 * t + 0.5 * t^2 - t^3
dp <- function(t) -2 + t - 3 * t^2
y <- p(x)

test_that("the cubic is reproduced", {
  w <- floater_hormann_weights(x, 3L)
  expect_length(w, 7L)
  for (t in c(0.1, 0.77, 1.25, 1.9, 2.4)) {
    expect_lt(abs(barycentric_rational_eval(x, y, w, t) - p(t)), 1e-11)
    expect_lt(abs(barycentric_rational_derivative(x, y, w, t) - dp(t)), 1e-9)
    expect_lt(abs(floater_hormann(x, y, 3L, t) - p(t)), 1e-11)
  }
})

test_that("invalid inputs give errors", {
  expect_error(floater_hormann(x, y, 3L, 9.0), class = "ricemath_interp_outside_grid")
  expect_lt(abs(floater_hormann(x, y, 3L, 9.0, "end_piece") - p(9.0)), 1e-6)
  expect_error(floater_hormann_weights(x, 7L), class = "ricemath_interp_error")
})
