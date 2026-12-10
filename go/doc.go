// Package interp calculates interpolation in pure Go.
// It is a port of the Rust crate ricemath-interp of this repository.
//
// The package holds linear and cubic interpolation, spline, PCHIP, Akima and
// makima slopes, and bilinear and bicubic interpolation on 2-D grids.
// Derivatives have units of value per coordinate (squared for second
// derivatives). Integrals have units of value times coordinate.
//
// The package uses the Go standard library only. It needs no cgo and no other module.
//
// # Types
//
// Each function takes float32 or float64 through the type set [Float].
// The curve types are [Linear] and [PiecewiseCubic].
// The options are [EndCondition] and [Extrapolate].
//
// # Errors
//
// A function does not panic on bad input. It returns an error.
// Each error is a sentinel (for example [ErrNotIncreasing]) and a pointer type
// (for example [NotIncreasingError]). Use [errors.Is] to match the sentinel.
// Use [errors.As] to get the fields.
//
// # Examples
//
// See the examples in the file example_test.go and the README of the module.
package interp
