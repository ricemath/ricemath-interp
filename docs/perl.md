# Math::RiceMath::Interp, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-interp/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-interp/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-interp/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-interp/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-interp/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-interp/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-interp/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-interp/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-interp/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-interp/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-interp/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-interp/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-interp/blob/main/docs/pages/under-construction.md#vb)

Sometimes you know a value at only a few places. For example, you measure the temperature at 8:00, 12:00 and 16:00. You want to know the temperature at 10:30. This library works out that missing value. This is called interpolation. It also tells you how fast the value changes, and the total amount that builds up over a range. Engineers, scientists and programmers use it for sensor data, tables and curves. Example: you have the speed of a car at every 10 seconds. You ask the library for the speed at 25 seconds, and for the distance that the car drove in the first minute. The library checks your numbers and gives you an error, not a wrong answer, when they are bad.

The Perl module is `Math::RiceMath::Interp`. It calls the C library of this repository through `FFI::Platypus`, so a result is the result of the Rust code.

## Install

Install the Perl module from CPAN with `cpanm`:

```text
cpanm Math::RiceMath::Interp
```

The CPAN page is [https://metacpan.org/pod/Math::RiceMath::Interp](https://metacpan.org/pod/Math::RiceMath::Interp).

The module needs the C library `ricemath-interp-capi`. Use one of these:

- Download a prebuilt C library from the releases page: [https://github.com/ricemath/ricemath-interp/releases](https://github.com/ricemath/ricemath-interp/releases). Set `RICEMATH_INTERP_LIB` to its full path, or install it in a system library directory.
- Or build the C library from source (see below).

To build the module from a checkout of the repository, use these steps:

```text
git clone https://github.com/ricemath/ricemath-interp
cd ricemath-interp
cargo build --release -p ricemath-interp-capi
perl -Iperl/lib your_script.pl
```

- Build the C library first. This writes `target/release/libricemath_interp_capi.so` (`.dylib` or `.dll` on other systems).
- To load the library from another place, set `RICEMATH_INTERP_LIB` to its full path. If the library is not found, a call throws `Math::RiceMath::Interp::Error::LibraryNotFound`.
- Needs: Perl 5 with `FFI::Platypus` version 2.00 or later, and `Test2::V0` for the tests.
- Supported platforms: Linux, macOS and Windows, where the C library builds.
- Import line: `use Math::RiceMath::Interp qw(check_grid pchip_slopes);`

## Quick start

A program that gets a result, and a program that shows an error (one script):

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

## Functions

Each name links to its section. Every function also has a single precision twin with the suffix `_f32`.

| Name | Use |
|---|---|
| [`check_grid`](#checkgrid) | Tells you if a list of knots is good to use. |
| [`check_values`](#checkvalues) | Tells you if a list of values is good to use with a list of knots. |
| [`find_interval`](#findinterval) | Tells you which piece of the knot list holds your point. |
| [`pchip_slopes`](#pchipslopes) | Makes slopes that never let the curve overshoot your data. |
| [`akima_slopes`](#akimaslopes) | Makes slopes that follow local changes of the data and are not pulled by a far point. |
| [`makima_slopes`](#makimaslopes) | Makes slopes like Akima, with less overshoot on flat parts. |
| [`cubic_spline_slopes`](#cubicsplineslopes) | Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). |
| [`periodic_spline_slopes`](#periodicsplineslopes) | Makes the slopes for data that repeat, such as the hour of the day or an angle. |
| [`bilinear`](#bilinear) | Tells you the height of a surface at one point when you know the heights on a grid. |
| [`bicubic_slopes`](#bicubicslopes) | Makes the slopes that `bicubic` needs. |
| [`bicubic`](#bicubic) | Tells you the height of a smooth surface at one point when you know the heights on a grid. |
| [`linear_values_sorted`](#linearvaluessorted) | Tells you the broken-line values at many sorted points in one call. |
| [`cubic_values_sorted`](#cubicvaluessorted) | Tells you the cubic curve values at many sorted points in one call. |

Not in this language: Linear::new, Linear::eval, Linear::value, Linear::derivative, Linear::integral, PiecewiseCubic::new, PiecewiseCubic::eval, PiecewiseCubic::value, PiecewiseCubic::derivative, PiecewiseCubic::second_derivative, PiecewiseCubic::integral

Each example is a complete program. Run it with `perl -Iperl/lib`. The text block after it is its printed result.

### `check_grid`

- **In plain words:** Tells you if a list of knots is good to use. Use it when the list comes from a file or a user.

- **Call:** `check_grid($name, $x, $min_points)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | text | none | the name that an error shows | any text |
| `x` | array reference of numbers | any unit | the knots to check | any length |
| `min_points` | integer | none | the least number of knots that you accept | a whole number |

- **Result:** `undef` when the grid is good. A bad grid throws an exception.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than the function needs. Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
- **Single precision:** `check_grid_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(check_grid);

my @x = ( 0, 1, 2, 3 );
my @y = ( 0, 1, 4, 9 );
check_grid( 'x', \@x, 2 );
print "error: <nil>\n";
```

```text
error: <nil>
```

- **Method:** It counts the knots, then looks at each knot once.

### `check_values`

- **In plain words:** Tells you if a list of values is good to use with a list of knots. Use it before you give the values to a function.

- **Call:** `check_values($name, $v, $len)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | text | none | the name that an error shows | any text |
| `v` | array reference of numbers | any unit | the numbers to check | any numbers |
| `length` | integer | none | the length that `v` must have | a whole number |

- **Result:** `undef` when the numbers are good. A bad list throws an exception.
- **Errors:**
  - `Math::RiceMath::Interp::Error::LengthMismatch`: A list has the wrong length. Give each list the length that the error shows.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
- **Single precision:** `check_values_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(check_values);

my @x = ( 0, 1, 2, 3 );
my @y = ( 0, 1, 4, 9 );
check_values( 'y', \@y, 4 );
print "error: <nil>\n";
```

```text
error: <nil>
```

- **Method:** It compares the length, then looks at each value once.

### `find_interval`

- **In plain words:** Tells you which piece of the knot list holds your point. Use it when you write your own code to pick a piece.

- **Call:** `find_interval($x, $t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | any unit | the knots; the function does not check them | at least 2, increasing |
| `t` | number | x unit | the point | any number |

- **Result:** A whole number: the number of the piece, counted from 0.
- **Errors:** none. This function never fails.
- **Single precision:** `find_interval_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(find_interval);

my @x = ( 0, 1, 2, 3 );
my @y = ( 0, 1, 4, 9 );
my $i = find_interval( \@x, 1.5 );
print "$i\n";
```

```text
1
```

- **Method:** It does a binary search (it halves the search range again and again).

### `pchip_slopes`

- **In plain words:** Makes slopes that never let the curve overshoot your data. Use it when the data only go up or only go down, such as a running total.

- **Call:** `pchip_slopes($x, $y, $d)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | any unit (the x unit) | the knots | at least 2, finite, increasing |
| `y` | array reference of numbers | any unit (the y unit) | the known values, one for each knot | finite, same length as `x` |
| `d` | array reference (filled) | y unit per x unit | the slopes, one for each knot; an output list that the function fills | same length as `x` |

- **Result:** `undef`. The slopes are in `$d`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than the function needs. Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: A list has the wrong length. Give each list the length that the error shows.
  - `Math::RiceMath::Interp::Error::OutOfRange`: A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** `pchip_slopes_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(pchip_slopes);

my @x = ( 0, 1, 2, 3 );
my @y = ( 0, 1, 4, 9 );
my @d = (0) x 4;
pchip_slopes( \@x, \@y, \@d );
print "<nil>\n";
printf "[%s]\n", join q{ }, map { sprintf '%.4f', $_ } @d;
```

```text
<nil>
[0.0000 1.5000 3.7500 6.0000]
```

- **Method:** It uses a weighted mean of the neighbour secants (the lines between points), and it sets a slope to 0 where the data change direction.

### `akima_slopes`

- **In plain words:** Makes slopes that follow local changes of the data and are not pulled by a far point. Use it for data with a bump.

- **Call:** `akima_slopes($x, $y, $d)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | any unit (the x unit) | the knots | at least 2, finite, increasing |
| `y` | array reference of numbers | any unit (the y unit) | the known values, one for each knot | finite, same length as `x` |
| `d` | array reference (filled) | y unit per x unit | the slopes, one for each knot; an output list that the function fills | same length as `x` |

- **Result:** `undef`. The slopes are in `$d`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than the function needs. Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: A list has the wrong length. Give each list the length that the error shows.
  - `Math::RiceMath::Interp::Error::OutOfRange`: A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** `akima_slopes_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(akima_slopes);

my @x = ( 0, 1, 2, 3 );
my @y = ( 0, 1, 4, 9 );
my @d = (0) x 4;
akima_slopes( \@x, \@y, \@d );
print "<nil>\n";
printf "[%s]\n", join q{ }, map { sprintf '%.4f', $_ } @d;
```

```text
<nil>
[0.0000 2.0000 4.0000 6.0000]
```

- **Method:** It uses the Akima (1970) weighted mean of the nearby secants.

### `makima_slopes`

- **In plain words:** Makes slopes like Akima, with less overshoot on flat parts. Use it for data with flat parts and bumps.

- **Call:** `makima_slopes($x, $y, $d)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | any unit (the x unit) | the knots | at least 2, finite, increasing |
| `y` | array reference of numbers | any unit (the y unit) | the known values, one for each knot | finite, same length as `x` |
| `d` | array reference (filled) | y unit per x unit | the slopes, one for each knot; an output list that the function fills | same length as `x` |

- **Result:** `undef`. The slopes are in `$d`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than the function needs. Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: A list has the wrong length. Give each list the length that the error shows.
  - `Math::RiceMath::Interp::Error::OutOfRange`: A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** `makima_slopes_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(makima_slopes);

my @x = ( 0, 1, 2, 3 );
my @y = ( 0, 1, 4, 9 );
my @d = (0) x 4;
makima_slopes( \@x, \@y, \@d );
print "<nil>\n";
printf "[%s]\n", join q{ }, map { sprintf '%.4f', $_ } @d;
```

```text
<nil>
[0.0000 1.5000 3.6667 5.7500]
```

- **Method:** It uses the modified Akima weights.

### `cubic_spline_slopes`

- **In plain words:** Makes the slopes of the smoothest curve through your points (a cubic spline: the curve bends without a jump in its slope or its bend). Use it for smooth data without noise.

- **Call:** `cubic_spline_slopes($x, $y, $end, $work, $d)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | any unit (the x unit) | the knots | at least 2, finite, increasing |
| `y` | array reference of numbers | any unit (the y unit) | the known values, one for each knot | finite, same length as `x` |
| `end` | hash reference | none | how the curve ends | Go: `NotAKnot`, `Natural`, `Clamped(left, right)` or `SecondDerivative(left, right)`. Perl: a hash with `kind` (0 not-a-knot, 1 natural, 2 clamped, 3 second derivative), `left` and `right`. End values are finite. |
| `work` | array reference (scratch) | none | a buffer for temporary numbers | at least as long as `x` |
| `d` | array reference (filled) | y unit per x unit | the slopes, one for each knot; an output list that the function fills | same length as `x` |

- **Result:** `undef`. The slopes are in `$d`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than the function needs. Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: A list has the wrong length. Give each list the length that the error shows.
  - `Math::RiceMath::Interp::Error::BufferTooShort`: A buffer is shorter than the function needs. Make the buffer as long as the error shows.
  - `Math::RiceMath::Interp::Error::OutOfRange`: A result is too large for the number type. Scale the data, or use double precision.
  - `Math::RiceMath::Interp::Error::InvalidInput`: An end value of `end` is NaN or infinite. Give finite end values.
- **Single precision:** `cubic_spline_slopes_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(cubic_spline_slopes);

my @x = ( 0, 1, 2, 3 );
my @y = ( 0, 1, 4, 9 );
my @d = (0) x 4;
my @work = (0) x 4;
cubic_spline_slopes( \@x, \@y, { kind => 1, left => 0, right => 0 }, \@work, \@d );
print "<nil>\n";
printf "[%s]\n", join q{ }, map { sprintf '%.4f', $_ } @d;
```

```text
<nil>
[0.6000 1.8000 4.2000 5.4000]
```

- **Method:** It solves a tridiagonal system of equations for the slopes (the Thomas method).

### `periodic_spline_slopes`

- **In plain words:** Makes the slopes for data that repeat, such as the hour of the day or an angle. The curve joins smoothly where the data wrap around.

- **Call:** `periodic_spline_slopes($x, $y, $work, $d)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | any unit (the x unit) | the knots; the period is the last knot minus the first | at least 3, finite, increasing |
| `y` | array reference of numbers | any unit (the y unit) | the known values; the first and the last value must be equal | finite, same length as `x` |
| `work` | array reference (scratch) | none | a buffer for temporary numbers | at least 2 times the length of `x` |
| `d` | array reference (filled) | y unit per x unit | the slopes, one for each knot; an output list that the function fills | same length as `x` |

- **Result:** `undef`. The slopes are in `$d`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than the function needs. Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: A list has the wrong length. Give each list the length that the error shows.
  - `Math::RiceMath::Interp::Error::BufferTooShort`: A buffer is shorter than the function needs. Make the buffer as long as the error shows.
  - `Math::RiceMath::Interp::Error::OutOfRange`: A result is too large for the number type. Scale the data, or use double precision.
  - `Math::RiceMath::Interp::Error::InvalidInput`: The first and the last value of `y` differ. Make the last value equal to the first value.
- **Single precision:** `periodic_spline_slopes_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(periodic_spline_slopes);

my @x = ( 0, 1, 2, 3 );
my @y = ( 0, 1, 0, 0 );
my @work = (0) x 8;
my @d = (0) x 4;
periodic_spline_slopes( \@x, \@y, \@work, \@d );
print "<nil>\n";
printf "[%s]\n", join q{ }, map { sprintf '%.4f', $_ } @d;
```

```text
<nil>
[1.0000 0.0000 -1.0000 1.0000]
```

- **Method:** It solves a cyclic tridiagonal system of equations for the slopes.

### `bilinear`

- **In plain words:** Tells you the height of a surface at one point when you know the heights on a grid. It is simple and fast, and the surface has creases.

- **Call:** `bilinear($x, $y, $z, $p, $extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | any unit | the knots in the first direction | at least 2, finite, increasing |
| `y` | array reference of numbers | any unit | the knots in the second direction | at least 2, finite, increasing |
| `z` | array reference of numbers | any unit | the values, row by row: entry `i*ny + j` is the value at x number i and y number j | `nx*ny` finite numbers |
| `p` | array reference of 2 numbers | grid units | the point: x, then y | finite |
| `extrapolate` | integer (0 or 1) | none | what to do for a point outside the knots | the error rule or the end piece rule |

- **Result:** A hash with the keys `value`, `dx` and `dy`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than the function needs. Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: A list has the wrong length. Give each list the length that the error shows.
  - `Math::RiceMath::Interp::Error::OutsideGrid`: The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `Math::RiceMath::Interp::Error::OutOfRange`: A result is too large for the number type. Scale the data, or use double precision.
  - `Math::RiceMath::Interp::Error::InvalidInput`: The point `p` is NaN or infinite. Give a finite point.
- **Single precision:** `bilinear_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(bilinear);

my $v = bilinear( [ 0, 1 ], [ 0, 1 ], [ 0, 1, 1, 2 ], [ 0.5, 0.5 ], 0 );
print "<nil>\n";
printf "[%s]\n", join q{ }, map { sprintf '%.4f', $_ } @{$v}{qw(value dx dy)};
```

```text
<nil>
[1.0000 1.0000 1.0000]
```

- **Method:** It does linear interpolation in one direction, then in the other.

### `bicubic_slopes`

- **In plain words:** Makes the slopes that `bicubic` needs. Call it once for each grid.

- **Call:** `bicubic_slopes($x, $y, $z, $work, $slopes)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | any unit | the knots in the first direction | at least 2, finite, increasing |
| `y` | array reference of numbers | any unit | the knots in the second direction | at least 2, finite, increasing |
| `z` | array reference of numbers | any unit | the values, row by row: entry `i*ny + j` is the value at x number i and y number j | `nx*ny` finite numbers |
| `work` | array reference (scratch) | none | a buffer for temporary numbers | at least 3 times the larger of `len(x)` and `len(y)` |
| `slopes` | array reference (filled or read) | z unit per grid unit | an output list that the function fills: all slopes in x, then all slopes in y, then all cross slopes | exactly 3*`nx`*`ny` numbers |

- **Result:** `undef`. The slopes are in `$slopes`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than the function needs. Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: A list has the wrong length. Give each list the length that the error shows.
  - `Math::RiceMath::Interp::Error::BufferTooShort`: A buffer is shorter than the function needs. Make the buffer as long as the error shows.
  - `Math::RiceMath::Interp::Error::OutOfRange`: A result is too large for the number type. Scale the data, or use double precision.
- **Single precision:** `bicubic_slopes_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(bicubic_slopes);

my @x = ( 0, 1, 2 );
my @y = ( 0, 1, 2 );
my @z = ( 0, 0, 0, 0, 1, 2, 0, 2, 4 );
my @work = (0) x 9;
my @slopes = (0) x 27;
bicubic_slopes( \@x, \@y, \@z, \@work, \@slopes );
print "<nil>\n";
printf "[%s]\n", join q{ }, map { sprintf '%.4f', $_ } @slopes[ 0 .. 8 ];
```

```text
<nil>
[0.0000 1.0000 2.0000 0.0000 1.0000 2.0000 0.0000 1.0000 2.0000]
```

- **Method:** It fits a not-a-knot cubic spline along each row and each column.

### `bicubic`

- **In plain words:** Tells you the height of a smooth surface at one point when you know the heights on a grid. Use it when a surface with creases is not good enough.

- **Call:** `bicubic($x, $y, $z, $slopes, $p, $extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | any unit | the knots in the first direction | at least 2, finite, increasing |
| `y` | array reference of numbers | any unit | the knots in the second direction | at least 2, finite, increasing |
| `z` | array reference of numbers | any unit | the values, row by row: entry `i*ny + j` is the value at x number i and y number j | `nx*ny` finite numbers |
| `slopes` | array reference (filled or read) | z unit per grid unit | the numbers that `bicubic_slopes` made for the same grid | 3*`nx`*`ny` numbers |
| `p` | array reference of 2 numbers | grid units | the point: x, then y | finite |
| `extrapolate` | integer (0 or 1) | none | what to do for a point outside the knots | the error rule or the end piece rule |

- **Result:** A hash with the keys `value`, `dx` and `dy`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: A grid has fewer knots than the function needs. Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: A list has the wrong length. Give each list the length that the error shows.
  - `Math::RiceMath::Interp::Error::OutsideGrid`: The point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `Math::RiceMath::Interp::Error::OutOfRange`: A result is too large for the number type. Scale the data, or use double precision.
  - `Math::RiceMath::Interp::Error::InvalidInput`: The point `p` is NaN or infinite. Give a finite point.
- **Single precision:** `bicubic_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(bicubic bicubic_slopes);

my @x = ( 0, 1, 2 );
my @y = ( 0, 1, 2 );
my @z = ( 0, 0, 0, 0, 1, 2, 0, 2, 4 );
my @work = (0) x 9;
my @slopes = (0) x 27;
bicubic_slopes( \@x, \@y, \@z, \@work, \@slopes );
my $v = bicubic( \@x, \@y, \@z, \@slopes, [ 0.5, 1.5 ], 0 );
print "<nil>\n";
printf "[%s]\n", join q{ }, map { sprintf '%.4f', $_ } @{$v}{qw(value dx dy)};
```

```text
<nil>
[0.7500 1.5000 0.5000]
```

- **Method:** It evaluates a cubic patch (a small surface piece) built from the values and the slopes at the four corners of the cell.

### `linear_values_sorted`

- **In plain words:** Gives you the values of a `Linear` curve at many points that are already in order.

- **Call:** `linear_values_sorted($x, $y, $t, $extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | any unit | the knots | at least 2, finite, increasing |
| `y` | array reference of numbers | any unit | the value at each knot | same length as `x`, finite |
| `t` | array reference of numbers | same unit as `x` | the points to evaluate | sorted, ascending |
| `extrapolate` | integer (0 or 1) | none | what to do for a point outside the knots | 0 rejects it, 1 continues the end piece |

- **Result:** An array reference with one value for each point, in the unit of `y`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: There are fewer than 2 knots. Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: A list has the wrong length. Give each list the length that the error shows.
  - `Math::RiceMath::Interp::Error::OutsideGrid`: A point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `Math::RiceMath::Interp::Error::InvalidInput`: The points are not in ascending order, or a point is NaN. Sort the points.
- **Single precision:** `linear_values_sorted_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(linear_values_sorted);

my $v = linear_values_sorted( [ 0, 1, 2 ], [ 0, 1, 4 ], [ 0.5, 1.5 ], 0 );
printf "[%s]\n", join q{ }, map { sprintf '%.4f', $_ } @{$v};
```

```text
[0.5000 2.5000]
```

- **Method:** It joins the points with straight lines and evaluates all points in one pass.

### `cubic_values_sorted`

- **In plain words:** Gives you the values of a `PiecewiseCubic` curve at many points that are already in order.

- **Call:** `cubic_values_sorted($x, $y, $d, $t, $extrapolate)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | any unit | the knots | at least 2, finite, increasing |
| `y` | array reference of numbers | any unit | the value at each knot | same length as `x`, finite |
| `d` | array reference of numbers | y unit per x unit | the slope at each knot, for example from `pchip_slopes` | same length as `x`, finite |
| `t` | array reference of numbers | same unit as `x` | the points to evaluate | sorted, ascending |
| `extrapolate` | integer (0 or 1) | none | what to do for a point outside the knots | 0 rejects it, 1 continues the end piece |

- **Result:** An array reference with one value for each point, in the unit of `y`.
- **Errors:**
  - `Math::RiceMath::Interp::Error::TooFewPoints`: There are fewer than 2 knots. Give more knots.
  - `Math::RiceMath::Interp::Error::NotIncreasing`: A knot is not larger than the knot before it. Sort the knots and remove repeated knots.
  - `Math::RiceMath::Interp::Error::NotFinite`: A number is NaN (not a number) or infinite. Replace or remove the number at the index that the error shows.
  - `Math::RiceMath::Interp::Error::LengthMismatch`: A list has the wrong length. Give each list the length that the error shows.
  - `Math::RiceMath::Interp::Error::OutsideGrid`: A point is outside the knots and the rule is the error rule. Move the point inside the knots, or use the end piece rule.
  - `Math::RiceMath::Interp::Error::InvalidInput`: The points are not in ascending order, or a point is NaN. Sort the points.
- **Single precision:** `cubic_values_sorted_f32` takes the same arguments and computes in single precision.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(cubic_values_sorted);

my $v = cubic_values_sorted( [ 0, 1, 2 ], [ 0, 1, 4 ], [ 0, 2, 4 ], [ 0.5, 1.5 ], 0 );
printf "[%s]\n", join q{ }, map { sprintf '%.4f', $_ } @{$v};
```

```text
[0.2500 2.2500]
```

- **Method:** It evaluates the cubic piece (Hermite form) from the values and slopes at the knots, in one pass.

## Rational interpolation without poles

**In plain words:** A Floater-Hormann curve passes through your points and has no pole, for any spacing of the points. Make the weights once from the knots `x` (strictly increasing, in one unit) and the degree `d` (a whole number from 0 to n - 1; 3 is a good start). Then read the value or the first derivative at a point `t` (the unit of `x`). The value has the unit of `y`; the derivative has the unit of `y` per unit of `x`; the weights have no unit. A point `t` outside the knots is an `outside_grid` error unless you ask to extrapolate; `d` above n - 1 or vectors of different length are errors too.

| Call | Result |
|---|---|
| `floater_hormann_weights($x, $d)` | array reference of n weights |
| `barycentric_rational_eval($x, $y, $w, $t, $ext)` | the value at `$t` |
| `barycentric_rational_derivative($x, $y, $w, $t, $ext)` | the first derivative at `$t` |
| `floater_hormann($x, $y, $d, $t, $ext)` | the value at `$t`, weights made inside |

6.250000
```perl
use Math::RiceMath::Interp::Splines qw(floater_hormann);
printf "%.6f\n", floater_hormann( [ 0 .. 4 ], [ 0, 1, 4, 9, 16 ], 4, 2.5, 0 );
```

**Example:**

Each name has a `_f32` version. `$ext` is 0 (error outside the knots) or 1 (continue the formula). The functions are in `Math::RiceMath::Interp::Splines`.

```text
Errors die with an exception of the error kind. The tests are in `perl/t/31-rational.t`.
```

## Errors

A nonzero C status throws an object of the class `Math::RiceMath::Interp::Error::<Kind>`. It is a subclass of `Math::RiceMath::Interp::Error`.
The kinds are `TooFewPoints`, `NotIncreasing`, `NotFinite`, `LengthMismatch`, `BufferTooShort`, `InvalidInput`, `OutsideGrid`, `OutOfRange`, `NullPointer`, `Panic`, `UnknownError` and `LibraryNotFound`.

The object has these fields, each read with a method of the same name:

- `status`: the number of the C status.
- `kind`: the number of the kind.
- `kind_name`: the name of the kind.
- `field`: the name of the input that is wrong (for example `x`).
- `reason`: a short text.
- `position`: the position of the argument.
- `expected`, `found`: the lengths, for a length error.
- `index`: the index of the bad entry, when there is one.
- `expected_value`, `found_value`: the numbers, when there are some.
- `message`: a text of the kind, the field and the reason. The object turns into this text in a string.

Catch it with `eval`, and test its class with `->isa`:

```perl
use strict;
use warnings;
use Math::RiceMath::Interp qw(check_grid);

if ( !eval { check_grid( 'x', [ 0, 2, 1 ], 2 ); 1 } ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Interp::Error::NotIncreasing') ) {
        print 'class: ', ref $error, "\n";
    }
}
```

```text
class: Math::RiceMath::Interp::Error::NotIncreasing
```

## Number types

- A number is a Perl number. The functions without a suffix compute in double precision (about 16 digits).
- The functions with the suffix `_f32` round the inputs to single precision (about 7 digits) and compute in single precision.
- A list is an array reference. A slope function writes into the array reference that you give.
- `extrapolate` is `0` (give an error for a point outside the knots) or `1` (continue the end piece).

## Accuracy

The tests compare each result with a trusted answer. The trusted answers come from exact fractions and from a second calculation with 60 digits.
The comparison covers 5,872 test rows. About 940 of them must give an error.
The largest error that was measured is 0.1254 (double precision) and 0.1215 (single precision) of the allowed error. A value of 1 or less passes.
These numbers hold for the Rust code. The allowed error is set for each test row: it is not one limit for all inputs.

## Release notes

- The Perl module is on CPAN: install it with `cpanm Math::RiceMath::Interp`. See Install.
- Version 0.1.2 has new pages: each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- Version 0.1.1 has all 11 functions, each in double and single precision, and the exception classes of the Errors section.
The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-interp/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-interp/issues).

## Finite differences, uncertainty, grids, scattered points and AAA

The module `Math::RiceMath::Interp::Extra` has these functions, each with a double and a `_f32` version: `aaa_fit`, `aaa_eval`, `fd_weights`, `fd_weights_all_orders`, `fd_stencil_uniform`, `derivative_sampled`, `derivative_at`, `derivative_sampled_u`, `derivative_at_u`, `noise_gain`, `influence_weights_linear`, `influence_weights_cubic`, `linear_u`, `linear_u_cov`, `linear_u_xq`, `covariance_between_linear`, `cubic_u`, `cubic_u_cov`, `cubic_u_xq`, `covariance_between_cubic`, `pchip_u`, `pchip_u_xq`, `akima_u`, `akima_u_xq`, `linear_eval`, `linear_integral`, `cubic_eval`, `cubic_integral`, `linear_nd`, `linear_nd_grad`, `nearest_nd`, `linear3`, `tricubic_slopes`, `tricubic`, `rbf_fit`, `rbf_value` and `idw_value`.

Arrays are array references. The module makes the output and work arrays. A function with an uncertainty returns a hash reference with `value` and `uncertainty`. The `pchip_u` and `akima_u` functions also return `rule_switch`. A wrong input throws a `Math::RiceMath::Interp::Error::*` object. The C functions that only give a length (`aaa_work_len`, `rbf_coef_len`, `rbf_tail_len`, `rbf_work_len`, `tricubic_slopes_len`, `bspline_work_len`, `smoothing_spline_work_len`) have no Perl function, because the module sizes the arrays. The status-name functions (`error_kind`, `error_kind_name`, `status_name`) have no Perl function, because every error is an exception object.

`perl/t/40-extra.t` reads the C header and fails when a function is not in Perl. It replays `tests/aaa_data` and `tests/fd_weights_data` and tests invalid inputs.

```perl
use Math::RiceMath::Interp::Extra qw(fd_weights);
my $w = fd_weights( 0, [ -1, 0, 1 ], 1 );    # -0.5, 0, 0.5
```

## B-splines and smoothing splines

The module `Math::RiceMath::Interp::Splines` has the 13 spline functions, each with a double and a `_f32` version: `bspline_basis`, `bspline_basis_derivs`, `bspline_value`, `bspline_derivative`, `bspline_integral`, `bspline_insert_knot`, `bspline_interpolate_knots`, `bspline_interpolate`, `bspline_interpolate_end`, `bspline_least_squares`, `smoothing_spline_lambda`, `smoothing_spline_sse` and `smoothing_spline_gcv`.
Arrays are array references. A function returns its result, or a list of array references (knots, coefficients). The smoothing functions return a hash reference with `fit`, `slopes`, `lambda`, `edf` and `sse`. A wrong input throws a `Math::RiceMath::Interp::Error::*` object, for example `InvalidInput` for a degree above 7.
`perl/t/30-splines.t` replays `tests/bspline_data` and `tests/smoothing_data` and tests three invalid inputs.

```perl
use Math::RiceMath::Interp::Splines qw(bspline_value);
print bspline_value( [ 0, 0, 1, 1 ], [ 0, 1 ], 1, 0.25 ), "\n";    # 0.25
```

## Technical notes

- The module calls the C library of [docs/c-api.md](https://github.com/ricemath/ricemath-interp/blob/main/docs/c-api.md) through `FFI::Platypus`. It has no compiler step and no second copy of the numeric code, so a result is the result of the Rust core.
- A nonzero C status becomes an exception object of a class `Math::RiceMath::Interp::Error::<Kind>`.
- Sizes of the buffers: `d` is n, `work` is n (cubic), 2*n (periodic) or 3*max(nx,ny) (bicubic). Bicubic slopes use 3*nx*ny entries in the zx, zy and zxy blocks, and `z` is row-major.
- The gate `tools/gate.sh` runs `perl -c`, `podchecker`, `perlcritic` (severity 3, `perl/.perlcriticrc`), `perltidy` and `prove -r perl/t`.
- A policy is switched off for one line only, with this syntax: `## no critic (Policy::Name) -- reason`. The gate refuses a `## no critic` line without a policy name and a reason.
- The script `perl/examples/example.pl` is the first program of the Quick start. The tests in `perl/t/20-docs.t` and `perl/t/22-pages.t` run the examples of this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-interp/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
