package Math::RiceMath::Interp;
use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Interp::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @table = (
    [ 'check_grid',             'rm_interp_check_grid',             'name x min_points' ],
    [ 'check_values',           'rm_interp_check_values',           'name v len' ],
    [ 'find_interval',          'rm_interp_find_interval',          'x t' ],
    [ 'akima_slopes',           'rm_interp_akima_slopes',           'x y d' ],
    [ 'makima_slopes',          'rm_interp_makima_slopes',          'x y d' ],
    [ 'pchip_slopes',           'rm_interp_pchip_slopes',           'x y d' ],
    [ 'periodic_spline_slopes', 'rm_interp_periodic_spline_slopes', 'x y work d' ],
    [ 'cubic_spline_slopes',    'rm_interp_cubic_spline_slopes',    'x y end work d' ],
    [ 'bilinear',               'rm_interp_bilinear',               'x y z p extrapolate' ],
    [ 'bicubic_slopes',         'rm_interp_bicubic_slopes',         'x y z work slopes' ],
    [ 'bicubic',                'rm_interp_bicubic',                'x y z slopes p extrapolate' ],
);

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

Math::RiceMath::Interp - Perl bindings of the ricemath-interp C library

=head1 SYNOPSIS

    use Math::RiceMath::Interp qw(pchip_slopes);
    my $d = [0, 0];
    pchip_slopes([0, 1], [0, 2], $d);

=head1 FUNCTIONS

Arrays are array references. Work and output arrays must be sized by the caller;
outputs are updated on success. All functions have an _f32 twin that rounds
inputs and computes in single precision. Checks and slope calls return undef.
End conditions are hashes with kind (0 not-a-knot, 1 natural, 2 clamped,
3 second derivative), left and right. Points are [x, y]; extrapolate is 0
(error) or 1 (end piece). Two-dimensional z arrays are row-major.

=head2 check_grid / check_grid_f32

    check_grid($name, $x, $min_points)

=head2 check_values / check_values_f32

    check_values($name, $v, $len)

=head2 find_interval / find_interval_f32

    find_interval($x, $t)

=head2 akima_slopes / akima_slopes_f32

    akima_slopes($x, $y, $d)

=head2 makima_slopes / makima_slopes_f32

    makima_slopes($x, $y, $d)

=head2 pchip_slopes / pchip_slopes_f32

    pchip_slopes($x, $y, $d)

=head2 periodic_spline_slopes / periodic_spline_slopes_f32

    periodic_spline_slopes($x, $y, $work, $d)

=head2 cubic_spline_slopes / cubic_spline_slopes_f32

    cubic_spline_slopes($x, $y, $end, $work, $d)

=head2 bilinear / bilinear_f32

    bilinear($x, $y, $z, $p, $extrapolate)

=head2 bicubic_slopes / bicubic_slopes_f32

    bicubic_slopes($x, $y, $z, $work, $slopes)

=head2 bicubic / bicubic_f32

    bicubic($x, $y, $z, $slopes, $p, $extrapolate)

Grid checks validate the named array; find_interval returns its zero-based
interval. One-dimensional d arrays have length n; cubic work needs n elements,
periodic work needs 2*n. Bicubic slopes use 3*nx*ny entries in zx, zy, zxy
blocks; work needs 3*max(nx,ny). Bilinear and bicubic return hashes with value,
dx and dy. Each axis needs at least two knots, periodic needs three.

=head1 ERRORS

A nonzero C status throws the corresponding L<Math::RiceMath::Interp::Error>
subclass with the per-call C detail. Invalid array lengths throw LengthMismatch
or BufferTooShort before entering C. No mutable error state is shared.
Missing libraries throw Math::RiceMath::Interp::Error::LibraryNotFound.

=head1 LICENSE

MIT OR Apache-2.0

=cut
