# Math::RiceMath::Interp, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Interpolation in Perl: find a value between the points that you know, with checked inputs.

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

The Perl module `Math::RiceMath::Interp` calls the C library of this repository, so a result is the result of the Rust core.

## Install

The module is not on CPAN. It is in this repository only. Build it from a checkout:

1. Build the C library: `cargo build --release -p ricemath-interp-capi`. This writes `target/release/libricemath_interp_capi.so` (`.dylib` or `.dll` on other systems).
2. Install `FFI::Platypus` (version 2.00 or later) and, for the tests, `Test2::V0`.
3. Put the module on the path: `perl -Iperl/lib your_script.pl`.
4. To load the library from another place, set `RICEMATH_INTERP_LIB` to its full path.

- Platforms: Linux, macOS and Windows, where Rust and `FFI::Platypus` work.
- Import line: `use Math::RiceMath::Interp qw(check_grid find_interval);`. Name each function that you use.

## Quick start

This script gets results from four functions and then shows an error. It is `perl/examples/example.pl`.

```perl
package main;

use strict;
use warnings;
use Math::RiceMath::Interp qw(check_grid find_interval pchip_slopes cubic_spline_slopes bilinear);

my @x = ( 0, 1, 2, 3 );
my @y = ( 1, 3, 5, 7 );

check_grid( 'x', \@x, 2 );
print "check_grid: ok\n";

my $index = find_interval( \@x, 1.5 );
print "find_interval: $index\n";

my @pchip = (0) x 4;
pchip_slopes( \@x, \@y, \@pchip );
print 'pchip_slopes: ', join( q{ }, map { sprintf '%.4f', $_ } @pchip ), "\n";

my @spline = (0) x 4;
my @work   = (0) x 4;
cubic_spline_slopes( \@x, \@y, { kind => 1, left => 0, right => 0 }, \@work, \@spline );
print 'cubic_spline_slopes: ', join( q{ }, map { sprintf '%.4f', $_ } @spline ), "\n";

my $grid = bilinear( [ 0, 1 ], [ 0, 1 ], [ 0, 1, 1, 2 ], [ 0.5, 0.5 ], 0 );
printf "bilinear: value %.4f dx %.4f dy %.4f\n", @{$grid}{qw(value dx dy)};

my @bad = ( 0, 2, 1 );
if ( !eval { check_grid( 'x', \@bad, 2 ); 1 } ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Interp::Error::NotIncreasing') ) {
        print 'error: ', ref $error, "\n";
    }
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
check_grid: ok
find_interval: 1
pchip_slopes: 2.0000 2.0000 2.0000 2.0000
cubic_spline_slopes: 2.0000 2.0000 2.0000 2.0000
bilinear: value 1.0000 dx 1.0000 dy 1.0000
error: Math::RiceMath::Interp::Error::NotIncreasing
```

The error part of the script, alone, with its printed line `error: Math::RiceMath::Interp::Error::NotIncreasing`:

```perl
my @bad = ( 0, 2, 1 );
if ( !eval { check_grid( 'x', \@bad, 2 ); 1 } ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Interp::Error::NotIncreasing') ) {
        print 'error: ', ref $error, "\n";
    }
}
```

## Functions

Words to know:

- **Knot**: a place where you know the value. The list of all knots is the **grid**. A grid must increase: each knot is larger than the one before.
- **Slope** (derivative): how fast the value changes. The **second derivative** tells how fast the slope changes (how sharp a bend is).
- **Integral**: the area under the curve. It is the total amount that builds up over a range.
- **Spline**: a smooth curve made of cubic pieces that join with no jump.
- **Extrapolation**: finding a value outside the knots.

Arrays and points are array references. Every function has a double precision name and a single precision name with the suffix `_f32`.
A slope call writes its result into the array that the caller gives. Size it as the Inputs table says.

Not in this language: Linear::new, Linear::eval, Linear::value, Linear::derivative, Linear::integral, PiecewiseCubic::new, PiecewiseCubic::eval, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative, PiecewiseCubic::integral, linear_values_sorted, cubic_values_sorted

| Name | Use |
|---|---|
| [`check_grid`](#check_grid) | Check a grid of knots. |
| [`check_values`](#check_values) | Check that values are finite and have the right length. |
| [`find_interval`](#find_interval) | Find the piece of a point. |
| [`cubic_spline_slopes`](#cubic_spline_slopes) | Slopes of a cubic spline. |
| [`periodic_spline_slopes`](#periodic_spline_slopes) | Slopes for repeating data. |
| [`pchip_slopes`](#pchip_slopes) | Slopes that do not overshoot. |
| [`akima_slopes`](#akima_slopes) | Akima slopes. |
| [`makima_slopes`](#makima_slopes) | Makima slopes. |
| [`bilinear`](#bilinear) | Surface with creases. |
| [`bicubic_slopes`](#bicubic_slopes) | Slopes for a smooth surface. |
| [`bicubic`](#bicubic) | Smooth surface. |

### `check_grid`

- **In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:** `check_grid($name, $x, $min_points)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$name` | string | none | the name that the error shows | any text |
  | `$x` | array ref | any unit | the knots to check | any length |
  | `$min_points` | number | count | the least number of knots that you accept | a whole number |

- **Result:** `undef` when the grid is good.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than needed. Correct it: Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `Math::RiceMath::Interp::Error::NotFinite`: A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `Math::RiceMath::Interp::Error::LibraryNotFound`: Perl cannot find the C library. Correct it: Build it and set `RICEMATH_INTERP_LIB`.
- **Single precision:** `check_grid_f32` takes the same arguments, rounds them to single precision and computes in single precision.
- **Example:**

```perl
use Math::RiceMath::Interp qw(check_grid);

check_grid( 'x', [0, 1, 3], 2 );
print "check_grid: ok\n";
```

```text
check_grid: ok
```

- **Method:** It counts the knots, then looks at each knot once.

### `check_values`

- **In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:** `check_values($name, $v, $len)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$name` | string | none | the name that the error shows | any text |
  | `$v` | array ref | any unit | the values to check | any length |
  | `$len` | number | count | the length that `$v` must have | normally the number of knots |

- **Result:** `undef` when the values are good.
- **Errors:**
  - `Math::RiceMath::Interp::Error::LengthMismatch`: An array has the wrong length. Correct it: Give each array the length that the Inputs table shows.
  - `Math::RiceMath::Interp::Error::NotFinite`: A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `Math::RiceMath::Interp::Error::LibraryNotFound`: Perl cannot find the C library. Correct it: Build it and set `RICEMATH_INTERP_LIB`.
- **Single precision:** `check_values_f32` takes the same arguments, rounds them to single precision and computes in single precision.
- **Example:**

```perl
use Math::RiceMath::Interp qw(check_values);

check_values( 'y', [1, 2, 3], 3 );
print "check_values: ok\n";
```

```text
check_values: ok
```

- **Method:** It compares the length, then looks at each value once.

### `find_interval`

- **In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:** `find_interval($x, $t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$x` | array ref | any unit | the knots | 2 or more, increasing. The function does not check them: call `check_grid` first |
  | `$t` | number | same as `$x` | the point | finite |

- **Result:** a whole number: the number of the piece, counted from 0. A point on an inner knot belongs to the piece on its right. A point left of the first knot gives 0. A point at or right of the last knot gives the last piece.
- **Errors:** none for bad numbers. A point outside the knots, or a NaN, still gives an end piece, so do not use the answer as proof that the point is inside. Only `Math::RiceMath::Interp::Error::LibraryNotFound` can be thrown, when Perl cannot find the C library: build it and set `RICEMATH_INTERP_LIB`.
- **Single precision:** `find_interval_f32` takes the same arguments, rounds them to single precision and computes in single precision.
- **Example:**

```perl
use Math::RiceMath::Interp qw(find_interval);

print find_interval( [0, 1, 3], 2.5 ), "\n";
```

```text
1
```

- **Method:** It does a binary search (it halves the search range again and again).

### `cubic_spline_slopes`

- **In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:** `cubic_spline_slopes($x, $y, $end, $work, $d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$x` | array ref | any unit | the knots | 2 or more, finite, strictly increasing |
  | `$y` | array ref | any unit | the known values, one for each knot | same length as `$x`, all finite |
  | `$end` | hash ref | none | how the curve ends: `kind` is 0 (not-a-knot), 1 (natural), 2 (clamped, with slopes `left` and `right`) or 3 (second derivative given in `left` and `right`) | end values finite |
  | `$work` | array ref | none | scratch numbers | at least as long as `$x` |
  | `$d` | array ref | unit of `$y` per unit of `$x` | output: the function fills it with one slope for each knot | same length as `$x` |

- **Result:** `undef`; the slopes are in `$d`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than needed. Correct it: Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `Math::RiceMath::Interp::Error::NotFinite`: A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: An array has the wrong length. Correct it: Give each array the length that the Inputs table shows.
  - `Math::RiceMath::Interp::Error::BufferTooShort`: The work array or the output array is too short. Correct it: Make it as long as the Inputs table says.
  - `Math::RiceMath::Interp::Error::InvalidInput`: An end value is not finite, or the first and last value of periodic data differ. Correct it: Give finite end values, or make the first and last value equal.
  - `Math::RiceMath::Interp::Error::OutOfRange`: The result is too large for the number type. Correct it: Scale your data, or use the `f64` function.
  - `Math::RiceMath::Interp::Error::LibraryNotFound`: Perl cannot find the C library. Correct it: Build it and set `RICEMATH_INTERP_LIB`.
- **Single precision:** `cubic_spline_slopes_f32` takes the same arguments, rounds them to single precision and computes in single precision.
- **Example:**

```perl
use Math::RiceMath::Interp qw(cubic_spline_slopes);

my @d = (0) x 4;
my @work = (0) x 4;
cubic_spline_slopes( [0, 1, 2, 4], [0, 1, 4, 9], { kind => 1, left => 0, right => 0 }, \@work, \@d );
print join( q{ }, map { sprintf '%.4f', $_ } @d ), "\n";
```

```text
0.4565 2.0870 3.1957 2.1522
```

- **Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### `periodic_spline_slopes`

- **In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:** `periodic_spline_slopes($x, $y, $work, $d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$x` | array ref | any unit | the knots; the period is the last knot minus the first | 3 or more, finite, increasing |
  | `$y` | array ref | any unit | the known values | same length as `$x`; first and last value equal |
  | `$work` | array ref | none | scratch numbers | at least twice as long as `$x` |
  | `$d` | array ref | unit of `$y` per unit of `$x` | output: the function fills it with one slope for each knot | same length as `$x` |

- **Result:** `undef`; the slopes are in `$d`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than needed. Correct it: Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `Math::RiceMath::Interp::Error::NotFinite`: A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: An array has the wrong length. Correct it: Give each array the length that the Inputs table shows.
  - `Math::RiceMath::Interp::Error::BufferTooShort`: The work array or the output array is too short. Correct it: Make it as long as the Inputs table says.
  - `Math::RiceMath::Interp::Error::InvalidInput`: An end value is not finite, or the first and last value of periodic data differ. Correct it: Give finite end values, or make the first and last value equal.
  - `Math::RiceMath::Interp::Error::OutOfRange`: The result is too large for the number type. Correct it: Scale your data, or use the `f64` function.
  - `Math::RiceMath::Interp::Error::LibraryNotFound`: Perl cannot find the C library. Correct it: Build it and set `RICEMATH_INTERP_LIB`.
- **Single precision:** `periodic_spline_slopes_f32` takes the same arguments, rounds them to single precision and computes in single precision.
- **Example:**

```perl
use Math::RiceMath::Interp qw(periodic_spline_slopes);

my @d = (0) x 4;
my @work = (0) x 8;
periodic_spline_slopes( [0, 1, 2, 3], [0, 1, 0, 0], \@work, \@d );
print join( q{ }, map { sprintf '%.4f', $_ } @d ), "\n";
```

```text
1.0000 0.0000 -1.0000 1.0000
```

- **Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### `pchip_slopes`

- **In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:** `pchip_slopes($x, $y, $d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$x` | array ref | any unit | the knots | 2 or more, finite, strictly increasing |
  | `$y` | array ref | any unit | the known values, one for each knot | same length as `$x`, all finite |
  | `$d` | array ref | unit of `$y` per unit of `$x` | output: the function fills it with one slope for each knot | same length as `$x` |

- **Result:** `undef`; the slopes are in `$d`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than needed. Correct it: Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `Math::RiceMath::Interp::Error::NotFinite`: A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: An array has the wrong length. Correct it: Give each array the length that the Inputs table shows.
  - `Math::RiceMath::Interp::Error::OutOfRange`: The result is too large for the number type. Correct it: Scale your data, or use the `f64` function.
  - `Math::RiceMath::Interp::Error::LibraryNotFound`: Perl cannot find the C library. Correct it: Build it and set `RICEMATH_INTERP_LIB`.
- **Single precision:** `pchip_slopes_f32` takes the same arguments, rounds them to single precision and computes in single precision.
- **Example:**

```perl
use Math::RiceMath::Interp qw(pchip_slopes);

my @d = (0) x 4;
pchip_slopes( [0, 1, 2, 4], [0, 1, 4, 9], \@d );
print join( q{ }, map { sprintf '%.4f', $_ } @d ), "\n";
```

```text
0.0000 1.5000 2.7551 2.1667
```

- **Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### `akima_slopes`

- **In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:** `akima_slopes($x, $y, $d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$x` | array ref | any unit | the knots | 2 or more, finite, strictly increasing |
  | `$y` | array ref | any unit | the known values, one for each knot | same length as `$x`, all finite |
  | `$d` | array ref | unit of `$y` per unit of `$x` | output: the function fills it with one slope for each knot | same length as `$x` |

- **Result:** `undef`; the slopes are in `$d`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than needed. Correct it: Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `Math::RiceMath::Interp::Error::NotFinite`: A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: An array has the wrong length. Correct it: Give each array the length that the Inputs table shows.
  - `Math::RiceMath::Interp::Error::OutOfRange`: The result is too large for the number type. Correct it: Scale your data, or use the `f64` function.
  - `Math::RiceMath::Interp::Error::LibraryNotFound`: Perl cannot find the C library. Correct it: Build it and set `RICEMATH_INTERP_LIB`.
- **Single precision:** `akima_slopes_f32` takes the same arguments, rounds them to single precision and computes in single precision.
- **Example:**

```perl
use Math::RiceMath::Interp qw(akima_slopes);

my @d = (0) x 4;
akima_slopes( [0, 1, 2, 4], [0, 1, 4, 9], \@d );
print join( q{ }, map { sprintf '%.4f', $_ } @d ), "\n";
```

```text
0.0000 2.6000 2.6000 2.2500
```

- **Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### `makima_slopes`

- **In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:** `makima_slopes($x, $y, $d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$x` | array ref | any unit | the knots | 2 or more, finite, strictly increasing |
  | `$y` | array ref | any unit | the known values, one for each knot | same length as `$x`, all finite |
  | `$d` | array ref | unit of `$y` per unit of `$x` | output: the function fills it with one slope for each knot | same length as `$x` |

- **Result:** `undef`; the slopes are in `$d`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than needed. Correct it: Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `Math::RiceMath::Interp::Error::NotFinite`: A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: An array has the wrong length. Correct it: Give each array the length that the Inputs table shows.
  - `Math::RiceMath::Interp::Error::OutOfRange`: The result is too large for the number type. Correct it: Scale your data, or use the `f64` function.
  - `Math::RiceMath::Interp::Error::LibraryNotFound`: Perl cannot find the C library. Correct it: Build it and set `RICEMATH_INTERP_LIB`.
- **Single precision:** `makima_slopes_f32` takes the same arguments, rounds them to single precision and computes in single precision.
- **Example:**

```perl
use Math::RiceMath::Interp qw(makima_slopes);

my @d = (0) x 4;
makima_slopes( [0, 1, 2, 4], [0, 1, 4, 9], \@d );
print join( q{ }, map { sprintf '%.4f', $_ } @d ), "\n";
```

```text
0.0000 1.7619 2.7037 2.2045
```

- **Method:** It uses the modified Akima weights.

### `bilinear`

- **In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:** `bilinear($x, $y, $z, $p, $extrapolate)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$x` | array ref | any unit | the knots in the first direction | 2 or more, finite, increasing |
  | `$y` | array ref | any unit | the knots in the second direction | 2 or more, finite, increasing |
  | `$z` | array ref | unit of the surface | the values row by row: `z[i*ny+j]` is the value at `(x[i], y[j])` | `nx*ny` numbers, all finite |
  | `$p` | array ref | same as `$x` and `$y` | the point `[x, y]` | 2 finite numbers |
  | `$extrapolate` | number | none | 0 gives an error for a point outside the knots, 1 continues the end piece | 0 or 1 |

- **Result:** a hash ref with `value`, `dx` and `dy`: the value, the slope in the `x` direction and the slope in the `y` direction.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than needed. Correct it: Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `Math::RiceMath::Interp::Error::NotFinite`: A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: An array has the wrong length. Correct it: Give each array the length that the Inputs table shows.
  - `Math::RiceMath::Interp::Error::OutsideGrid`: The point is outside the knots and `$extrapolate` is 0. Correct it: Use a point inside the knots, or pass 1.
  - `Math::RiceMath::Interp::Error::OutOfRange`: The result is too large for the number type. Correct it: Scale your data, or use the `f64` function.
  - `Math::RiceMath::Interp::Error::LibraryNotFound`: Perl cannot find the C library. Correct it: Build it and set `RICEMATH_INTERP_LIB`.
- **Single precision:** `bilinear_f32` takes the same arguments, rounds them to single precision and computes in single precision.
- **Example:**

```perl
use Math::RiceMath::Interp qw(bilinear);

my $r = bilinear( [0, 1, 2], [0, 1, 2], [0, 1, 2, 1, 2, 3, 4, 5, 6], [ 0.5, 1.5 ], 0 );
printf "%.4f %.4f %.4f\n", @{$r}{qw(value dx dy)};
```

```text
2.0000 1.0000 1.0000
```

- **Method:** It does linear interpolation in one direction, then in the other.

### `bicubic_slopes`

- **In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:** `bicubic_slopes($x, $y, $z, $work, $slopes)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$x` | array ref | any unit | the knots in the first direction | 2 or more, finite, increasing |
  | `$y` | array ref | any unit | the knots in the second direction | 2 or more, finite, increasing |
  | `$z` | array ref | unit of the surface | the values row by row: `z[i*ny+j]` is the value at `(x[i], y[j])` | `nx*ny` numbers, all finite |
  | `$work` | array ref | none | scratch numbers | at least 3 times the larger of `nx` and `ny` |
  | `$slopes` | array ref | unit of `$z` per unit of `$x` or `$y` | output: the slope in `x`, then in `y`, then the cross slope | exactly `3*nx*ny` numbers |

- **Result:** `undef`; the slopes are in `$slopes`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than needed. Correct it: Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `Math::RiceMath::Interp::Error::NotFinite`: A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: An array has the wrong length. Correct it: Give each array the length that the Inputs table shows.
  - `Math::RiceMath::Interp::Error::BufferTooShort`: The work array or the output array is too short. Correct it: Make it as long as the Inputs table says.
  - `Math::RiceMath::Interp::Error::OutOfRange`: The result is too large for the number type. Correct it: Scale your data, or use the `f64` function.
  - `Math::RiceMath::Interp::Error::LibraryNotFound`: Perl cannot find the C library. Correct it: Build it and set `RICEMATH_INTERP_LIB`.
- **Single precision:** `bicubic_slopes_f32` takes the same arguments, rounds them to single precision and computes in single precision.
- **Example:**

```perl
use Math::RiceMath::Interp qw(bicubic_slopes);

my @slopes = (0) x 27;
my @work   = (0) x 9;
bicubic_slopes( [0, 1, 2], [0, 1, 2], [0, 1, 2, 1, 2, 3, 4, 5, 6], \@work, \@slopes );
printf "%.4f %.4f %.4f\n", @slopes[ 0 .. 2 ];
```

```text
0.0000 0.0000 0.0000
```

- **Method:** It fits a not-a-knot cubic spline along each row and each column.

### `bicubic`

- **In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:** `bicubic($x, $y, $z, $slopes, $p, $extrapolate)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$x` | array ref | any unit | the knots in the first direction | 2 or more, finite, increasing |
  | `$y` | array ref | any unit | the knots in the second direction | 2 or more, finite, increasing |
  | `$z` | array ref | unit of the surface | the values row by row: `z[i*ny+j]` is the value at `(x[i], y[j])` | `nx*ny` numbers, all finite |
  | `$slopes` | array ref | see `bicubic_slopes` | the numbers that `bicubic_slopes` made for the same grid | `3*nx*ny` numbers |
  | `$p` | array ref | same as `$x` and `$y` | the point `[x, y]` | 2 finite numbers |
  | `$extrapolate` | number | none | 0 gives an error for a point outside the knots, 1 continues the end piece | 0 or 1 |

- **Result:** a hash ref with `value`, `dx` and `dy`: the value, the slope in the `x` direction and the slope in the `y` direction.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than needed. Correct it: Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Correct it: Sort the knots and remove repeats.
  - `Math::RiceMath::Interp::Error::NotFinite`: A knot or value is NaN or infinite. Correct it: Remove the bad number.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: An array has the wrong length. Correct it: Give each array the length that the Inputs table shows.
  - `Math::RiceMath::Interp::Error::OutsideGrid`: The point is outside the knots and `$extrapolate` is 0. Correct it: Use a point inside the knots, or pass 1.
  - `Math::RiceMath::Interp::Error::OutOfRange`: The result is too large for the number type. Correct it: Scale your data, or use the `f64` function.
  - `Math::RiceMath::Interp::Error::LibraryNotFound`: Perl cannot find the C library. Correct it: Build it and set `RICEMATH_INTERP_LIB`.
- **Single precision:** `bicubic_f32` takes the same arguments, rounds them to single precision and computes in single precision.
- **Example:**

```perl
use Math::RiceMath::Interp qw(bicubic_slopes bicubic);

my @slopes = (0) x 27;
my @work   = (0) x 9;
bicubic_slopes( [0, 1, 2], [0, 1, 2], [0, 1, 2, 1, 2, 3, 4, 5, 6], \@work, \@slopes );
my $r = bicubic( [0, 1, 2], [0, 1, 2], [0, 1, 2, 1, 2, 3, 4, 5, 6], \@slopes, [ 0.5, 1.5 ], 0 );
printf "%.4f %.4f %.4f\n", @{$r}{qw(value dx dy)};
```

```text
1.7500 1.0000 1.0000
```

- **Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

## Errors

A nonzero status from the C library throws an object of the class `Math::RiceMath::Interp::Error::<Kind>`, a subclass of `Math::RiceMath::Interp::Error`.
Bad array lengths throw `LengthMismatch` or `BufferTooShort` before the call enters C.

- Kinds: `TooFewPoints`, `NotIncreasing`, `NotFinite`, `LengthMismatch`, `BufferTooShort`, `InvalidInput`, `OutsideGrid`, `OutOfRange`, `NullPointer`, `Panic`, `UnknownError` and `LibraryNotFound`.
- Fields (accessors): `status`, `kind`, `kind_name`, `field`, `reason`, `position`, `expected`, `found`, `index`, `expected_value`, `found_value` and `message`.
- Catch it with `eval`, then test it with `->isa`, as the Quick start shows.

## Number types

- Numbers are Perl numbers. The functions without a suffix compute in double precision (`f64`).
- The functions with the suffix `_f32` round their inputs to single precision (`f32`) and compute in single precision.
- Counts, kinds and the `$extrapolate` flag are whole numbers.
- The units are yours. Slopes have the unit of the value per unit of the coordinate.

## Accuracy

The module calls the Rust core through the C library, so a result has the same bits as the Rust result.
In the Rust validation report, the largest error is 0.1254 of the allowed error for `f64` and 0.1215 for `f32`. A value of 1 or less passes.
The allowed error is a few units of the rounding step of the number type, scaled to the size of the data.

## Release notes

Newest first. See the [full change log](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md).

- **Unreleased**: this page, with a section for every function.
- **Perl 0.1.1**: the module is in this repository only, in no package registry. Build it from a checkout.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-interp/issues).

## Technical notes

- The module calls the C library of [docs/c-api.md](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) through `FFI::Platypus`. It has no compiler step and no second copy of the numeric code.
- No error state is shared between calls.
- The tests `perl/t/20-docs.t` and `perl/t/22-page-examples.t` run the examples of this page and compare their output with the page. The second skips when the C library is not found. The numbers of the function examples were made by the Go port of the same functions.
- The gate `tools/gate.sh` has these Perl steps: `perl -c` and `podchecker`, `perlcritic` (severity 3, `perl/.perlcriticrc`), `perltidy` (no change with `perl/.perltidyrc`) and `prove -r perl/t`.
A policy is switched off for one line only, with this syntax:
- 
## no critic (Policy::Name) -- reason

- The gate refuses a `## no critic` line without a policy name and a reason.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
