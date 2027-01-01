# interp, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-interp/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-interp/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-interp/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-interp/blob/main/vb/README.md)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

The Java package is `com.ricemath.interp`. It calls the C library `ricemath_interp_capi` with the Foreign Function and Memory API of Java 22 and newer. It has no JNI code and needs no other package.

## Install

Use Java 22 or newer. Install with Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-interp</artifactId>
  <version>0.1.2</version>
</dependency>
```

Or with Gradle (Kotlin DSL):

```kotlin
repositories { mavenCentral() }
dependencies { implementation("com.ricemath:ricemath-interp:0.1.2") }
```

If the registry does not have this version, build it from the source. You need a Rust toolchain:

```text
git clone https://github.com/ricemath/ricemath-interp
cd ricemath-interp
cargo build --release -p ricemath-interp-capi
javac --release 22 -d out $(find java/src/main/java -name '*.java')
jar --create --file ricemath-interp.jar -C out .
```

Run your program with the jar, the library file and the native access switch. The system property `ricemath.interp.lib` names the C library file:

```text
java --enable-native-access=ALL-UNNAMED \
     -Dricemath.interp.lib=target/release/libricemath_interp_capi.so \
     -cp ricemath-interp.jar:. YourProgram
```

The released jar bundles Linux (glibc) x86_64 and aarch64, macOS x86_64 and aarch64,
and Windows x86_64. Windows aarch64 is not included. No C library installation is needed
on these platforms. Start Java with `--enable-native-access=ALL-UNNAMED`.
The loader extracts the platform library into a private temporary directory for the
process, then unloads it and removes the files at JVM shutdown.

The package looks for the library in this order:

1. the file named by the system property `ricemath.interp.lib`;
2. the file named by the environment variable `RICEMATH_INTERP_LIB`;
3. a library packed in the jar, under `native/<os>-<arch>/<file>` (for example `native/linux-x86_64/libricemath_interp_capi.so`);
4. the system library path (the file `libricemath_interp_capi.so` on Linux, `libricemath_interp_capi.dylib` on macOS, `ricemath_interp_capi.dll` on Windows).

When none works, the error message names the platform, the property and the file name that it expects.

## Quick start

A program that gets a result, and shows an error:

```java
import com.ricemath.interp.ErrorKind;
import com.ricemath.interp.Eval3;
import com.ricemath.interp.Extrapolate;
import com.ricemath.interp.Interp;
import com.ricemath.interp.InterpException;

public final class Example {
    private Example() {
    }

    public static void main(String[] args) {
        double[] x = {0, 1, 2, 3};
        double[] y = {0, 1, 4, 9};
        double[] d = Interp.pchipSlopes(x, y);
        Eval3 e = Interp.cubicEval(x, y, d, Extrapolate.ERROR, 1.5);
        System.out.printf("value at 1.5: %.4f%n", e.value());
        System.out.printf("area from 0 to 3: %.4f%n", Interp.cubicIntegral(x, y, d, Extrapolate.ERROR, 0, 3));
        try {
            Interp.cubicEval(x, y, d, Extrapolate.ERROR, 5);
        } catch (InterpException ex) {
            System.out.println("kind: " + ex.kind());
            System.out.println("is outside grid: " + (ex.kind() == ErrorKind.OUTSIDE_GRID));
        }
    }
}
```

<!-- expected output of java/examples/Example.java -->
```text
value at 1.5: 2.2188
area from 0 to 3: 9.0000
kind: OUTSIDE_GRID
is outside grid: true
```

## How to read an error

A call that the library rejects throws `InterpException`, an unchecked exception. It has these parts:

- `kind()`: the reason, an `ErrorKind` value. The values are `TOO_FEW_POINTS`, `NOT_INCREASING`, `NOT_FINITE`, `LENGTH_MISMATCH`, `BUFFER_TOO_SHORT`, `INVALID_INPUT`, `OUTSIDE_GRID`, `OUT_OF_RANGE`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`.
- `field()`: the name of the input at fault (for example `x`), or an empty text.
- `reason()`: a short reason in words.
- `position()`: the place of the argument in the C call, or -1.
- `index()`, `expected()`, `found()`: whole numbers, set when the library gives them (for example the index of the knot that does not increase). They are `OptionalLong` values.
- `expectedValue()`, `foundValue()`: numbers, set when the library gives them. They are `OptionalDouble` values.

The program does not stop. Catch the exception, look at `kind()`, and go on. A list of the wrong length gives `LENGTH_MISMATCH` before any native call.

## Words to know

- **Knot**: a place where you know the value.
- **Slope** (derivative): how fast the value changes.
- **Extrapolate**: `Extrapolate.ERROR` gives an error outside the knots. `Extrapolate.END_PIECE` continues the end piece.
- **`double` and `float`**: every method has both forms. Use `double` unless your data are `float`. A `float` call gives `float[]` for a list, and a `double` that holds the `float` result exactly for a single number.

## Functions

Every function of the C library has a method of the class `Interp`. No function of the C header takes a callback, and only one cannot be called in the `float` form from Java.

The AAA rational approximation has two methods: `aaaFit(z, f, tolerance, maxDegree)` gives the support points, their values and the weights in one array of 3 * m numbers, and `aaaEval(fit, x)` gives the value at `x`. Both have a `double` form and a `float` form.

No Java method: fd_stencil_uniform_f32.

The function `fd_stencil_uniform_f32` takes no input array, so a `float` form would have the same name and arguments as the `double` form. Java gives the `double` form only; cast the weights if you need `float`.

The types of the results are these. `Eval2(value, derivative)`, `Eval3(value, derivative, secondDerivative)` and `Surface(value, dx, dy)` are records. `End` is the end condition of a spline, with `EndKind`. The class `Interp` has also `version()`, `errorKind(int)`, `errorKindName(int)` and `statusName(int)` to read the names that the C library gives to its codes.

Methods keep no state and may run on several threads at once. Each call uses its own memory and frees it before it returns.

### Buffer lengths

These methods of `Interp` return the number of elements needed by the C library.
The Java fitting methods allocate their own buffers. The same sizes apply to `double`
and `float` data, so each helper has one form.

| Method | Result |
|---|---|
| `bsplineWorkLen(long nCoef, long k)` | Work elements for a B-spline fit with `nCoef` coefficients and degree `k`. |
| `smoothingSplineWorkLen(long n)` | Work elements for a smoothing spline with `n` points. |
| `tricubicSlopesLen(long nx, long ny, long nw)` | Slope elements for a grid with these three axis lengths. |
| `rbfTailLen(RbfKernel kernel, long dim)` | Polynomial tail coefficients for the kernel and dimension. |
| `rbfCoefLen(RbfKernel kernel, long dim, long n)` | Total coefficients for an RBF fit with `n` points. |
| `rbfWorkLen(RbfKernel kernel, long dim, long n)` | Work elements for that RBF fit. |

Counts use the unsigned C `size_t` bits in a Java `long`. Use `Long.toUnsignedString`
to display a count above `Long.MAX_VALUE`. Overflow returns `-1L`, the bits of the
largest unsigned C size. A returned size does not validate the data for a fit.

### Derivatives and uncertainty

The class `Interp` has a method for each function of the module `fd_weights` and `uncertain` of the C library, in camel case: `fdWeights`, `fdWeightsAllOrders`, `fdStencilUniform`, `derivativeSampled`, `derivativeAt`, `derivativeSampledU`, `derivativeAtU`, `noiseGain`, `influenceWeightsLinear`, `influenceWeightsCubic`, `linearU`, `linearUCov`, `linearUXq`, `covarianceBetweenLinear`, `cubicU`, `cubicUCov`, `cubicUXq`, `covarianceBetweenCubic`, `pchipU`, `pchipUXq`, `akimaU` and `akimaUXq`. A result with an uncertainty is a record `UncertainValue(value, uncertainty, ruleSwitch)`. `derivativeSampledU` gives two arrays. Each method has a `double` and a `float` form, except `fdStencilUniform`, which has the `double` form only. A bad input throws `InterpException`. The test `DerivTest` replays `tests/fd_weights_data` and `tests/uncertain_data`.

### checkGrid

**In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

**Call:** `checkGrid(double[] x, long minPoints)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`: the knots to check; any unit.
- `minPoints`: the least number of knots that you accept; a whole number.

**Result:** Nothing (the method returns) when the list is good.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### checkValues

**In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

**Call:** `checkValues(double[] v)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `v`: the values to check; any unit.

**Result:** Nothing (the method returns) when every value is a finite number.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### findInterval

**In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

**Call:** `long findInterval(double[] x, double t)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`: the knots, finite, increasing; any unit.
- `t`: the point, in the unit of `x`.

**Result:** The number of the piece, counted from 0. A point on an inner knot belongs to the piece on its right. A point left of the first knot gives 0. A point at or right of the last knot gives the last piece.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### linearEval

**In plain words:** Gives you the value and the steepness of the line at one point, in one call.

**Call:** `Eval2 linearEval(double[] x, double[] y, Extrapolate ext, double t)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot; any unit.
- `ext`: `Extrapolate.ERROR` (give an error outside the knots) or `Extrapolate.END_PIECE` (continue the end piece).
- `t`: the point, in the unit of `x`.

**Result:** An `Eval2`: the value (unit of `y`) and the slope (unit of `y` per unit of `x`).

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### linearIntegral

**In plain words:** Tells you the area under the line between two points. Use it for a total, such as the distance when you know the speed.

**Call:** `double linearIntegral(double[] x, double[] y, Extrapolate ext, double a, double b)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`, `y`, `ext`: as for `linearEval`.
- `a`, `b`: the ends of the range, in the unit of `x`. When `b` is smaller than `a`, the result is negative.

**Result:** The area under the broken line from `a` to `b`, in the unit of `y` times the unit of `x`.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### cubicEval

**In plain words:** Gives you the value, the slope and the bend of the curve at one point, in one call.

**Call:** `Eval3 cubicEval(double[] x, double[] y, double[] d, Extrapolate ext, double t)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot.
- `d`: the slope at each knot, from one of the slope methods or your own.
- `ext`: as for `linearEval`.
- `t`: the point, in the unit of `x`.

**Result:** An `Eval3`: the value, the slope and the second derivative.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### cubicIntegral

**In plain words:** Tells you the area under the curve between two points.

**Call:** `double cubicIntegral(double[] x, double[] y, double[] d, Extrapolate ext, double a, double b)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`, `y`, `d`, `ext`: as for `cubicEval`.
- `a`, `b`: the ends of the range, in the unit of `x`.

**Result:** The area under the curve from `a` to `b`, in the unit of `y` times the unit of `x`.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### cubicSplineSlopes

**In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

**Call:** `double[] cubicSplineSlopes(double[] x, double[] y, End end)`. It has a `float` form: pass `float[]` arguments.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot.
- `end`: the end condition: `End.notAKnot()`, `End.natural()`, `End.clamped(left, right)` (slopes at the ends) or `End.secondDerivative(left, right)`.

**Result:** The slope at each knot, a list as long as `x`.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### periodicSplineSlopes

**In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

**Call:** `double[] periodicSplineSlopes(double[] x, double[] y)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values; the last must equal the first.

**Result:** The slope at each knot, a list as long as `x`.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### pchipSlopes

**In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

**Call:** `double[] pchipSlopes(double[] x, double[] y)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot.

**Result:** The slope at each knot, a list as long as `x`.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### akimaSlopes

**In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

**Call:** `double[] akimaSlopes(double[] x, double[] y)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot.

**Result:** The slope at each knot, a list as long as `x`.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### makimaSlopes

**In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

**Call:** `double[] makimaSlopes(double[] x, double[] y)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`: the knots, at least 2, finite, increasing; any unit.
- `y`: the known values, one for each knot.

**Result:** The slope at each knot, a list as long as `x`.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### linearValuesSorted

**In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

**Call:** `double[] linearValuesSorted(double[] x, double[] y, Extrapolate ext, double[] t)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`, `y`, `ext`: as for `linearEval`.
- `t`: the points, sorted from small to large.

**Result:** The value at each point, a list as long as `t`.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### cubicValuesSorted

**In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

**Call:** `double[] cubicValuesSorted(double[] x, double[] y, double[] d, Extrapolate ext, double[] t)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`, `y`, `d`, `ext`: as for `cubicEval`.
- `t`: the points, sorted from small to large.

**Result:** The value at each point, a list as long as `t`.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### bilinear

**In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

**Call:** `Surface bilinear(double[] x, double[] y, double[] z, double px, double py, Extrapolate ext)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`, `y`: the knots in the two directions, at least 2, finite, increasing.
- `z`: the values, `x.length * y.length` numbers; `z[i * y.length + j]` belongs to `(x[i], y[j])`.
- `px`, `py`: the point.
- `ext`: as for `linearEval`.

**Result:** A `Surface`: the value, the slope in the `x` direction and the slope in the `y` direction.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### bicubicSlopes

**In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

**Call:** `double[] bicubicSlopes(double[] x, double[] y, double[] z)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`, `y`, `z`: as for `bilinear`.

**Result:** A list of `3 * x.length * y.length` numbers: three blocks, the slope in `x`, the slope in `y` and the cross slope.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

### bicubic

**In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

**Call:** `Surface bicubic(double[] x, double[] y, double[] z, double[] slopes, double px, double py, Extrapolate ext)`. Each call has a `float` form: pass `float[]` and `float` arguments.

**Inputs:**
- `x`, `y`, `z`, `px`, `py`, `ext`: as for `bilinear`.
- `slopes`: the result of `bicubicSlopes` for the same `x`, `y`, `z`.

**Result:** A `Surface`: the value, the slope in the `x` direction and the slope in the `y` direction.

**It fails when:** the library rejects the input; the call throws an `InterpException`.

Not in this language: Linear::new, Linear::value, Linear::derivative, PiecewiseCubic::new, PiecewiseCubic::eval, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative, PiecewiseCubic::integral

Java has no objects that keep your data. Call `linearEval` or `cubicEval` with the lists each time. `cubicEval` gives the value, the slope and the second derivative in one call.

### B-splines and smoothing splines

A B-spline of degree `k` (0 to 7) has the knots `t` and the coefficients `c`; it has `c.length + k + 1` knots. Each method has a `double` form and a `float` form (pass `float[]` arguments). A call that the library rejects throws an `InterpException`.

### bsplineInterpolate

**In plain words:** Draws a smooth curve of degree `k` through your points. Call it first; the options come after.

**Call:** `Knots bsplineInterpolate(double[] x, double[] y, int k)`. The `x` values rise. Result: a `Knots` record with the knots `t()` and the coefficients `c()`.

**Options:** `bsplineInterpolateEnd(x, y, k, end, left, right)` picks the ends: `BsplineEnd.NOT_A_KNOT`, `NATURAL` or `CLAMPED` (odd `k`; `left` and `right` hold `(k - 1) / 2` end derivatives for `CLAMPED`, else empty arrays). `bsplineInterpolateKnots(t, x, y, k)` uses knots that you give and returns the coefficients. `bsplineLeastSquares(t, x, y, k)` fits a curve to more points than coefficients and returns the coefficients.

### bsplineValue

**In plain words:** Reads the curve at one point.

**Call:** `double bsplineValue(double[] t, double[] c, int k, double x)`. `x` is inside the knots, else the call throws.

**Options:** `bsplineDerivative(t, c, k, x, order, ext)` gives a slope. `bsplineIntegral(t, c, k, a, b)` gives the area under the curve from `a` to `b`. `bsplineBasis(t, k, x)` and `bsplineBasisDerivs(t, k, x, order)` give a `Basis` record: the `k + 1` basis values that are not 0 (rows by derivative order for the second) and the span index. `bsplineInsertKnot(t, c, k, x)` adds a knot and keeps the curve; it returns a `Knots` record.

```java
double[] t = {0, 0, 1, 1};
double[] c = {0, 1};
System.out.println(Interp.bsplineValue(t, c, 1, 0.25));
```

The output is `0.25`.

### smoothingSplineLambda

**In plain words:** Draws a smooth curve near noisy points. A larger `lambda` gives a smoother curve.

**Call:** `Smoothing smoothingSplineLambda(double[] x, double[] y, double[] w, double lambda)`. `x` rises and has at least 3 values; `w` is `null` for equal weights, or one weight above 0 for each point; `lambda` is 0 or more. Result: a `Smoothing` record with `fit()` and `slopes()` at the points (give them to `cubicEval`), `lambda()`, `edf()` (effective degrees of freedom) and `sse()` (weighted squared error).

**Options:** `smoothingSplineSse(x, y, w, target)` finds the `lambda` that gives the squared error `target`. `smoothingSplineGcv(x, y, w)` picks `lambda` by cross-validation.

## Rational interpolation without poles

**In plain words:** A Floater-Hormann curve passes through your points and has no pole, for any spacing of the points. Make the weights once from the knots `x` (strictly increasing, in one unit) and the degree `d` (a whole number from 0 to n - 1; 3 is a good start). Then read the value or the first derivative at a point `t` (the unit of `x`). The value has the unit of `y`; the derivative has the unit of `y` per unit of `x`; the weights have no unit. A point `t` outside the knots is an `outside_grid` error unless you ask to extrapolate; `d` above n - 1 or vectors of different length are errors too.

| Call | Result |
|---|---|
| `double[] floaterHormannWeights(double[] x, int d)` | the n weights |
| `double barycentricRationalEval(double[] x, double[] y, double[] w, double t, Extrapolate ext)` | the value at `t` |
| `double barycentricRationalDerivative(double[] x, double[] y, double[] w, double t, Extrapolate ext)` | the first derivative at `t` |
| `double floaterHormann(double[] x, double[] y, int d, double t, Extrapolate ext)` | the value at `t`, weights made inside |

Each call has an overload for `float[]` (single precision). `ext` is `Extrapolate.ERROR` or `Extrapolate.END_PIECE`.

**Example:**

```java
System.out.printf("%.6f%n", Interp.floaterHormann(new double[]{0, 1, 2, 3, 4}, new double[]{0, 1, 4, 9, 16}, 4, 2.5, Extrapolate.ERROR));
```

```text
6.250000
```

Errors throw `InterpException`, as the other calls do. The tests are in `java/src/test/java/RationalTest.java`.

### Grids in 3 and more dimensions

A grid has 1 to 8 axes. Each axis rises and has at least 2 knots. `z` holds the values with the last axis changing fastest: for axes of 2, 3 and 2 knots, `z[(i * 3 + j) * 2 + k]`. `Outside` is `ERROR` (a point outside the grid throws), `EDGE` (the nearest edge value) or `EXTEND` (the end cell goes on). Each method has a `double` form and a `float` form.

### linearNd

**In plain words:** Reads a straight-line blend of the grid values at one point, for any number of axes. Call it first; the options come after.

**Call:** `double linearNd(double[][] axes, double[] z, double[] p)`. `axes` has one array of knots for each axis, and `p` has one coordinate for each axis. Result: the value. A point outside the grid throws an `InterpException` of the kind `OUTSIDE_GRID`.

**Options:** `linearNd(axes, z, p, outside)` sets the `Outside` rule. `linearNdGrad(axes, z, p, outside)` gives a `Gradient` record with `value()` and the slope along each axis in `gradient()`. `nearestNd(axes, z, p, outside)` gives the value of the nearest knot; at a tie the lower knot wins. `linear3(x, y, w, z, p, outside)` is the form for 3 axes: it returns value, d/dx, d/dy and d/dw.

```java
double[][] axes = {{0, 1}, {0, 2}};
System.out.println(Interp.linearNd(axes, new double[] {0, 1, 2, 3}, new double[] {0.5, 1}));
```

The output is `1.5`.

### tricubicSlopes

**In plain words:** Prepares a smooth 3-axis surface. Call it once, then call `tricubic` as often as you like.

**Call:** `double[] tricubicSlopes(double[] x, double[] y, double[] w, double[] z)`. Each axis needs at least 4 knots to reproduce a cubic exactly. Result: `7 * nx * ny * nw` slopes.

**Options:** `tricubic(x, y, w, z, slopes, p, outside)` returns value, d/dx, d/dy and d/dw at `p`.

### rbfFit

**In plain words:** Fits a smooth surface through scattered points. Call it once, then read the surface with `rbfValue`.

**Call:** `RbfFit rbfFit(RbfKernel kernel, int dim, double[] pts, double[] y, double shape, double smoothing)`. `dim` is 1, 2 or 3; `pts` holds the points one after the other (`pts[i * dim + k]`). `shape` sets the width of the `GAUSSIAN` and `MULTIQUADRIC` kernels; `THIN_PLATE` and `CUBIC` ignore it. `smoothing` is 0 for a surface through every point. Result: a record with `coefficients()` and `condition()`. Two equal points, or a system that is too ill-conditioned, throw an `InterpException`. About 1000 points is the largest sensible size for `double`.

**Options:** `rbfValue(kernel, dim, pts, coef, shape, p)` gives the value at `p`.

### idwValue

**In plain words:** Averages the values of the points, with the near points counting more.

**Call:** `double idwValue(int dim, double[] pts, double[] y, int power, double[] p)`. `power` is 1 or more; a larger value favours the nearest points. At a point of the data the result is its own value.

## Release notes

- 0.1.2: first Java package. It has every function of the C library, in the `double` form and the `float` form, and tests that replay the test files of the repository.

The page of the Java files is at https://github.com/ricemath/ricemath-interp/tree/main/java .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
