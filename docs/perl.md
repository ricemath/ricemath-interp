# Perl binding

## Status

The dist `Math::RiceMath::Interp` in `perl/` is not on CPAN: there is no upload.
It is used from a checkout of this repository.

## Why this route

The module calls the C library of [docs/c-api.md](c-api.md) through `FFI::Platypus`.
It has no compiler step and no second copy of the numeric code, so a result is the result of the Rust core.

## Setup

1. Build the C library: `cargo build --release -p ricemath-interp-capi`. This writes `target/release/libricemath_interp_capi.so` (`.dylib` or `.dll` on other systems).
2. Install `FFI::Platypus` (version 2.00 or later) and, for the tests, `Test2::V0`.
3. Put the module on the path: `perl -Iperl/lib`.
4. To load the library from another place, set `RICEMATH_INTERP_LIB` to its full path.

If the library is not found, a call throws `Math::RiceMath::Interp::Error::LibraryNotFound`.

## API

Every function has a double precision name and a single precision name with the suffix `_f32`.
Arrays and points are array references. `end` of a cubic spline is a hash with `kind` (0 not-a-knot, 1 natural, 2 clamped, 3 second derivative), `left` and `right`.
`extrapolate` is 0 (error) or 1 (end piece).
A slope call writes its result into the array `d` (or `slopes`) that the caller gives.

| Function (f64, f32) | Arguments | Result |
|---|---|---|
| `check_grid`, `check_grid_f32` | `$name, $x, $min_points` | `undef` |
| `check_values`, `check_values_f32` | `$name, $v, $len` | `undef` |
| `find_interval`, `find_interval_f32` | `$x, $t` | index |
| `akima_slopes`, `akima_slopes_f32` | `$x, $y, $d` | `undef`, `$d` is filled |
| `makima_slopes`, `makima_slopes_f32` | `$x, $y, $d` | `undef`, `$d` is filled |
| `pchip_slopes`, `pchip_slopes_f32` | `$x, $y, $d` | `undef`, `$d` is filled |
| `periodic_spline_slopes`, `periodic_spline_slopes_f32` | `$x, $y, $work, $d` | `undef`, `$d` is filled |
| `cubic_spline_slopes`, `cubic_spline_slopes_f32` | `$x, $y, $end, $work, $d` | `undef`, `$d` is filled |
| `bilinear`, `bilinear_f32` | `$x, $y, $z, $p, $extrapolate` | hash with `value`, `dx`, `dy` |
| `bicubic_slopes`, `bicubic_slopes_f32` | `$x, $y, $z, $work, $slopes` | `undef`, `$slopes` is filled |
| `bicubic`, `bicubic_f32` | `$x, $y, $z, $slopes, $p, $extrapolate` | hash with `value`, `dx`, `dy` |

Size `d` to n, `work` to n (cubic), 2*n (periodic) or 3*max(nx,ny) (bicubic).
Bicubic slopes use 3*nx*ny entries in the zx, zy and zxy blocks; `z` is row-major.

## Errors

A nonzero C status throws an object of the class `Math::RiceMath::Interp::Error::<Kind>`, a subclass of `Math::RiceMath::Interp::Error`.
The kinds are `TooFewPoints`, `NotIncreasing`, `NotFinite`, `LengthMismatch`, `BufferTooShort`, `InvalidInput`, `OutsideGrid`, `OutOfRange`, `NullPointer`, `Panic`, `UnknownError` and `LibraryNotFound`.
The object has the accessors `status`, `kind`, `kind_name`, `field`, `reason`, `position`, `expected`, `found`, `index`, `expected_value`, `found_value` and `message`.
Catch it with `eval` and test it with `->isa`.

## Lint and tests

The gate `tools/gate.sh` has these Perl steps: `perl -c` and `podchecker`, `perlcritic` (severity 3, `perl/.perlcriticrc`), `perltidy` (no change with `perl/.perltidyrc`) and `prove -r perl/t`.
A policy is switched off for one line only, with this syntax:

```text
## no critic (Policy::Name) -- reason
```

The gate refuses a `## no critic` line without a policy name and a reason.

## Example

The script `perl/examples/example.pl`:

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
