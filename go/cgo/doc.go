// Package interpcgo calls the Rust interpolation library through its C ABI.
// The pure Go package interp is the default choice. This optional package needs
// cgo, a C compiler, and target/release/libricemath_interp_capi.a; build that
// library with cargo build --release -p ricemath-interp-capi first.
//
// It covers grid checks, interval lookup, Linear and PiecewiseCubic curves,
// spline, periodic, PCHIP, Akima and makima slopes, and bilinear and bicubic
// interpolation. Unsuffixed functions and types use float64; F32 uses float32.
// End conditions and extrapolation rules use the types from package interp.
// Sorted batch and SIMD functions remain available only in Rust and C; the pure
// Go package offers scalar loops instead. All pure Go public functions have
// corresponding wrappers here; no other pure Go function is omitted.
//
// Successful numerical results come from Rust. The C status contains an error
// kind and argument position, without full error fields. Go validates storage
// lengths before crossing the boundary and replays failures through pure Go to
// recover typed errors, input names, indices, counts and reasons. No error state
// is shared between calls. Internal writable buffers enforce C's no-alias rule;
// callers must synchronize concurrent writes to their own slices.
package interpcgo
