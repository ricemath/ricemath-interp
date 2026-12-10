// Package interpcgo calls Rust through the C ABI. Pure Go interp is the default.
// It needs cgo, a C compiler and target/release/libricemath_interp_capi.a.
// Build with cargo build --release -p ricemath-interp-capi from the repository root.
// It covers grid checks, interval lookup, Linear and PiecewiseCubic curves,
// spline, periodic, PCHIP, Akima, makima, bilinear and bicubic interpolation.
// Unsuffixed functions/types use float64; F32 uses float32. End conditions and extrapolation use interp types. All pure Go functions have wrappers here;
// sorted batch and SIMD are Rust/C-only (use scalar loops in pure Go).
// Successful results come from Rust. C statuses encode kind and argument position
// but lack error fields: Go checks lengths and replays failures through pure Go
// to recover typed names, indices, counts and reasons. Calls share no error state.
// Writable C buffers use separate storage; synchronize caller slice writes.
//
// This package is for tests in a clone of this repository. First build the C library:
// run cargo build --release on the capi crate, as tools/gate.sh does.
// Then run go test -tags ricemath_capi ./cgo/... in go/.
// It does not work from the module cache.
package interpcgo
