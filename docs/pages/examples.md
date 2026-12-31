# Worked examples

These examples show how interpolation can answer common measurement questions.

## Estimate travel distance between readings

A vehicle travels 0 m at 0 s and 2 m at 1 s. Estimate its distance and speed after 0.5 s.

Rust:

```rust
use ricemath_interp::{Extrapolate, Linear};
let time_s = [0.0_f64, 1.0, 2.0];
let distance_m = [0.0, 2.0, 4.0];
let line = Linear::new(&time_s, &distance_m, Extrapolate::Error)?;
let [distance, speed] = line.eval(0.5)?;
println!("{distance} m, {speed} m/s");
```

Python:

```python
import pyrmathinterp as rm
print(rm.linear_eval([0.0, 1.0, 2.0], [0.0, 2.0, 4.0], 0.5))
```

Printed result: `[1.0, 2.0]` (Python returns the same value and slope).

The vehicle is 1 m from the start and is traveling at 2 m/s.

## Keep a flat reading flat

A level measurement rises from 0 m to 1 m, stays at 1 m, then rises to 2 m over equal 1 s steps. PCHIP keeps the interpolated value level across the flat interval.

Rust:

```rust
use ricemath_interp::{Extrapolate, PiecewiseCubic, pchip_slopes};
let time_s = [0.0_f64, 1.0, 2.0, 3.0];
let height_m = [0.0, 1.0, 1.0, 2.0];
let mut slopes = [0.0; 4];
pchip_slopes(&time_s, &height_m, &mut slopes)?;
let curve = PiecewiseCubic::new(&time_s, &height_m, &slopes, Extrapolate::Error)?;
println!("{} m", curve.value(1.5)?);
```

Python:

```python
import pyrmathinterp as rm
x = [0.0, 1.0, 2.0, 3.0]
y = [0.0, 1.0, 1.0, 2.0]
d = rm.pchip_slopes(x, y)
print(f"{rm.cubic_eval(x, y, d, 1.5)[0]} m")
```

Printed result: `1 m`.

The estimated height stays at the measured plateau.

## Read a value on a measured surface

A rectangular surface has grid coordinates x = 0 m and 1 m, and y = 0 m, 1 m and 2 m. Its heights are 0, 1, 2 m on the first row and 1, 2, 3 m on the second row.

Rust:

```rust
use ricemath_interp::{Extrapolate, bilinear};
let x_m = [0.0_f64, 1.0];
let y_m = [0.0, 1.0, 2.0];
let height_m = [0.0, 1.0, 2.0, 1.0, 2.0, 3.0];
let point = bilinear(&x_m, &y_m, &height_m, [0.5, 0.5], Extrapolate::Error)?;
println!("{} m", point[0]);
```

Python:

```python
import pyrmathinterp as rm
x = [0.0, 1.0]
y = [0.0, 1.0, 2.0]
z = [0.0, 1.0, 2.0, 1.0, 2.0, 3.0]
print(f"{rm.bilinear(x, y, z, [0.5, 0.5]).value} m")
```

Printed result: `1.5 m`.

The estimated height halfway between the four surrounding readings is 1.5 m.
