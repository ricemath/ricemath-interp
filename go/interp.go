// Package interp ports this repository's Rust crate ricemath-interp:
// linear and cubic interpolation, spline, PCHIP, Akima and makima slopes,
// sorted batch evaluation, and bilinear and bicubic interpolation on 2-D grids.
// As in src/lib.rs, derivatives have units of value per coordinate (squared
// for second derivatives); integrals have units of value times coordinate.
package interp

// Version is the version of the Rust crate being ported.
const Version = "0.1.1"

// Float accepts floating-point types and types with the same underlying type.
type Float interface{ ~float32 | ~float64 }
