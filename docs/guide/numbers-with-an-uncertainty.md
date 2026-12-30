# Numbers with an uncertainty

Interpolate a table whose values are not exact: give one standard deviation for each value and get the interpolated value with its standard deviation.

## Start with a plain call

The plain call has no uncertainty and does not change:

```rust
use ricemath_interp::{Extrapolate, Linear};

fn main() -> Result<(), ricemath_interp::Error> {
    let temperature_c = [0.0_f64, 10.0, 20.0];
    let resistance_ohm = [100.0, 103.9, 107.8];
    let std_dev_ohm = [0.1, 0.1, 0.1];
    let plain = Linear::new(&temperature_c, &resistance_ohm, Extrapolate::Error)?.value(15.0)?;
    println!("plain: {plain} ohm");
    let (value, std_dev) = ricemath_interp::uncertain::linear_u(&temperature_c, &resistance_ohm, &std_dev_ohm, 15.0)?;
    println!("uncertain: {value} ohm, std_dev {std_dev} ohm");
    Ok(())
}
```

Output:

```text
plain: 105.85 ohm
uncertain: 105.85 ohm, std_dev 0.07071067811865477 ohm
```

Plain and uncertain calls give the same value. The uncertain call also gives the standard deviation.

## Without uncertainty nothing changes

If you do not need an uncertainty, use `Linear`, `PiecewiseCubic`, `pchip_slopes` and the other plain functions as before. They take no `std_dev` and their results are the same as in earlier releases. A `std_dev` of 0 means an exact number: the call then gives the same value as the plain call, and a standard deviation of 0 when no other input is uncertain.

## Which form this library has

This library has the call with one standard deviation for each input: an array `u_y` (same length as `y`, in the unit of `y`) beside the data. It has no number type that carries an uncertainty.

- **When to use it:** the table values come from measurements or from a calibration, and you want to know how far the interpolated value can be wrong.
- **What `std_dev` means:** one standard deviation of the error of that value, in the unit of the value. About two thirds of repeated measurements fall within one standard deviation of the true value when the errors are normal.
- **Exact numbers:** `std_dev` 0 is an exact number. A negative or non-finite `std_dev` is an error.
- **Functions:** `linear_u`, `cubic_u`, `pchip_u` and `akima_u`; the `_xq` forms also take a standard deviation of the query point; `linear_u_cov` and `cubic_u_cov` take a covariance matrix; `covariance_between_linear` and `covariance_between_cubic` give the covariance of two results.
- **Other languages:** the same functions are in the [C library](../c-api.md), [Go](../go.md), [Python](../python.md), [JavaScript and WebAssembly](../wasm.md), [MATLAB](../matlab.md), [Perl](../perl.md), [Excel](../excel.md) and [Ada](../ada.md). Each page of that language has its own call and its own example.

## Warnings and results that are not available

- A wrong input (a negative `std_dev`, a different length, a query point outside the grid) gives an `Error`, never a wrong number. The error text names the input.
- `pchip_u` and `akima_u` return a third value, `rule_switch`. When it is `true`, the slope rule of the method switches within the range of the uncertainty and the first-order result is not reliable. Sample the table values from their distributions and interpolate each sample.
- Cubic splines need a `work` slice of at least `4 n` values; with too little, you get `BufferTooShort`.

## Inputs that depend on each other

Table values that share an error (the same instrument, the same calibration) are not independent. Give `linear_u_cov` or `cubic_u_cov` the covariance matrix (`n * n`, row-major). The code does not check that it is symmetric or positive semi-definite. The `_u` functions assume independent values.

## The method is first order

The result is a first-order propagation: the interpolation is treated as linear in the table values, with the weights at the query point. For linear and cubic spline interpolation this is exact in the table values (the method is linear in `y`). For PCHIP and Akima it is a local linearization, and `rule_switch` shows when it is poor. For an uncertain query point the slope term is also first order.

## Exact and measured

Exact in the sense of the method: the weights, the value and the `std_dev` of linear and cubic interpolation. Measured against reference calculations: the fixture checks of [the validation report](../validation-report.json), and the 10 % threshold of `rule_switch`, which is a choice of this code. See [the method](../methods/uncertain.md).

## Related

[Values, derivatives and integrals](interpolate-values-derivatives-and-integrals.md), [guide index](index.md).
