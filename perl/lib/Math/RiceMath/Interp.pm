package Math::RiceMath::Interp;
use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Interp::FFI;
our $VERSION = 'v0.1.1';
our @EXPORT_OK;
my @table = map { [ $_->[0], "rm_interp_$_->[0]", join q{ }, @{$_}[ 1 .. $#{$_} ] ] }
    map { [ split /:/msx, $_ ] }
    qw(check_grid:name:x:min_points check_values:name:v:len find_interval:x:t
    akima_slopes:x:y:d makima_slopes:x:y:d pchip_slopes:x:y:d
    periodic_spline_slopes:x:y:work:d cubic_spline_slopes:x:y:end:work:d
    bilinear:x:y:z:p:extrapolate bicubic_slopes:x:y:z:work:slopes
    bicubic:x:y:z:slopes:p:extrapolate);

for my $row (@table) {
    for my $single ( 0, 1 ) {
        my $name = $row->[0] . ( $single ? '_f32' : q{} );
        push @EXPORT_OK, $name;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the fixed public function table.
        *{$name} = sub { return Math::RiceMath::Interp::FFI::invoke( $row, $single, @_ ) };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Interp - Interpolation slopes and surface values from tabulated data

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Interp qw(check_grid pchip_slopes bilinear);

    my @x = ( 0, 1, 2, 3 );
    my @y = ( 1, 3, 5, 7 );
    check_grid( 'x', \@x, 2 );
    my @d = (0) x 4;
    pchip_slopes( \@x, \@y, \@d );
    print 'slopes: ', join( q{ }, @d ), "\n";
    my $surface = bilinear( [ 0, 1 ], [ 0, 1 ], [ 0, 1, 1, 2 ], [ 0.5, 0.5 ], 0 );
    printf "value %.4f dx %.4f dy %.4f\n", @{$surface}{qw(value dx dy)};

The output lines are C<slopes: 2 2 2 2> and
C<value 1.0000 dx 1.0000 dy 1.0000>.

=head1 DESCRIPTION

Interpolation finds values between known data points. This module calculates
PCHIP, Akima, modified Akima, cubic spline and periodic spline slopes in one
dimension. It also calculates bilinear and bicubic surface values and their
first derivatives on a rectangular grid.

The module calls the verified Rust core through the C shared library
C<ricemath-interp-capi> with L<FFI::Platypus>. It has no second copy of the
numeric code. Prebuilt libraries are at
L<https://github.com/ricemath/ricemath-interp/releases>.
Set C<RICEMATH_INTERP_LIB> to load a library from a specific path.

This Perl API has no Linear or PiecewiseCubic objects. It has no 1-D curve
evaluation, integral or sorted batch functions.

=head1 INSTALLATION

Use Perl 5.20 or later and L<FFI::Platypus> 2.00 or later.
Install the prebuilt C<ricemath-interp-capi> shared library from
L<https://github.com/ricemath/ricemath-interp/releases>.
Put it in a system library directory.
Or set C<RICEMATH_INTERP_LIB> to its full path.
Then install the Perl module:

    cpanm Math::RiceMath::Interp

The native library name is C<libricemath_interp_capi.so> on Linux,
C<libricemath_interp_capi.dylib> on macOS, and
C<ricemath_interp_capi.dll> or C<libricemath_interp_capi.dll> on Windows.
A missing library throws C<Math::RiceMath::Interp::Error::LibraryNotFound>
when you call a function. Loading the Perl module alone does not load it.
The module has no compiler step. Tests use L<Test2::V0>.

=head1 EXPORTS

Nothing is exported by default. Select names from C<@EXPORT_OK>:

    use Math::RiceMath::Interp qw(check_grid pchip_slopes);

Every function below is in C<@EXPORT_OK>. Each name without a suffix computes
in double precision. Each C<_f32> name computes in single precision.
You can also use the full name, such as
C<Math::RiceMath::Interp::check_grid('x', [0, 1], 2)>.

=head1 FUNCTIONS

Arrays are array references. Allocate output and work arrays before the call.
A work array holds temporary numbers. Its contents after a call are not results.
Checks and slope functions return C<undef> on success.
Slope functions fill the output array that you supply.

Use finite, strictly increasing knots. A finite number is neither NaN nor
infinite. Use consistent physical units. A 1-D slope has value units per
coordinate unit. In 2-D, C<dx> and C<dy> have surface-value units per axis unit.
Indices start at zero.

The error names below are classes under C<Math::RiceMath::Interp::Error::>.
Every function can throw C<LibraryNotFound>.
See L</ERRORS> for the exception fields and C-level failures.

=head2 check_grid

Tells you if a list of knots is good to use.

    check_grid($name, $x, $min_points)

C<$name> is text for the error field. C<$x> is an array reference of knots.
C<$min_points> is a nonnegative whole-number count passed as C<size_t>.
The function checks the count, then finiteness and strict increase.
It returns C<undef> and changes no input.

Calculation uses double precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>.

Example (import the function names used here):

    check_grid( 'x', [ 0, 1, 2, 3 ], 2 );

=head2 check_grid_f32

Tells you if a list of knots is good to use.

    check_grid_f32($name, $x, $min_points)

C<$name> is text for the error field. C<$x> is an array reference of knots.
C<$min_points> is a nonnegative whole-number count passed as C<size_t>.
The function checks the count, then finiteness and strict increase.
It returns C<undef> and changes no input.

Inputs are rounded to single precision. Calculation uses single precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>.

Example (import the function names used here):

    check_grid_f32( 'x', [ 0, 1, 2, 3 ], 2 );

=head2 check_values

Tells you if a list of values has the required length and finite entries.

    check_values($name, $v, $len)

C<$name> is text for the error field. C<$v> is an array reference of numbers.
C<$len> is the required nonnegative whole-number length.
It checks length before finiteness. It returns C<undef> and changes no input.

Calculation uses double precision.
Errors: C<LengthMismatch>. C<NotFinite>.

Example (import the function names used here):

    check_values( 'y', [ 0, 1, 4, 9 ], 4 );

=head2 check_values_f32

Tells you if a list of values has the required length and finite entries.

    check_values_f32($name, $v, $len)

C<$name> is text for the error field. C<$v> is an array reference of numbers.
C<$len> is the required nonnegative whole-number length.
It checks length before finiteness. It returns C<undef> and changes no input.

Inputs are rounded to single precision. Calculation uses single precision.
Errors: C<LengthMismatch>. C<NotFinite>.

Example (import the function names used here):

    check_values_f32( 'y', [ 0, 1, 4, 9 ], 4 );

=head2 find_interval

Finds the piece of the knot list that holds a point.

    find_interval($x, $t)

C<$x> is an array reference of knots. Supply a valid grid and a finite
numeric point C<$t>. The core does not validate them here.
It returns an integer piece index. An interior knot selects the piece on its
right. Points outside the grid select the first or last piece.
Fewer than two knots give index zero.

Calculation uses double precision.
Errors: C<LengthMismatch> if C<$x> is not an array reference.
There are no core calculation errors.

Example (import the function names used here):

    my $i = find_interval( [ 0, 1, 2, 3 ], 1.5 );
    print "$i\n";

=head2 find_interval_f32

Finds the piece of the knot list that holds a point.

    find_interval_f32($x, $t)

C<$x> is an array reference of knots. Supply a valid grid and a finite
numeric point C<$t>. The core does not validate them here.
It returns an integer piece index. An interior knot selects the piece on its
right. Points outside the grid select the first or last piece.
Fewer than two knots give index zero.

Inputs are rounded to single precision. Calculation uses single precision.
Errors: C<LengthMismatch> if C<$x> is not an array reference.
There are no core calculation errors.

Example (import the function names used here):

    my $i = find_interval_f32( [ 0, 1, 2, 3 ], 1.5 );
    print "$i\n";

=head2 pchip_slopes

Makes slopes that preserve monotone data without overshoot.

    pchip_slopes($x, $y, $d)

C<$x> has at least two finite, strictly increasing knots.
C<$y> has one finite value per knot. C<$d> has exactly C<n> entries,
where C<n> is the length of C<$x>. Both are array references.
The function returns C<undef> and writes one slope per knot into C<$d>.

Calculation uses double precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>.

Example (import the function names used here):

    my @d = (0) x 4;
    pchip_slopes( [ 0, 1, 2, 3 ], [ 0, 1, 4, 9 ], \@d );
    print join( q{ }, @d ), "\n";

=head2 pchip_slopes_f32

Makes slopes that preserve monotone data without overshoot.

    pchip_slopes_f32($x, $y, $d)

C<$x> has at least two finite, strictly increasing knots.
C<$y> has one finite value per knot. C<$d> has exactly C<n> entries,
where C<n> is the length of C<$x>. Both are array references.
The function returns C<undef> and writes one slope per knot into C<$d>.

Inputs are rounded to single precision. Calculation uses single precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>.

Example (import the function names used here):

    my @d = (0) x 4;
    pchip_slopes_f32( [ 0, 1, 2, 3 ], [ 0, 1, 4, 9 ], \@d );
    print join( q{ }, @d ), "\n";

=head2 akima_slopes

Makes slopes from local changes in the data with the Akima weights.

    akima_slopes($x, $y, $d)

C<$x> has at least two finite, strictly increasing knots.
C<$y> has one finite value per knot. C<$d> has exactly C<n> entries,
where C<n> is the length of C<$x>. Both are array references.
The function returns C<undef> and writes one slope per knot into C<$d>.

Calculation uses double precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>.

Example (import the function names used here):

    my @d = (0) x 4;
    akima_slopes( [ 0, 1, 2, 3 ], [ 0, 1, 4, 9 ], \@d );
    print join( q{ }, @d ), "\n";

=head2 akima_slopes_f32

Makes slopes from local changes in the data with the Akima weights.

    akima_slopes_f32($x, $y, $d)

C<$x> has at least two finite, strictly increasing knots.
C<$y> has one finite value per knot. C<$d> has exactly C<n> entries,
where C<n> is the length of C<$x>. Both are array references.
The function returns C<undef> and writes one slope per knot into C<$d>.

Inputs are rounded to single precision. Calculation uses single precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>.

Example (import the function names used here):

    my @d = (0) x 4;
    akima_slopes_f32( [ 0, 1, 2, 3 ], [ 0, 1, 4, 9 ], \@d );
    print join( q{ }, @d ), "\n";

=head2 makima_slopes

Makes slopes with modified Akima weights to reduce overshoot on flat parts.

    makima_slopes($x, $y, $d)

C<$x> has at least two finite, strictly increasing knots.
C<$y> has one finite value per knot. C<$d> has exactly C<n> entries,
where C<n> is the length of C<$x>. Both are array references.
The function returns C<undef> and writes one slope per knot into C<$d>.

Calculation uses double precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>.

Example (import the function names used here):

    my @d = (0) x 4;
    makima_slopes( [ 0, 1, 2, 3 ], [ 0, 1, 4, 9 ], \@d );
    print join( q{ }, @d ), "\n";

=head2 makima_slopes_f32

Makes slopes with modified Akima weights to reduce overshoot on flat parts.

    makima_slopes_f32($x, $y, $d)

C<$x> has at least two finite, strictly increasing knots.
C<$y> has one finite value per knot. C<$d> has exactly C<n> entries,
where C<n> is the length of C<$x>. Both are array references.
The function returns C<undef> and writes one slope per knot into C<$d>.

Inputs are rounded to single precision. Calculation uses single precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>.

Example (import the function names used here):

    my @d = (0) x 4;
    makima_slopes_f32( [ 0, 1, 2, 3 ], [ 0, 1, 4, 9 ], \@d );
    print join( q{ }, @d ), "\n";

=head2 cubic_spline_slopes

Makes slopes for a cubic spline with a selected rule at each end.

    cubic_spline_slopes($x, $y, $end, $work, $d)

C<$x> has at least two finite, strictly increasing knots.
C<$y> has one finite value per knot. C<$d> has exactly C<n> entries,
where C<n> is the length of C<$x>. Both are array references.
The function returns C<undef> and writes one slope per knot into C<$d>.
C<$work> is an array reference with at least C<n> entries.
C<$end> is a hash reference with C<kind>, C<left> and C<right>.
Kind 0 means not-a-knot. Kind 1 means natural (zero second derivatives).
Kind 2 uses the supplied left and right first derivatives.
Kind 3 uses the supplied left and right second derivatives.
For kinds 2 and 3, both end values must be finite.
Not-a-knot uses a line for two knots and a parabola for three knots.

Calculation uses double precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>. C<BufferTooShort>. C<InvalidInput>.

Example (import the function names used here):

    my @d = (0) x 4;
    my @work = (0) x 4;
    cubic_spline_slopes( [ 0, 1, 2, 3 ], [ 0, 1, 4, 9 ],
        { kind => 1, left => 0, right => 0 }, \@work, \@d );
    print join( q{ }, @d ), "\n";

=head2 cubic_spline_slopes_f32

Makes slopes for a cubic spline with a selected rule at each end.

    cubic_spline_slopes_f32($x, $y, $end, $work, $d)

C<$x> has at least two finite, strictly increasing knots.
C<$y> has one finite value per knot. C<$d> has exactly C<n> entries,
where C<n> is the length of C<$x>. Both are array references.
The function returns C<undef> and writes one slope per knot into C<$d>.
C<$work> is an array reference with at least C<n> entries.
C<$end> is a hash reference with C<kind>, C<left> and C<right>.
Kind 0 means not-a-knot. Kind 1 means natural (zero second derivatives).
Kind 2 uses the supplied left and right first derivatives.
Kind 3 uses the supplied left and right second derivatives.
For kinds 2 and 3, both end values must be finite.
Not-a-knot uses a line for two knots and a parabola for three knots.

Inputs are rounded to single precision. Calculation uses single precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>. C<BufferTooShort>. C<InvalidInput>.

Example (import the function names used here):

    my @d = (0) x 4;
    my @work = (0) x 4;
    cubic_spline_slopes_f32( [ 0, 1, 2, 3 ], [ 0, 1, 4, 9 ],
        { kind => 1, left => 0, right => 0 }, \@work, \@d );
    print join( q{ }, @d ), "\n";

=head2 periodic_spline_slopes

Makes slopes for data that repeat and join smoothly at the ends.

    periodic_spline_slopes($x, $y, $work, $d)

C<$x> has at least three finite, strictly increasing knots.
C<$y> has C<n> finite entries. Its first and last values must be exactly equal.
C<$d> has exactly C<n> entries. C<$work> has at least C<2*n> entries.
All four arguments are array references. The function returns C<undef>.
It writes slopes into C<$d>. The period is the last knot minus the first.
Periodic end conditions do not make evaluation points wrap.

Calculation uses double precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>. C<BufferTooShort>. C<InvalidInput>.

Example (import the function names used here):

    my @d = (0) x 4;
    my @work = (0) x 8;
    periodic_spline_slopes( [ 0, 1, 2, 3 ], [ 0, 1, 0, 0 ], \@work, \@d );
    print join( q{ }, @d ), "\n";

=head2 periodic_spline_slopes_f32

Makes slopes for data that repeat and join smoothly at the ends.

    periodic_spline_slopes_f32($x, $y, $work, $d)

C<$x> has at least three finite, strictly increasing knots.
C<$y> has C<n> finite entries. Its first and last values must be exactly equal.
C<$d> has exactly C<n> entries. C<$work> has at least C<2*n> entries.
All four arguments are array references. The function returns C<undef>.
It writes slopes into C<$d>. The period is the last knot minus the first.
Periodic end conditions do not make evaluation points wrap.

Inputs are rounded to single precision. Calculation uses single precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>. C<BufferTooShort>. C<InvalidInput>.

Example (import the function names used here):

    my @d = (0) x 4;
    my @work = (0) x 8;
    periodic_spline_slopes_f32( [ 0, 1, 2, 3 ], [ 0, 1, 0, 0 ], \@work, \@d );
    print join( q{ }, @d ), "\n";

=head2 bilinear

Finds a surface value and its slopes with bilinear interpolation.

    bilinear($x, $y, $z, $p, $extrapolate)

C<$x> and C<$y> are array references with at least two finite, strictly
increasing knots each. Their lengths are C<nx> and C<ny>.
C<$z> has exactly C<nx*ny> finite entries in row order.
Entry C<i*ny+j> is the value at C<($x-E<gt>[i], $y-E<gt>[j])>.
C<$p> is an array reference of two finite numbers: x, then y.
C<$extrapolate> is 0 to reject an outside point, or 1 to extend the end piece.
The result is a hash reference with keys C<value>, C<dx> and C<dy>.
Each entry is numeric.
These are the surface value and its two first derivatives.

Calculation uses double precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>. C<OutsideGrid>. C<InvalidInput>.

Example (import the function names used here):

    my $v = bilinear( [ 0, 1 ], [ 0, 1 ], [ 0, 1, 1, 2 ], [ 0.5, 0.5 ], 0 );
    printf "%.4f\n", $v->{value};

=head2 bilinear_f32

Finds a surface value and its slopes with bilinear interpolation.

    bilinear_f32($x, $y, $z, $p, $extrapolate)

C<$x> and C<$y> are array references with at least two finite, strictly
increasing knots each. Their lengths are C<nx> and C<ny>.
C<$z> has exactly C<nx*ny> finite entries in row order.
Entry C<i*ny+j> is the value at C<($x-E<gt>[i], $y-E<gt>[j])>.
C<$p> is an array reference of two finite numbers: x, then y.
C<$extrapolate> is 0 to reject an outside point, or 1 to extend the end piece.
The result is a hash reference with keys C<value>, C<dx> and C<dy>.
Each entry is numeric.
These are the surface value and its two first derivatives.

Inputs are rounded to single precision. Calculation uses single precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>. C<OutsideGrid>. C<InvalidInput>.

Example (import the function names used here):

    my $v = bilinear_f32( [ 0, 1 ], [ 0, 1 ], [ 0, 1, 1, 2 ], [ 0.5, 0.5 ], 0 );
    printf "%.4f\n", $v->{value};

=head2 bicubic_slopes

Makes the node slopes needed for a smooth bicubic surface.

    bicubic_slopes($x, $y, $z, $work, $slopes)

C<$x> and C<$y> are array references with at least two finite, strictly
increasing knots each. Their lengths are C<nx> and C<ny>.
C<$z> has exactly C<nx*ny> finite entries in row order.
Entry C<i*ny+j> is the value at C<($x-E<gt>[i], $y-E<gt>[j])>.
C<$work> is an array reference with at least C<3*max(nx,ny)> entries.
C<$slopes> is an array reference with exactly C<3*nx*ny> entries.
The function returns C<undef>. It fills C<$slopes> with three consecutive
blocks: C<zx>, C<zy>, C<zxy>. Each block has C<nx*ny> entries in row order.
These are the x, y and mixed derivatives. The method fits not-a-knot cubic
splines along each row and column.

Calculation uses double precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>. C<BufferTooShort>.

Example (import the function names used here):

    my @work = (0) x 9;
    my @slopes = (0) x 27;
    bicubic_slopes( [ 0, 1, 2 ], [ 0, 1, 2 ],
        [ 0, 0, 0, 0, 1, 2, 0, 2, 4 ], \@work, \@slopes );

=head2 bicubic_slopes_f32

Makes the node slopes needed for a smooth bicubic surface.

    bicubic_slopes_f32($x, $y, $z, $work, $slopes)

C<$x> and C<$y> are array references with at least two finite, strictly
increasing knots each. Their lengths are C<nx> and C<ny>.
C<$z> has exactly C<nx*ny> finite entries in row order.
Entry C<i*ny+j> is the value at C<($x-E<gt>[i], $y-E<gt>[j])>.
C<$work> is an array reference with at least C<3*max(nx,ny)> entries.
C<$slopes> is an array reference with exactly C<3*nx*ny> entries.
The function returns C<undef>. It fills C<$slopes> with three consecutive
blocks: C<zx>, C<zy>, C<zxy>. Each block has C<nx*ny> entries in row order.
These are the x, y and mixed derivatives. The method fits not-a-knot cubic
splines along each row and column.

Inputs are rounded to single precision. Calculation uses single precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>. C<BufferTooShort>.

Example (import the function names used here):

    my @work = (0) x 9;
    my @slopes = (0) x 27;
    bicubic_slopes_f32( [ 0, 1, 2 ], [ 0, 1, 2 ],
        [ 0, 0, 0, 0, 1, 2, 0, 2, 4 ], \@work, \@slopes );

=head2 bicubic

Finds a smooth surface value and its slopes with a cubic patch.

    bicubic($x, $y, $z, $slopes, $p, $extrapolate)

C<$x> and C<$y> are array references with at least two finite, strictly
increasing knots each. Their lengths are C<nx> and C<ny>.
C<$z> has exactly C<nx*ny> finite entries in row order.
Entry C<i*ny+j> is the value at C<($x-E<gt>[i], $y-E<gt>[j])>.
C<$slopes> has exactly C<3*nx*ny> finite entries. Use the output of
C<bicubic_slopes> for the same grid and values. Its blocks are C<zx>, C<zy>,
and C<zxy>, in that order.
C<$p> is an array reference of two finite numbers: x, then y.
C<$extrapolate> is 0 to reject an outside point, or 1 to extend the end piece.
The result is a hash reference with keys C<value>, C<dx> and C<dy>.
Each entry is numeric.
These are the surface value and its two first derivatives.

Calculation uses double precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>. C<OutsideGrid>. C<InvalidInput>.

Example (import the function names used here):

    my @x = ( 0, 1, 2 );
    my @z = ( 0, 0, 0, 0, 1, 2, 0, 2, 4 );
    my @work = (0) x 9;
    my @slopes = (0) x 27;
    bicubic_slopes( \@x, \@x, \@z, \@work, \@slopes );
    my $v = bicubic( \@x, \@x, \@z, \@slopes, [ 0.5, 1.5 ], 0 );
    printf "%.4f\n", $v->{value};

=head2 bicubic_f32

Finds a smooth surface value and its slopes with a cubic patch.

    bicubic_f32($x, $y, $z, $slopes, $p, $extrapolate)

C<$x> and C<$y> are array references with at least two finite, strictly
increasing knots each. Their lengths are C<nx> and C<ny>.
C<$z> has exactly C<nx*ny> finite entries in row order.
Entry C<i*ny+j> is the value at C<($x-E<gt>[i], $y-E<gt>[j])>.
C<$slopes> has exactly C<3*nx*ny> finite entries. Use the output of
C<bicubic_slopes> for the same grid and values. Its blocks are C<zx>, C<zy>,
and C<zxy>, in that order.
C<$p> is an array reference of two finite numbers: x, then y.
C<$extrapolate> is 0 to reject an outside point, or 1 to extend the end piece.
The result is a hash reference with keys C<value>, C<dx> and C<dy>.
Each entry is numeric.
These are the surface value and its two first derivatives.

Inputs are rounded to single precision. Calculation uses single precision.
Errors: C<TooFewPoints>. C<NotIncreasing>. C<NotFinite>. C<LengthMismatch>. C<OutOfRange>. C<OutsideGrid>. C<InvalidInput>.

Example (import the function names used here):

    my @x = ( 0, 1, 2 );
    my @z = ( 0, 0, 0, 0, 1, 2, 0, 2, 4 );
    my @work = (0) x 9;
    my @slopes = (0) x 27;
    bicubic_slopes_f32( \@x, \@x, \@z, \@work, \@slopes );
    my $v = bicubic_f32( \@x, \@x, \@z, \@slopes, [ 0.5, 1.5 ], 0 );
    printf "%.4f\n", $v->{value};

=head1 ERRORS

A nonzero C status throws an object in a subclass of
L<Math::RiceMath::Interp::Error>. Array lengths are checked before entering C.
No mutable error state is shared between calls.
The classes below use the prefix C<Math::RiceMath::Interp::Error::>.

=over 4

=item C<TooFewPoints>

A grid has fewer knots than required.

=item C<NotIncreasing>

A knot is not greater than its predecessor.

=item C<NotFinite>

An array entry is NaN or infinite.

=item C<LengthMismatch>

An array has the wrong length, or an array argument is not an array reference.

=item C<BufferTooShort>

A work array has fewer entries than required.

=item C<InvalidInput>

An end condition or extrapolation code is invalid. A required end value or
query point is not finite. Periodic endpoint values differ.

=item C<OutsideGrid>

A point is outside a grid and extrapolation is 0.

=item C<OutOfRange>

A computed slope or result is not finite in the selected number type.

=item C<NullPointer>

The C library received a required null pointer.

=item C<Panic>

The C boundary caught a Rust panic.

=item C<UnknownError>

The C library returned an unknown error kind.

=item C<LibraryNotFound>

The native library could not be found. The message gives the library names
and the C<RICEMATH_INTERP_LIB> setting to use.

=item C<Ok>

This class exists in the hierarchy. Success does not throw it.

=back

Each exception has methods with the same names as its fields:

=over 4

=item C<status>, C<kind>, C<kind_name>

The complete C status, numeric error kind and text name of the kind.

=item C<field>, C<reason>, C<position>

The input or result name, reason text and zero-based C argument position.
Position is -1 when the status has no argument position. C<$name> replaces
the error field for C<check_grid> and C<check_values>.

=item C<expected>, C<found>, C<index>

Required and actual lengths, or the index of the invalid entry.
A field is C<undef> when the C detail does not set it.

=item C<expected_value>, C<found_value>

Numeric details when set. Otherwise these methods return C<undef>.

=item C<message>

The exception text. String conversion gives this text too.
C<LibraryNotFound> sets the message only. Its other fields are C<undef>.

=back

Catch an exception with C<eval>. Keep C<$@> before you make another call:

    if ( !eval { check_grid( 'x', [ 0, 2, 1 ], 2 ); 1 } ) {
        my $error = $@;
        if ( ref $error && $error->isa('Math::RiceMath::Interp::Error::NotIncreasing') ) {
            print 'bad knot: ', $error->index, "\n";
        }
    }

=head1 NUMBER TYPES AND ACCURACY

A number is a Perl number. Names without a suffix compute in double precision
(about 16 decimal digits). Names ending in C<_f32> round inputs to single
precision and compute in single precision (about 7 decimal digits).
Array arguments are array references. Results are Perl numbers.

Counts and indices are whole numbers. C<min_points> crosses the C boundary as
C<size_t>. C<len> is used to check an array length in Perl.
Use nonnegative whole numbers for both. Extrapolation and end-condition codes
are integers. The module has no arbitrary-precision integer or exact-rational
interface. A Perl integer used as a coordinate or value is converted to the
selected C floating type. It need not remain exact after that conversion.
Numeric strings use Perl and FFI numeric conversion. There is no separate
string-number parser or string precision guarantee. Supply numeric values.

The tests compare the Rust results with exact fractions and a second
calculation at 60 digits. They cover 5,872 rows. About 940 rows must give an
error. The largest measured fractions of the allowed error are 0.1254 in
double precision and 0.1215 in single precision. A fraction at most 1 passes.
The tolerance is set per row. These measurements are not one error bound for
all inputs. The Perl binding calls the same Rust code through C.

=head1 SEE ALSO

L<Math::RiceMath::Interp::Error>, L<Math::RiceMath::Interp::FFI>,
L<Math::RiceMath>, L<FFI::Platypus>,
L<https://github.com/ricemath/ricemath-interp/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report a fault or ask a question at
L<https://github.com/ricemath/ricemath-interp/issues>.
The CPAN documentation is at
L<https://metacpan.org/pod/Math::RiceMath::Interp>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.
Licensed under C<MIT OR Apache-2.0>, at your option.
See the LICENSE file in this distribution for both license texts.
The author's home page is L<https://justanyone.com>.

=cut
