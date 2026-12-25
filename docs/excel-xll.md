# Excel XLL

The [main Excel page](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md#functions) explains every function in plain words.
Use this page to build and install the native Windows add-in.

## Status

The native add-in supports **64-bit Excel for Windows only**. It uses double
precision through the [C library](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md). It is not signed and not published.
The XLL is never code-signed (owner decision D55); installation and validation
inside Excel are owner steps.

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

## Build

Run from the repository root with mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target, Wine, clang-tidy and cppcheck installed, alongside
the other prerequisites of the repository gate:

```sh
nice -n 10 tools/gate.sh
```

The gate's four XLL steps build the C static library with
`cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-interp-capi`,
link the add-in and console harness with mingw-w64, run lint, and run the harness
under Wine. The output is **`target/xll/ricemath_interp.xll`**;
`target/xll/harness.exe` is the test host. The gate obtains the Rust native link
libraries using `cargo rustc --print native-static-libs`. It ends with
`GATE GREEN` on success. Check that the XLL steps actually run: missing cross
compiler, target or Wine can cause those steps to print `SKIPPED`.
There is no signing step or certificate placeholder in the build.

## Install and unblock

These are **owner steps**, performed in Windows with 64-bit Excel:

1. Copy `ricemath_interp.xll` to a trusted folder under your control.
2. For a downloaded file, right-click the XLL, select **Properties**, tick
   **Unblock**, and select **Apply**, then **OK**. Do this before adding it to
   Excel. The Unblock checkbox appears only when Windows has marked the file
   as downloaded.
3. In Excel, select **File > Options > Add-ins**. At **Manage**, choose
   **Excel Add-ins**, select **Go**, then **Browse**. Select the unblocked XLL
   and enable its checkbox in the add-in list.
4. Load only one `INTERP` route, then try the formulas in the example below.

The add-in is **never signed** (D55). Windows SmartScreen or Excel may warn
about an unsigned add-in. Confirm the file's origin before enabling it. Local
or organizational policy may prevent unsigned add-ins from loading; unblocking
does not override such a policy. Do not add a signing step to this build.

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
validation inside Excel remains an owner step.

## Lint and tests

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
