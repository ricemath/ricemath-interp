# Excel XLL

The [main Excel page](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md#functions) explains every function in plain words.
Use this page to build and install the native Windows add-in.

## Install

The native add-in supports **64-bit Excel for Windows only**. It uses double
precision through the [C library](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md). It is not signed and not published.
The XLL is never code-signed.

### Build

Run from the repository root with mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target and Wine installed.
Build the C static library with
`cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-interp-capi`,
then link the add-in with mingw-w64. The output is **`target/xll/ricemath_interp.xll`**.
There is no signing step or certificate placeholder in the build.

### Install and unblock

Do these steps by hand on your computer, in Windows with 64-bit Excel:

1. Copy `ricemath_interp.xll` to a trusted folder under your control.
2. For a downloaded file, right-click the XLL, select **Properties**, tick
   **Unblock**, and select **Apply**, then **OK**. Do this before adding it to
   Excel. The Unblock checkbox appears only when Windows has marked the file
   as downloaded.
3. In Excel, select **File > Options > Add-ins**. At **Manage**, choose
   **Excel Add-ins**, select **Go**, then **Browse**. Select the unblocked XLL
   and enable its checkbox in the add-in list.
4. Load only one `INTERP` route, then try the formulas in the example below.

The add-in is **never signed**. Windows SmartScreen or Excel may warn
about an unsigned add-in. Confirm the file's origin before enabling it. Local
or organizational policy may prevent unsigned add-ins from loading; unblocking
does not override such a policy. Do not add a signing step to this build.

## Which route

Use the [Office.js add-in](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) on Excel web, Mac and Windows where its
custom-function runtime is available. The XLL runs in Windows desktop Excel,
needs no web server and avoids the JavaScript/WebAssembly boundary on large
sheets. It is intended to be faster there; no benchmark is claimed here.
Both routes use the same names `INTERP.<ID>`, so load only one at a time.
The XLL currently exposes the functions below; the Office.js route also
has curve evaluation, integration and sorted batch functions.

## Functions

Use `=INTERP.<ID>(...)`. All arguments shown are required, including
`extrapolate`. Numeric ranges flatten row by row; text, blank and Boolean cells
are not numeric input. Results spill **across one row**, including knot slopes.
Leave the spill area empty. These functions do not convert units.

Here `U,V` denote 1-D coordinate and value units; `X,Y,Z` denote 2-D axis and
value units. Counts, indices and enum numbers are dimensionless.

- For 1-D slopes, `x` has `n >= 2` finite, strictly increasing knots (`U`);
  `y` has exactly `n` finite values (`V`). Periodic slopes need `n >= 3`
  and exactly equal first and last values.
- In 2-D, `x,y` are finite, strictly increasing axes (`X,Y`) with at least
  two knots each. `z` contains `nx*ny` finite values (`Z`), with
  `z[i*ny+j]` at `(x[i],y[j])`. An `nx` by `ny` worksheet matrix has this order.
- `p=[px,py]` gives two finite coordinates (`X,Y`). `slopes` contains
  `3*nx*ny` finite numbers: all `zx`, then `zy`, then `zxy`, in row-major order,
  with units `Z/X`, `Z/Y`, `Z/(X*Y)` respectively.
- Counts must be integers in `0..16777216`. A calculated result must contain
  between 1 and 16384 numbers. Work storage is limited to 50331648 numbers;
  the XLL allocates its own temporary input, output and work buffers.

| Excel name | Arguments in formula order (units) | Result (units) | C function |
|---|---|---|---|
| `INTERP.CHECK_GRID` | `name` (text, ignored), `values` (knots, one unit), `count` (minimum count) | `1` on success | `rm_interp_check_grid` |
| `INTERP.CHECK_VALUES` | `name` (text, ignored), `values` (one unit), `count` (exact count) | `1` on success | `rm_interp_check_values` |
| `INTERP.FIND_INTERVAL` | `x` (`U`, at least two valid knots), `t` (`U`, finite) | Zero-based interval index | `rm_interp_find_interval` |
| `INTERP.AKIMA_SLOPES` | `x,y` (`U,V`, 1-D rules) | `n` slopes (`V/U`) | `rm_interp_akima_slopes` |
| `INTERP.MAKIMA_SLOPES` | `x,y` (`U,V`, 1-D rules) | `n` slopes (`V/U`) | `rm_interp_makima_slopes` |
| `INTERP.BILINEAR` | `x,y,z,p,extrapolate` (2-D rules) | `[value,dx,dy]` (`Z,Z/X,Z/Y`) | `rm_interp_bilinear` |
| `INTERP.PCHIP_SLOPES` | `x,y` (`U,V`, 1-D rules) | `n` monotone slopes (`V/U`) | `rm_interp_pchip_slopes` |
| `INTERP.PERIODIC_SPLINE_SLOPES` | `x,y` (`U,V`, periodic rules) | `n` slopes (`V/U`) | `rm_interp_periodic_spline_slopes` |
| `INTERP.CUBIC_SPLINE_SLOPES` | `x,y,end`; `end=[kind,left,right]` (codes and units below) | `n` slopes (`V/U`) | `rm_interp_cubic_spline_slopes` |
| `INTERP.BICUBIC_SLOPES` | `x,y,z` (2-D rules) | Three derivative blocks, `3*nx*ny` entries (units above) | `rm_interp_bicubic_slopes` |
| `INTERP.BICUBIC` | `x,y,z,slopes,p,extrapolate` (2-D rules) | `[value,dx,dy]` (`Z,Z/X,Z/Y`) | `rm_interp_bicubic` |
| `INTERP.LINEAR_VALUES_SORTED` | `x,y,t,extrapolate` (`U,V,U`, `t` finite and sorted up, `extrapolate` 0 or 1) | One row of `m` values (`V`), one for each point of `t` | `rm_interp_linear_values_sorted` |
| `INTERP.CUBIC_VALUES_SORTED` | `x,y,d,t,extrapolate` (`U,V,V/U,U`, `d` one slope for each knot) | One row of `m` values (`V`), one for each point of `t` | `rm_interp_cubic_values_sorted` |
| `INTERP.FLOATER_HORMANN_WEIGHTS` | `x,d` (`U`, 1-D knots; `d` integer `0..n-1`) | `n` weights (no unit) | `rm_interp_floater_hormann_weights` |
| `INTERP.BARYCENTRIC_RATIONAL_EVAL` | `x,y,w,t,extrapolate` (`U,V`, weights from `FLOATER_HORMANN_WEIGHTS`, `t` in `U`) | Value (`V`) | `rm_interp_barycentric_rational_eval` |
| `INTERP.BARYCENTRIC_RATIONAL_DERIVATIVE` | `x,y,w,t,extrapolate` (`U,V`, weights as above) | First derivative (`V/U`) | `rm_interp_barycentric_rational_derivative` |
| `INTERP.FLOATER_HORMANN` | `x,y,d,t,extrapolate` (`U,V`; `d` integer `0..n-1`, 3 is a good start) | Value (`V`) | `rm_interp_floater_hormann` |
| `INTERP.BSPLINE_BASIS` | Basis values (no unit), k+1 numbers; t knots, k degree, x point (same unit as t). | `rm_interp_bspline_basis` |
| `INTERP.BSPLINE_BASIS_DERIVS` | Rows of derivatives of the basis, row by row ((order+1)*(k+1) numbers); args t,k,x,order. | `rm_interp_bspline_basis_derivs` |
| `INTERP.BSPLINE_VALUE` | Spline value in c units; args t knots, c coefficients, k degree, x. | `rm_interp_bspline_value` |
| `INTERP.BSPLINE_DERIVATIVE` | Derivative in c/x units; args t,c,k,x,order,extrapolate (0 error, 1 end piece). | `rm_interp_bspline_derivative` |
| `INTERP.BSPLINE_INTEGRAL` | Integral in c*x units; args t,c,k,a,b. | `rm_interp_bspline_integral` |
| `INTERP.BSPLINE_INSERT_KNOT` | New knots, then new coefficients; args t,c,k,x. | `rm_interp_bspline_insert_knot` |
| `INTERP.BSPLINE_INTERPOLATE_KNOTS` | Coefficients in y units for given knots; args t,x,y,k. | `rm_interp_bspline_interpolate_knots` |
| `INTERP.BSPLINE_INTERPOLATE` | Knots, then coefficients, of the interpolating spline (not-a-knot); args x,y,k. | `rm_interp_bspline_interpolate` |
| `INTERP.BSPLINE_INTERPOLATE_END` | Knots, then coefficients; args x,y,k,end (0 not-a-knot, 1 natural, 2 clamped),left,right (end derivatives, used for end 2). | `rm_interp_bspline_interpolate_end` |
| `INTERP.BSPLINE_LEAST_SQUARES` | Coefficients in y units of the least-squares spline; args t,x,y,k. | `rm_interp_bspline_least_squares` |
| `INTERP.SMOOTHING_SPLINE_LAMBDA` | Fit, slopes, then lambda, edf, sse; args x,y,w (one cell: unit weights),lambda. | `rm_interp_smoothing_spline_lambda` |
| `INTERP.SMOOTHING_SPLINE_SSE` | Fit, slopes, then lambda, edf, sse; args x,y,w (one cell: unit weights),target squared error. | `rm_interp_smoothing_spline_sse` |
| `INTERP.SMOOTHING_SPLINE_GCV` | Fit, slopes, then lambda, edf, sse; lambda by cross-validation; args x,y,w (one cell: unit weights),ignored. | `rm_interp_smoothing_spline_gcv` |
| `INTERP.AAA_FIT` | Support points, values and weights of a rational fit; args z,f,tolerance,max_degree (1 to 60). | `rm_interp_aaa_fit` |
| `INTERP.AAA_EVAL` | Value of the AAA fit at x; args fit (from AAA_FIT),x. | `rm_interp_aaa_eval` |
| `INTERP.FD_WEIGHTS` | Finite-difference weights (1/x^order); args x0,nodes,order. | `rm_interp_fd_weights` |
| `INTERP.FD_WEIGHTS_ALL_ORDERS` | Weight table, row by row, orders 0 to max_order; args x0,nodes,max_order. | `rm_interp_fd_weights_all_orders` |
| `INTERP.FD_STENCIL_UNIFORM` | Stencil weights on spacing 1; args derivative order,accuracy order,kind (0 central, 1 forward, 2 backward). | `rm_interp_fd_stencil_uniform` |
| `INTERP.DERIVATIVE_SAMPLED` | Derivative at each sample in y/x^order units; args x,y,order,points. | `rm_interp_derivative_sampled` |
| `INTERP.DERIVATIVE_AT` | Derivative at xq in y/x^order units; args x,y,xq,order,points. | `rm_interp_derivative_at` |
| `INTERP.DERIVATIVE_SAMPLED_U` | Derivatives, then standard deviations; args x,y,u_y,order,points. | `rm_interp_derivative_sampled_u` |
| `INTERP.DERIVATIVE_AT_U` | Value, std_dev of the derivative; args x,y,u_y,xq,order,points. | `rm_interp_derivative_at_u` |
| `INTERP.NOISE_GAIN` | Noise gain sqrt(sum w^2) of a weight table (no unit). | `rm_interp_noise_gain` |
| `INTERP.INFLUENCE_WEIGHTS_LINEAR` | Weights (no unit) of the table values for linear interpolation; args x,xq. | `rm_interp_influence_weights_linear` |
| `INTERP.INFLUENCE_WEIGHTS_CUBIC` | Weights (no unit) of the table values for the cubic spline; args x,end=[kind,left,right],xq. | `rm_interp_influence_weights_cubic` |
| `INTERP.LINEAR_U` | Value, std_dev; args x,y,u_y (standard deviation of each y),xq. | `rm_interp_linear_u` |
| `INTERP.LINEAR_U_COV` | Value, std_dev; args x,y,cov (n*n, row-major),xq. | `rm_interp_linear_u_cov` |
| `INTERP.LINEAR_U_XQ` | Value, std_dev; args x,y,u_y,xq,u_xq (standard deviation of xq). | `rm_interp_linear_u_xq` |
| `INTERP.COVARIANCE_BETWEEN_LINEAR` | Covariance in y units squared; args x,u_y,xq1,xq2. | `rm_interp_covariance_between_linear` |
| `INTERP.CUBIC_U` | Value, std_dev; args x,y,u_y,end=[kind,left,right],xq. | `rm_interp_cubic_u` |
| `INTERP.CUBIC_U_COV` | Value, std_dev; args x,y,cov (n*n, row-major),end,xq. | `rm_interp_cubic_u_cov` |
| `INTERP.CUBIC_U_XQ` | Value, std_dev; args x,y,u_y,end,xq,u_xq. | `rm_interp_cubic_u_xq` |
| `INTERP.COVARIANCE_BETWEEN_CUBIC` | Covariance in y units squared; args x,u_y,end,xq1,xq2. | `rm_interp_covariance_between_cubic` |
| `INTERP.PCHIP_U` | Value, std_dev, note (1 when the slope rule switches); args x,y,u_y,xq. | `rm_interp_pchip_u` |
| `INTERP.PCHIP_U_XQ` | Value, std_dev, note (1 when the slope rule switches); args x,y,u_y,xq,u_xq. | `rm_interp_pchip_u_xq` |
| `INTERP.AKIMA_U` | Value, std_dev, note (1 when the slope rule switches); args x,y,u_y,xq. | `rm_interp_akima_u` |
| `INTERP.AKIMA_U_XQ` | Value, std_dev, note (1 when the slope rule switches); args x,y,u_y,xq,u_xq. | `rm_interp_akima_u_xq` |
| `INTERP.LINEAR_EVAL` | Value, slope in y, y/x units; args x,y,t,extrapolate (0 or 1). | `rm_interp_linear_eval` |
| `INTERP.CUBIC_EVAL` | Value, first, second derivative; args x,y,d (slopes),t,extrapolate (0 or 1). | `rm_interp_cubic_eval` |
| `INTERP.LINEAR_INTEGRAL` | Integral in y*x units; args x,y,a,b,extrapolate (0 or 1). | `rm_interp_linear_integral` |
| `INTERP.CUBIC_INTEGRAL` | Integral in y*x units; args x,y,d (slopes),a,b,extrapolate (0 or 1). | `rm_interp_cubic_integral` |
| `INTERP.LINEAR_ND` | Value in z units; args axes (all axes in one range),lens (length of each axis),z (row-major),p,outside (0 error, 1 edge, 2 extend). | `rm_interp_linear_nd` |
| `INTERP.LINEAR_ND_GRAD` | Value, then the partial derivatives; args as LINEAR_ND. | `rm_interp_linear_nd_grad` |
| `INTERP.NEAREST_ND` | Value of the nearest knot; args as LINEAR_ND. | `rm_interp_nearest_nd` |
| `INTERP.LINEAR3` | Value, dx, dy, dw; args x,y,w,z,p=[px,py,pw],outside (0 to 2). | `rm_interp_linear3` |
| `INTERP.TRICUBIC_SLOPES` | Slopes of a 3-axis grid for TRICUBIC; args x,y,w,z. | `rm_interp_tricubic_slopes` |
| `INTERP.TRICUBIC` | Value, dx, dy, dw; args x,y,w,z,slopes,p,outside (0 to 2). | `rm_interp_tricubic` |
| `INTERP.RBF_FIT` | Coefficients, then the condition estimate; args kernel (0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric),dim (1 to 3),pts (point by point),y,shape,smoothing. | `rm_interp_rbf_fit` |
| `INTERP.RBF_VALUE` | Value in y units; args kernel,dim,pts,coef (from RBF_FIT without the last cell),shape,p. | `rm_interp_rbf_value` |
| `INTERP.IDW_VALUE` | Inverse-distance value in y units; args dim,pts,y,power (1 or more),p. | `rm_interp_idw_value` |

Array functions. These 50 functions take every argument as a range or a number (a number is a range of one cell).
Each returns a number, or a row of numbers that spills to the right. In the next rows, the second column names the
result first and then the arguments in formula order. A function with a standard deviation for each input has the
ending `_U` in its C name (`LINEAR_U`, `CUBIC_U`, `PCHIP_U`, `AKIMA_U`, `DERIVATIVE_AT_U` and the forms `_COV`,
`_XQ`): its result is value, std_dev and, for PCHIP and AKIMA, a note (1 when the slope rule switches).
An `end` argument is a range of 3 cells `[kind, left, right]` as in `CUBIC_SPLINE_SLOPES`. Any invalid input,
wrong length or bad count gives `#NUM!`, as for the other functions. A function that needs a callback is not offered.
The C functions `*_work_len`, `*_len`, `status_name`, `error_kind`, `error_kind_name` and `version` are not worksheet
functions: the add-in makes its own work space and Excel shows errors as `#NUM!`.


Example: `=INTERP.LINEAR_VALUES_SORTED({0,1,2},{12,14,18},{0.5,1.5},0)` gives the row `13, 16`.
`=INTERP.CUBIC_VALUES_SORTED({0,1,2},{12,14,18},{1,3,5},{0.5,1.5},0)` gives the row `12.75, 15.75`.
An unsorted `t`, a point outside the knots with `extrapolate` 0, a wrong length or an `extrapolate` other than 0 or 1
gives `#NUM!`. The row can have at most 16384 cells.

The rational functions give a smooth curve through the points with no pole, for any spacing of the points.
Make the weights once with `FLOATER_HORMANN_WEIGHTS`, then call `BARYCENTRIC_RATIONAL_EVAL` or `BARYCENTRIC_RATIONAL_DERIVATIVE` for each point `t`; `FLOATER_HORMANN` does both in one call.
`x` is strictly increasing, and `x`, `y` and `w` have the same length. Example: `=INTERP.FLOATER_HORMANN({0,1,2,3,4},{0,1,4,9,16},4,2.5,0)` gives `6.25`.
A point outside the knots with `extrapolate` 0, a `d` above `n-1`, a wrong length or an `extrapolate` other than 0 or 1 gives `#NUM!`.
The tests are in `excel-xll/tests/harness.c`. The single-precision C functions are not offered: Excel works in double.

`FIND_INTERVAL` validates its grid. An interior knot belongs to the piece on
its right; outside points select the first or last piece.

| Enum argument | Number | Meaning |
|---|---|---|
| `extrapolate` | 0 | Reject points outside either axis |
| `extrapolate` | 1 | Extend the end polynomial pieces |
| `end` kind | 0 | Not-a-knot; `left,right` ignored |
| `end` kind | 1 | Natural; `left,right` ignored |
| `end` kind | 2 | Clamped; finite `left,right` are endpoint slopes (`V/U`) |
| `end` kind | 3 | Given second derivatives; finite `left,right` in `V/U²` |

Other enum numbers, including fractional numbers, are invalid. Periodic slopes
do not wrap queries. Use `BICUBIC_SLOPES` output as the `slopes` input of `BICUBIC`.

Not offered in Excel: the B-spline and smoothing-spline functions. They return several arrays and need work buffers, and a worksheet function returns one range. Use the C, Python or R library for them.

## Errors

| Worksheet error | Meaning |
|---|---|
| `#NUM!` | C error kinds 1 through 8: too few points, grid order, nonfinite input, wrong length, short buffer, invalid input, outside grid or nonfinite result |
| `#VALUE!` | Other kinds: null pointer, caught panic or unknown error, including allocation failure |

Malformed ranges, mismatched lengths and invalid selector/count values produce
`#NUM!`. The XLL exposes the worksheet error code only; `name` in the two check
functions is ignored, and the detailed C error struct is not returned.

## The declarations

[The interface header](https://github.com/ricemath/ricemath-interp/blob/main/excel-xll/src/xll_abi.h) contains our own declarations
of the public Excel C API interface. No Microsoft SDK file is in the tree or
fetched by the build. The declarations are project text under **MIT OR Apache-2.0**,
the same licence as the rest of this repository; they do not carry an SDK licence.
The header records its reference as “Excel C API public interface”,
`read: none`, `locator: missing`; no source-text citation or layout certification
is claimed. Its compile-time size checks pin the supported layout:
UTF-16 characters are 2 bytes, `XLOPER12` is 32 bytes and `xltype` is at byte 24.
The harness checks registrations and exported calls without loading Excel;
you can check it inside Excel by hand.

## Example

The harness prints three results from different modules (Akima, PCHIP and
bilinear) and one `#NUM!` case caused by duplicate knots. Each line contains an
Excel formula followed by its result. Numbers use 12 significant digits
(`%.12g`, omitting trailing zeroes); commas separate the horizontal spill cells.
Excel locale settings can require different formula separators.

<!-- expected output of the XLL harness example -->
```text
=INTERP.AKIMA_SLOPES({0,1,2},{0,1,4}) | 0, 2, 4
=INTERP.PCHIP_SLOPES({0,1,2},{0,1,4}) | 0, 1.5, 4
=INTERP.BILINEAR({0,1},{0,1},{0,2;1,3},{0.25,0.5},0) | 1.25, 1, 2
=INTERP.PCHIP_SLOPES({0,0,2},{0,1,4}) | #NUM!
```

## Technical notes

### Build checks

The gate builds the XLL as part of its four XLL steps: it builds the C static
library, links the add-in and console harness with mingw-w64, runs lint, and runs the harness
under Wine. Clang-tidy and cppcheck must be installed, alongside
the other prerequisites of the repository gate:

```sh
nice -n 10 tools/gate.sh
```

`target/xll/harness.exe` is the test host. The gate obtains the Rust native link
libraries using `cargo rustc --print native-static-libs`. It ends with
`GATE GREEN` on success. Check that the XLL steps actually run: missing cross
compiler, target or Wine can cause those steps to print `SKIPPED`.

### Lint and tests

The gate compiles both the XLL and harness as C11 with `-O2`, `-static-libgcc`
and these GCC diagnostic flags:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

clang-tidy uses `excel-xll/.clang-tidy`, with warnings as errors and a Windows
cross target. cppcheck uses `--platform=win64`, C11, warning/style/performance/
portability checks and `--error-exitcode=1`. Lint exception syntax is
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`;
exceptions must also satisfy the repository's recorded lint baseline.

The gate generates the fixture trace from the existing oracle fixtures and
replays the supported UDFs against the C results with equal bits. The console
host checks all registrations, argument shapes, invalid inputs and export names.
`excel-xll/tests/docs.c`, included in the harness, checks that every registered
Excel id appears once in the function table and compares the example below
with exported UDF results. It reports the first differing line with its line
number, document text and XLL result. Removing the guide fails the check.

The Wine prefix is local to **`target/xll/wine`**. The gate uses
`WINEDEBUG=-all` and **`WINEDLLOVERRIDES="mscoree,mshtml="`** to disable the
.NET and HTML engine DLLs. To rerun the built harness from the repository root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_interp.xll target/xll/fixture_results.tsv tests/fixtures
```
