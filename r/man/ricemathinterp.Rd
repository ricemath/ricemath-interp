\name{ricemathinterp}
\alias{ricemathinterp}
\alias{interp_version}
\alias{check_grid}
\alias{check_values}
\alias{find_interval}
\alias{cubic_spline_slopes}
\alias{periodic_spline_slopes}
\alias{pchip_slopes}
\alias{akima_slopes}
\alias{makima_slopes}
\alias{linear_eval}
\alias{linear_integral}
\alias{cubic_eval}
\alias{cubic_integral}
\alias{linear_values_sorted}
\alias{cubic_values_sorted}
\alias{bilinear}
\alias{bicubic_slopes}
\alias{bicubic}
\title{Interpolation through the ricemath-interp C library}
\description{
Linear and cubic interpolation of tabulated data, slopes for cubic pieces,
integrals and two-dimensional grids. A rejected input stops with an error of
class \code{ricemath_interp_error}.
}
\usage{
interp_version()
check_grid(x, min_points = 2)
check_values(v)
find_interval(x, t)
cubic_spline_slopes(x, y, end = "not_a_knot", left = 0, right = 0)
periodic_spline_slopes(x, y)
pchip_slopes(x, y)
akima_slopes(x, y)
makima_slopes(x, y)
linear_eval(x, y, t, extrapolate = "error")
linear_integral(x, y, a, b, extrapolate = "error")
cubic_eval(x, y, d, t, extrapolate = "error")
cubic_integral(x, y, d, a, b, extrapolate = "error")
linear_values_sorted(x, y, t, extrapolate = "error")
cubic_values_sorted(x, y, d, t, extrapolate = "error")
bilinear(x, y, z, px, py, extrapolate = "error")
bicubic_slopes(x, y, z)
bicubic(x, y, z, slopes, px, py, extrapolate = "error")
}
\arguments{
\item{x, y}{knots and values; numeric vectors of the same length.}
\item{v}{values to check.}
\item{d}{slopes at the knots.}
\item{z}{matrix with length(x) rows and length(y) columns.}
\item{slopes}{the result of bicubic_slopes.}
\item{t, a, b, px, py}{points and limits.}
\item{min_points}{least number of knots.}
\item{end, left, right}{end rule of a cubic spline and its numbers.}
\item{extrapolate}{"error" or "end_piece".}
}
\value{A number or a numeric vector.}
\examples{
x <- c(0, 1, 2, 3)
y <- c(0, 1, 4, 9)
d <- cubic_spline_slopes(x, y)
cubic_eval(x, y, d, 1.5)
}
