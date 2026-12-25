# Grids in 3 and more dimensions in Rust (INTERP-GRIDS-IN-3-AND-MORE-DIMENSIONS-RS)

Module `ricemath_interp::ndgrid` (`src/ndgrid.rs`). Later tasks for other languages read the
signatures below. No item is re-exported at the crate root (design point I14). No present function,
type or result changed. the C library and some other languages have them now (see the end of this note).

## Signatures

```rust
pub enum Outside { Error /* default */, Edge, Extend }
pub fn linear_nd<T: Float>(axes: &[&[T]], z: &[T], p: &[T], outside: Outside) -> Result<T, Error>
pub fn linear_nd_grad<T: Float>(axes: &[&[T]], z: &[T], p: &[T], outside: Outside, grad: &mut [T]) -> Result<T, Error>
pub fn linear3<T: Float>(x: &[T], y: &[T], w: &[T], z: &[T], p: [T; 3], outside: Outside) -> Result<[T; 4], Error>
pub fn nearest_nd<T: Float>(axes: &[&[T]], z: &[T], p: &[T], outside: Outside) -> Result<T, Error>
pub fn tricubic_slopes_len(nx: usize, ny: usize, nw: usize) -> usize
pub fn tricubic_slopes<T: Float>(x: &[T], y: &[T], w: &[T], z: &[T], work: &mut [T], slopes: &mut [T]) -> Result<(), Error>
pub fn tricubic<T: Float>(x: &[T], y: &[T], w: &[T], z: &[T], slopes: &[T], p: [T; 3], outside: Outside) -> Result<[T; 4], Error>
```

`T` is `f32` or `f64`. Each axis is strictly increasing with at least 2 knots (at least 4 knots for
a cubic to be reproduced exactly by `tricubic`). `axes` has 1 to 8 axes (`InvalidInput` named
`"axes"` otherwise, also when the number of grid values overflows `usize`). Axis errors are named
`"axes[k]"`.

**Order of the values.** Row-major, last axis fastest: `z[((i0 * n1 + i1) * n2 + i2) ...]`. For
axes of 2, 3 and 2 knots: `z[(i0 * 3 + i1) * 2 + i2]`, so `z[0]` is at `(0,0,0)`, `z[1]` at
`(0,0,1)`, `z[2]` at `(0,1,0)`, `z[6]` at `(1,0,0)`. Same order as `bilinear` (`z[i * ny + j]`).

**Outputs.** The 3-D functions give `[value, d/dx, d/dy, d/dw]`. `linear_nd_grad` gives the value and
writes N partials to `grad` (`LengthMismatch` named `"grad"` otherwise). `tricubic_slopes` fills
`7 n` values in 7 blocks of `n = nx ny nw`: `zx, zy, zxy, zw, zxw, zyw, zxyw`; `work` has at least
3 times the longest axis. Errors: `TooFewPoints`, `NotIncreasing`, `NotFinite`, `LengthMismatch`
(`z`, `p`, `grad`, `slopes`), `BufferTooShort` (`work`), `InvalidInput` (`axes`, `p`),
`OutsideGrid`, `OutOfRange` (`value`, `slopes`).

**Outside.** `Error`: `OutsideGrid`. `Edge`: each coordinate outside an axis is moved to the end of
that axis; the gradient component of that axis is 0. `Extend`: the end cell continues (linear or
cubic). For `nearest_nd`, `Edge` and `Extend` both give the edge knot. At a tie in `nearest_nd` the
lower knot is taken. A point on a knot uses the cell on its right (the last knot, the last cell).

## Method and sources

Derived from the definition of each function; no paper and no code of another library was read.
Citations: `read: none`, `locator: missing`. Linear: in a cell the interpolant is linear in each
axis and equals `z` at the corners; folding one axis at a time (`a + s (b - a)`) gives it, and for 2
axes it is the arithmetic of `bilinear`, so the results are equal bit for bit. Tricubic: the tensor
form of `bicubic`: Hermite interpolation along `x`, then `y`, then `w`, with the 7 slope blocks that
are not-a-knot spline slopes in the tensor order. No constant is taken from memory.

## Accuracy (measured by `tests/ndgrid.rs`)

Reference values come from `tools/oracle/gen_ndgrid.py` (exact rational arithmetic, no code of the
crate), file `tests/ndgrid_data/ndgrid.tsv`. Linear, 1 to 5 axes: value within `1e-13 (1 + 16 max|z|)`
and gradient within 8 times that. Products of cubics with the tricubic method: within
`1e-11 (1 + 16 max|z|)`. Linear function with 8 axes: within `1e-12`. Two axes: equal to `bilinear`
bit for bit. New tests run in under 1 s.

## Left out, with the reason

- Versions with uncertainties (`_u`): the crate has no `_u` function, so none was added.
- N-dimensional tricubic (more than 3 axes): the task asks for the tensor form of the bicubic method
  in 3 dimensions; each axis adds a factor 2 in the number of slope blocks (`2^N - 1`).
- Gradient of `tricubic` on an axis moved by `Edge` is 0 (the edge value is a constant extension).
- Other languages: Perl, R, MATLAB, Octave, Fortran and COBOL: later tasks.

## Languages that have the functions now

Rust, the C library (`capi/`), C#, Java, Python, Go (`go/ndgrid.go`, `go/scattered.go`; native ports), Ada (`ada/src/ricemath_interp-ndgrid.ads`, `ada/src/ricemath_interp-scattered.ads`; native ports; the result is a record, not an exception), WebAssembly and JavaScript (`wasm/src/grids.rs` calls 17 to 25, `wasm/js/interp.js`; Excel: `excel/src/functions.ts`; the Office add-in, not the XLL). The length helpers are not in JavaScript or Excel; the fit and slopes calls size their own lists. The other languages (Perl, R, MATLAB, Octave, Fortran, COBOL): later rows.
