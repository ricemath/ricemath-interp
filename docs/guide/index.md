# Interpolation how-to guides

Choose linear, cubic spline, monotone PCHIP, Akima, makima, bilinear or bicubic interpolation to compute values and derivatives in consistent units; one-dimensional curves also provide definite integrals.

## What you can compute

These task groups follow the [README](../../README.md).

- [Interpolate values, derivatives and integrals in one dimension](interpolate-values-derivatives-and-integrals.md): Compute values, first derivatives and definite integrals with linear or cubic Hermite curves, plus cubic second derivatives.
- [Fit cubic splines with end conditions](fit-cubic-splines-with-end-conditions.md): Compute knot slopes for not-a-knot, natural, clamped, given second-derivative or periodic ends.
- [Interpolate monotone data with PCHIP](interpolate-monotone-data-with-pchip.md): Use the Fritsch–Carlson and Fritsch–Butland slope rules for monotone piecewise cubic Hermite interpolation.
- [Interpolate with Akima and makima](interpolate-with-akima-and-makima.md): Compute local slopes with Akima's method or Moler's modified Akima weights.
- [Evaluate interpolation at sorted points](evaluate-interpolation-at-sorted-points.md): Evaluate linear or cubic values for a nondecreasing batch of queries, including repeats.
- [Interpolate a rectilinear grid](interpolate-a-rectilinear-grid.md): Compute bilinear or tensor-product bicubic values and first partial derivatives on two-dimensional grids.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Give a standard deviation for each table value and get the interpolated value with its standard deviation.

## Which function do I need?

| Question or search term | Public API | Guide |
|---|---|---|
| How do I look up a value between samples? Linear interpolation? | `Linear::new`, `value`, `eval` | [Values, derivatives and integrals](interpolate-values-derivatives-and-integrals.md) |
| I already have knot derivatives. How do I use cubic Hermite interpolation? | `PiecewiseCubic::new` | [Values, derivatives and integrals](interpolate-values-derivatives-and-integrals.md) |
| How do I get a gradient, slope, second derivative or area under a curve? | `derivative`, cubic `second_derivative`, `integral` | [Values, derivatives and integrals](interpolate-values-derivatives-and-integrals.md) |
| How do I fit a natural, not-a-knot or clamped cubic spline, or prescribe end curvature? | `cubic_spline_slopes`, `EndCondition` | [Cubic spline end conditions](fit-cubic-splines-with-end-conditions.md) |
| How do I join periodic spline ends? | `periodic_spline_slopes` | [Cubic spline end conditions](fit-cubic-splines-with-end-conditions.md) |
| How do I preserve monotonicity or a plateau? PCHIP, Fritsch–Carlson, Fritsch–Butland? | `pchip_slopes` | [Monotone PCHIP](interpolate-monotone-data-with-pchip.md) |
| How do I use local Akima interpolation or modified Akima (makima)? | `akima_slopes`, `makima_slopes` | [Akima and makima](interpolate-with-akima-and-makima.md) |
| How do I evaluate many sorted points, a batch, or repeated coordinates? | `linear_values_sorted`, `cubic_values_sorted` | [Sorted queries](evaluate-interpolation-at-sorted-points.md) |
| How do I interpolate a 2-D lookup table or rectilinear grid and get partial derivatives? | `bilinear` | [Rectilinear grids](interpolate-a-rectilinear-grid.md) |
| How do I use a smooth tensor-product bicubic spline surface? | `bicubic_slopes`, `bicubic` | [Rectilinear grids](interpolate-a-rectilinear-grid.md) |
| How do I get the uncertainty of an interpolated value? std_dev, error bars, covariance? | `linear_u`, `cubic_u`, `pchip_u`, `akima_u` | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |
| How do I extrapolate outside the table? | `Extrapolate::Error`, `Extrapolate::EndPiece` | [Curve rules](interpolate-values-derivatives-and-integrals.md), [grid rules](interpolate-a-rectilinear-grid.md) |

Queries for periodic splines do not wrap automatically. Extrapolation extends an end polynomial when enabled. Use consistent units: coordinate U and value V in one dimension; axes X, Y and value Z in two dimensions. The API does not convert units.

## Other languages

- [C library](../c-api.md): Call the interpolation routines through the C ABI.
- [JavaScript and WebAssembly](../wasm.md): Call the WebAssembly module through the JavaScript wrapper.

## Check inputs and validation

See the [README function index and error rules](../../README.md), [specifications](../../spec/), [design and tolerance rules](../../PLAN.md), and [validation report](../validation-report.json). Report ratios describe the fixture measurements, not a uniform relative-error guarantee. The [release scope](../../PLAN.md) lists later work such as scattered-data interpolation, smoothing splines and grids above two dimensions.
