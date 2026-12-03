// Package interpcgo calls Rust through the C ABI. Pure Go interp is the default.
// It requires cgo, a C compiler, and target/release/libricemath_interp_capi.a;
// first run cargo build --release -p ricemath-interp-capi from the repository root.
// It covers grid checks, interval lookup, Linear and PiecewiseCubic curves,
// spline, periodic, PCHIP, Akima, makima, bilinear and bicubic interpolation.
// Unsuffixed functions/types use float64; F32 uses float32. End conditions and
// extrapolation use interp types. All pure Go functions have wrappers here;
// sorted batch and SIMD are Rust/C-only (use scalar loops in pure Go).
// Successful results come from Rust. C statuses encode kind and argument position
// but lack error fields: Go checks storage lengths and replays failures through
// pure Go to recover typed names, indices, counts and reasons. No error state is
// shared. Writable C buffers use separate storage; synchronize caller slice writes.
package interpcgo
