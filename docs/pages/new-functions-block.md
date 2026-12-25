## Grids in 3 and more dimensions

These functions are in the module `ricemath_interp::ndgrid`. A table has 1 to 8 axes; each axis is a list of at least 2 increasing knots. The values `z` are stored with the last axis changing fastest: for axes of 2, 3 and 2 knots the value at knot `(i, j, k)` is `z[(i * 3 + j) * 2 + k]`. A point outside the grid is handled by `Outside`: `Error` (the default) gives an error, `Edge` uses the nearest edge value, and `Extend` continues the end cell. You can use these functions in Rust, Go and Ada (package `Ndgrid`). The Excel add-in and WebAssembly do not have them yet.

#### linear_nd

**In plain words:** Gives the value between the knots of a table with 1 to 8 axes, by straight-line steps along each axis.

**Inputs:**
- `axes`: the knots of each axis; any unit.
- `z`: the values, last axis fastest.
- `p`: the point, one coordinate for each axis.
- `outside`: `Outside::Error` for the plain call; `Edge` or `Extend` as options.

**Result:** The value at `p`, in the unit of `z`.

**It fails when:** an axis is not increasing, a slice has the wrong length, `p` is not finite, or `p` is outside the grid with `Outside::Error`.

**Example:**

```rust
use ricemath_interp::ndgrid::{Outside, linear_nd};
let x = [0.0_f64, 1.0];
let y = [0.0, 2.0];
let w = [0.0, 4.0];
let z = [1.0, 13.0, 5.0, 17.0, 2.0, 14.0, 6.0, 18.0];
let v = linear_nd(&[&x, &y, &w], &z, &[0.5, 1.0, 2.0], Outside::Error)?;
assert_eq!(v, 9.5);
# Ok::<(), ricemath_interp::Error>(())
```

#### linear_nd_grad

**In plain words:** Gives the same value as linear_nd and also the slope along each axis.

**Inputs:** The inputs of linear_nd, and `grad`: an output slice with one place for each axis.

**Result:** The value; `grad` holds the slopes, in the unit of `z` per unit of the axis. With `Outside::Edge` the slope of a moved axis is 0.

**It fails when:** linear_nd fails, or `grad` has the wrong length.

**Example:**

```rust
use ricemath_interp::ndgrid::{Outside, linear_nd_grad};
let x = [0.0_f64, 1.0];
let y = [0.0, 2.0];
let z = [1.0, 5.0, 2.0, 6.0];
let mut grad = [0.0; 2];
let v = linear_nd_grad(&[&x, &y], &z, &[0.5, 1.0], Outside::Error, &mut grad)?;
assert_eq!((v, grad), (3.5, [1.0, 2.0]));
# Ok::<(), ricemath_interp::Error>(())
```

#### linear3

**In plain words:** Gives the value and the three slopes for a table with 3 axes, in one array.

**Inputs:** `x`, `y`, `w`: the three axes; `z`: the values; `p`: the point `[x, y, w]`; `outside`.

**Result:** `[value, d/dx, d/dy, d/dw]`.

**It fails when:** linear_nd_grad fails.

**Example:**

```rust
use ricemath_interp::ndgrid::{Outside, linear3};
let a = [0.0_f64, 1.0];
let z = [0.0, 3.0, 2.0, 5.0, 1.0, 4.0, 3.0, 6.0];
let r = linear3(&a, &a, &a, &z, [0.5, 0.5, 0.5], Outside::Error)?;
assert_eq!(r, [3.0, 1.0, 2.0, 3.0]);
# Ok::<(), ricemath_interp::Error>(())
```

#### nearest_nd

**In plain words:** Gives the value at the knot that is nearest to your point; use it for codes and classes that must not be mixed.

**Inputs:** The inputs of linear_nd.

**Result:** A value of `z`. At the middle of two knots the lower knot is taken.

**It fails when:** linear_nd fails.

**Example:**

```rust
use ricemath_interp::ndgrid::{Outside, nearest_nd};
let x = [0.0_f64, 1.0, 4.0];
let y = [0.0, 1.0];
let z = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
assert_eq!(nearest_nd(&[&x, &y], &z, &[3.0, 0.2], Outside::Error)?, 5.0);
# Ok::<(), ricemath_interp::Error>(())
```

#### tricubic_slopes

**In plain words:** Works out the slopes that tricubic needs for a smooth curve through a table with 3 axes. Call it once for a table.

**Inputs:** `x`, `y`, `w`: the axes; `z`: the values; `work`: 3 times the longest axis; `slopes`: output, `tricubic_slopes_len(nx, ny, nw)` (7 times the number of values) in 7 blocks.

**Result:** Nothing (`Ok`); `slopes` is filled.

**It fails when:** an axis is not increasing, a slice has the wrong length, or a slope is not finite.

**Example:**

```rust
use ricemath_interp::ndgrid::{tricubic_slopes, tricubic_slopes_len};
let a = [0.0_f64, 1.0];
let z = [0.0, 3.0, 2.0, 5.0, 1.0, 4.0, 3.0, 6.0];
let mut slopes = [0.0; 56];
assert_eq!(tricubic_slopes_len(2, 2, 2), 56);
tricubic_slopes(&a, &a, &a, &z, &mut [0.0; 6], &mut slopes)?;
# Ok::<(), ricemath_interp::Error>(())
```

#### tricubic

**In plain words:** Gives a smooth value and the three slopes between the knots of a table with 3 axes.

**Inputs:** The axes and `z` of tricubic_slopes, the `slopes` it made, the point `p` and `outside`.

**Result:** `[value, d/dx, d/dy, d/dw]`. A function that is a cubic in each variable is given back within rounding when each axis has 4 or more knots.

**It fails when:** tricubic_slopes fails, `slopes` has the wrong length, or `p` is outside the grid with `Outside::Error`.

**Example:**

```rust
use ricemath_interp::ndgrid::{Outside, tricubic, tricubic_slopes};
let a = [0.0_f64, 1.0, 2.0, 3.0];
let z: Vec<f64> = (0..64).map(|i| (i / 16) as f64 + 2.0 * ((i / 4) % 4) as f64).collect();
let mut slopes = [0.0; 448];
tricubic_slopes(&a, &a, &a, &z, &mut [0.0; 12], &mut slopes)?;
let r = tricubic(&a, &a, &a, &z, &slopes, [1.5, 0.5, 2.5], Outside::Error)?;
assert!((r[0] - 2.5).abs() < 1e-12 && (r[2] - 2.0).abs() < 1e-12);
# Ok::<(), ricemath_interp::Error>(())
```

## Scattered points

These functions are in the module `ricemath_interp::scattered`. Your points do not lie on a grid. `pts` holds the points one after the other (`pts[i * dim + k]`), with `dim` 1, 2 or 3, and `y` holds one value for each point. Two equal points give an error with both indices. You can use these functions in Rust, Go and Ada (package `Scattered`). The Excel add-in and WebAssembly do not have them yet.

#### rbf_fit

**In plain words:** Fits a smooth surface through scattered points. Call it once, then use rbf_value for each point you ask about.

**Inputs:**
- `kernel`: `ThinPlate` for the plain call; `Cubic`, `Gaussian` or `Multiquadric` as options.
- `dim`, `pts`, `y`: the points and values.
- `shape`: 1 divided by a length; used by `Gaussian` and `Multiquadric` only, above 0.
- `smoothing`: 0 for a surface through every point; a larger value smooths.
- `work`: `rbf_work_len(kernel, dim, n)` values; `coef`: output, `rbf_coef_len(kernel, dim, n)` values.

**Result:** An estimate of the condition number. A very large value means the answer is not safe.

**It fails when:** the data are wrong, two points are equal, or the system is too badly conditioned (then no result is given, never a wrong one). About 1000 points is the sensible largest size.

**Example:**

```rust
use ricemath_interp::scattered::{Kernel, rbf_coef_len, rbf_fit, rbf_value, rbf_work_len};
let pts = [0.0_f64, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0];
let y = [1.0, 3.0, 4.0, 6.0];
let mut work = vec![0.0; rbf_work_len(Kernel::ThinPlate, 2, 4)];
let mut coef = vec![0.0; rbf_coef_len(Kernel::ThinPlate, 2, 4)];
rbf_fit(Kernel::ThinPlate, 2, &pts, &y, 1.0, 0.0, &mut work, &mut coef)?;
let v = rbf_value(Kernel::ThinPlate, 2, &pts, &coef, 1.0, &[0.5, 0.5])?;
assert!((v - 3.5).abs() < 1e-12);
# Ok::<(), ricemath_interp::Error>(())
```

#### rbf_value

**In plain words:** Gives the value of the surface made by rbf_fit at one point.

**Inputs:** `kernel`, `dim`, `pts` and `shape` as in rbf_fit; `coef`: the output of rbf_fit; `p`: the point, `dim` coordinates.

**Result:** The value, in the unit of `y`. Far outside your points the surface can be far from the truth.

**It fails when:** a slice has the wrong length or `p` is not finite.

**Example:**

```rust
use ricemath_interp::scattered::{Kernel, rbf_fit, rbf_value};
let pts = [0.0_f64, 1.0, 2.0, 3.0];
let y = [0.0, 1.0, 4.0, 9.0];
let mut work = [0.0; 36];
let mut coef = [0.0; 6];
rbf_fit(Kernel::Cubic, 1, &pts, &y, 1.0, 0.0, &mut work, &mut coef)?;
let v = rbf_value(Kernel::Cubic, 1, &pts, &coef, 1.0, &[2.0])?;
assert!((v - 4.0).abs() < 1e-12);
# Ok::<(), ricemath_interp::Error>(())
```

#### idw_value

**In plain words:** Gives a weighted average of your values, where near points count more; the result never goes outside the range of your values.

**Inputs:** `dim`, `pts`, `y`; `power`: a whole number of 1 or more (2 is usual); `p`: the point.

**Result:** The value at `p`; at a data point it is that value exactly.

**It fails when:** the data are wrong, `power` is 0, or `p` has the wrong length or is not finite.

**Example:**

```rust
use ricemath_interp::scattered::idw_value;
let pts = [0.0_f64, 1.0];
let y = [10.0, 20.0];
assert_eq!(idw_value(1, &pts, &y, 2, &[0.5])?, 15.0);
assert_eq!(idw_value(1, &pts, &y, 2, &[1.0])?, 20.0);
# Ok::<(), ricemath_interp::Error>(())
```

