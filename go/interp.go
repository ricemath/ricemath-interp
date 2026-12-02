// Package interp ports this repository's Rust crate ricemath-interp:
// linear and cubic interpolation, spline, PCHIP, Akima and makima slopes,
// sorted batch evaluation, and bilinear and bicubic interpolation on 2-D grids.
// Values, first and second derivatives, and definite integrals use the units
// of the input values, values per coordinate, values per coordinate squared,
// and values times coordinate, respectively (as in src/lib.rs).
package interp

// Version is the version of the Rust crate being ported.
const Version = "0.1.0"

// Float accepts floating-point types and types with the same underlying type.
type Float interface{ ~float32 | ~float64 }
