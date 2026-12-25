package Math::RiceMath::Interp::Splines;
use strict;
use warnings;
use Exporter 'import';
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Interp::FFI;
our $VERSION = 'v0.1.2';
our @EXPORT_OK;

# Argument kinds: a array, z size_t, T scalar, i sint32, S size_t out, d detail (last).
my %KINDS = (
    bspline_basis                   => 'azzTazS',
    bspline_basis_derivs            => 'azzTzazS',
    bspline_value                   => 'azazzTa',
    bspline_derivative              => 'azazzTzia',
    bspline_integral                => 'azazzTTa',
    bspline_insert_knot             => 'azazzTazaz',
    bspline_interpolate_knots       => 'azaazzazaz',
    bspline_interpolate             => 'aazzazazaz',
    bspline_interpolate_end         => 'aazziaazazazaz',
    bspline_least_squares           => 'azaazzazaz',
    smoothing_spline_lambda         => 'aaazTaaaza',
    smoothing_spline_sse            => 'aaazTaaaza',
    smoothing_spline_gcv            => 'aaazTaaaza',
    floater_hormann_weights         => 'azza',
    barycentric_rational_eval       => 'aaazTia',
    barycentric_rational_derivative => 'aaazTia',
    floater_hormann                 => 'aazzaTia',
);

sub _pack { my ( $single, @v ) = @_; return pack( $single ? 'f*' : 'd*', @v ) }

sub _buf {    # an array reference, or a zero-filled buffer of a length
    my ( $single, $v ) = @_;
    return _pack( $single, ref $v ? @{$v} : (0) x $v );
}

sub _call {
    my ( $name, $single, @args ) = @_;
    my $ffi    = Math::RiceMath::Interp::FFI::library();
    my $suffix = $single ? '_f32'  : q{};
    my $type   = $single ? 'float' : 'double';
    my %map    = ( a => 'opaque', z => 'size_t', T => $type, i => 'sint32', S => 'opaque' );
    my @types  = ( ( map { $map{$_} } split //msx, $KINDS{$name} ), 'detail' );
    my $fn     = $ffi->function( "rm_interp_${name}${suffix}" => \@types => 'sint32' );
    my $detail = Math::RiceMath::Interp::FFI::Detail->new;
    my $status = $fn->call( @args, $detail );
    Math::RiceMath::Interp::FFI::failure($detail) if $status;
    return;
}

sub _work_len {
    my ( $n, $k ) = @_;
    my $ffi = Math::RiceMath::Interp::FFI::library();
    return $ffi->function( rm_interp_bspline_work_len => [ 'size_t', 'size_t' ] => 'size_t' )
        ->call( $n, $k );
}

sub _smooth_work_len {
    my ($n) = @_;
    my $ffi = Math::RiceMath::Interp::FFI::library();
    return $ffi->function( rm_interp_smoothing_spline_work_len => ['size_t'] => 'size_t' )
        ->call($n);
}

# A set of buffers: each is a scalar holding packed numbers, with its pointer.
sub _owned {    # a packed buffer, with its pointer
    my ($b) = @_;
    return [ \$b, scalar_to_buffer($b) ];
}

sub _bufs {
    my ( $single, @items ) = @_;
    return map { _owned( _buf( $single, $_ ) ) } @items;
}

sub _impl {
    my ( $single, $name ) = @_;
    my $w    = $single ? 'f*' : 'd*';
    my $subs = {
        bspline_basis => sub {
            my ( $t, $k, $x ) = @_;
            my ( $tb, $ob ) = _bufs( $single, $t, $k + 1 );
            my $span = pack 'Q', 0;
            my ($sp) = scalar_to_buffer($span);
            _call( $name, $single, $tb->[1], scalar @{$t}, $k, $x, $ob->[1], $k + 1, $sp );
            return ( [ unpack $w, ${ $ob->[0] } ], unpack 'Q', $span );
        },
        bspline_basis_derivs => sub {
            my ( $t, $k, $x, $order ) = @_;
            my $len = ( $order + 1 ) * ( $k + 1 );
            my ( $tb, $ob ) = _bufs( $single, $t, $len );
            my $span = pack 'Q', 0;
            my ($sp) = scalar_to_buffer($span);
            _call( $name, $single, $tb->[1], scalar @{$t}, $k, $x, $order, $ob->[1], $len, $sp );
            return ( [ unpack $w, ${ $ob->[0] } ], unpack 'Q', $span );
        },
        bspline_value => sub {
            my ( $t, $c, $k, $x ) = @_;
            my ( $tb, $cb, $ob ) = _bufs( $single, $t, $c, 1 );
            _call(
                $name,        $single, $tb->[1], scalar @{$t}, $cb->[1],
                scalar @{$c}, $k,      $x,       $ob->[1]
            );
            return ( unpack $w, ${ $ob->[0] } )[0];
        },
        bspline_derivative => sub {
            my ( $t, $c, $k, $x, $order, $ext ) = @_;
            my ( $tb, $cb, $ob ) = _bufs( $single, $t, $c, 1 );
            _call(
                $name, $single, $tb->[1], scalar @{$t}, $cb->[1], scalar @{$c},
                $k,    $x,      $order,   $ext // 0,    $ob->[1]
            );
            return ( unpack $w, ${ $ob->[0] } )[0];
        },
        bspline_integral => sub {
            my ( $t, $c, $k, $a, $b ) = @_;
            my ( $tb, $cb, $ob ) = _bufs( $single, $t, $c, 1 );
            _call(
                $name,        $single, $tb->[1], scalar @{$t}, $cb->[1],
                scalar @{$c}, $k,      $a,       $b,           $ob->[1]
            );
            return ( unpack $w, ${ $ob->[0] } )[0];
        },
        bspline_insert_knot => sub {
            my ( $t, $c, $k, $x )     = @_;
            my ( $nt, $nc )           = ( scalar @{$t}, scalar @{$c} );
            my ( $tb, $cb, $to, $co ) = _bufs( $single, $t, $c, $nt + 1, $nc + 1 );
            _call(
                $name, $single, $tb->[1], $nt,     $cb->[1], $nc,
                $k,    $x,      $to->[1], $nt + 1, $co->[1], $nc + 1
            );
            return ( [ unpack $w, ${ $to->[0] } ], [ unpack $w, ${ $co->[0] } ] );
        },
        bspline_interpolate_knots => sub {
            my ( $t, $x, $y, $k ) = @_;
            my $nc = @{$t} - $k - 1;
            $nc = 0 if $nc < 0;
            my $nw = _work_len( $nc, $k );
            my ( $tb, $xb, $yb, $cb, $wb ) = _bufs( $single, $t, $x, $y, $nc, $nw );
            _call(
                $name,    $single,  $tb->[1],     scalar @{$t},
                $xb->[1], $yb->[1], scalar @{$x}, $k,
                $cb->[1], $nc,      $wb->[1],     $nw
            );
            return [ unpack $w, ${ $cb->[0] } ];
        },
        bspline_interpolate => sub {
            my ( $x, $y, $k ) = @_;
            my $n  = @{$x};
            my $nw = _work_len( $n, $k );
            my ( $xb, $yb, $tb, $cb, $wb ) = _bufs( $single, $x, $y, $n + $k + 1, $n, $nw );
            _call(
                $name,    $single,     $xb->[1], $yb->[1], $n,       $k,
                $tb->[1], $n + $k + 1, $cb->[1], $n,       $wb->[1], $nw
            );
            return ( [ unpack $w, ${ $tb->[0] } ], [ unpack $w, ${ $cb->[0] } ] );
        },
        bspline_interpolate_end => sub {
            my ( $x, $y, $k, $end, $lo_ends, $hi_ends ) = @_;
            $end //= 0;
            $lo_ends ||= [];
            $hi_ends ||= [];
            my $n = @{$x};
            my ( $nc, $nt ) = $end == 0 ? ( $n, $n + $k + 1 ) : ( $n + $k - 1, $n + 2 * $k );
            ( $nc, $nt ) = map { $_ < 0 ? 0 : $_ } ( $nc, $nt );
            my $nw = _work_len( $nc, $k );
            my ( $xb, $yb, $lb, $rb, $tb, $cb, $wb )
                = _bufs( $single, $x, $y, $lo_ends, $hi_ends, $nt, $nc, $nw );
            my $nl = @{$lo_ends};
            _call(
                $name, $single, $xb->[1], $yb->[1], $n, $k, $end,
                ( $nl ? $lb->[1] : undef ),
                ( $nl ? $rb->[1] : undef ),
                $nl, $tb->[1], $nt, $cb->[1], $nc, $wb->[1], $nw
            );
            return ( [ unpack $w, ${ $tb->[0] } ], [ unpack $w, ${ $cb->[0] } ] );
        },
        bspline_least_squares => sub {
            my ( $t, $x, $y, $k ) = @_;
            my $nc = @{$t} - $k - 1;
            $nc = 0 if $nc < 0;
            my $nw = _work_len( $nc, $k );
            my ( $tb, $xb, $yb, $cb, $wb ) = _bufs( $single, $t, $x, $y, $nc, $nw );
            _call(
                $name,    $single,  $tb->[1],     scalar @{$t},
                $xb->[1], $yb->[1], scalar @{$x}, $k,
                $cb->[1], $nc,      $wb->[1],     $nw
            );
            return [ unpack $w, ${ $cb->[0] } ];
        },
        floater_hormann_weights => sub {
            my ( $x, $d ) = @_;
            my $n = @{$x};
            my ( $xb, $wb ) = _bufs( $single, $x, $n );
            _call( $name, $single, $xb->[1], $n, $d, $wb->[1] );
            return [ unpack $w, ${ $wb->[0] } ];
        },
        barycentric_rational_eval => sub {
            my ( $x, $y, $wt, $t, $ext ) = @_;
            my ( $xb, $yb, $wb, $ob ) = _bufs( $single, $x, $y, $wt, 1 );
            _call(
                $name,        $single, $xb->[1],  $yb->[1], $wb->[1],
                scalar @{$x}, $t,      $ext // 0, $ob->[1]
            );
            return ( unpack $w, ${ $ob->[0] } )[0];
        },
        barycentric_rational_derivative => sub {
            my ( $x, $y, $wt, $t, $ext ) = @_;
            my ( $xb, $yb, $wb, $ob ) = _bufs( $single, $x, $y, $wt, 1 );
            _call(
                $name,        $single, $xb->[1],  $yb->[1], $wb->[1],
                scalar @{$x}, $t,      $ext // 0, $ob->[1]
            );
            return ( unpack $w, ${ $ob->[0] } )[0];
        },
        floater_hormann => sub {
            my ( $x, $y, $d, $t, $ext ) = @_;
            my $n = @{$x};
            my ( $xb, $yb, $wb, $ob ) = _bufs( $single, $x, $y, $n, 1 );
            _call( $name, $single, $xb->[1], $yb->[1], $n, $d, $wb->[1], $t, $ext // 0, $ob->[1] );
            return ( unpack $w, ${ $ob->[0] } )[0];
        },
    };
    for my $kind (qw(lambda sse gcv)) {
        $subs->{"smoothing_spline_$kind"} = sub {
            my ( $x, $y, $weights, $param ) = @_;
            my $n  = @{$x};
            my $nw = _smooth_work_len($n);
            my ( $xb, $yb, $wtb, $fb, $sb, $kb, $ib )
                = _bufs( $single, $x, $y, $weights || [], $n, $n, $nw, 3 );
            _call(
                $name,    $single, $xb->[1], $yb->[1], ( $weights ? $wtb->[1] : undef ),
                $n,       $param // 0,
                $fb->[1], $sb->[1], $kb->[1], $nw, $ib->[1]
            );
            my ( $lambda, $edf, $sse ) = unpack $w, ${ $ib->[0] };
            return {
                fit    => [ unpack $w, ${ $fb->[0] } ],
                slopes => [ unpack $w, ${ $sb->[0] } ],
                lambda => $lambda,
                edf    => $edf,
                sse    => $sse,
            };
        };
    }
    return $subs->{$name};
}

for my $name ( sort keys %KINDS ) {
    for my $single ( 0, 1 ) {
        my $full = $name . ( $single ? '_f32' : q{} );
        push @EXPORT_OK, $full;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the fixed public function table.
        *{$full} = _impl( $single, $name );
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::Interp::Splines - B-splines and smoothing splines

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Interp::Splines qw(bspline_value);

    print bspline_value( [ 0, 0, 1, 1 ], [ 0, 1 ], 1, 0.25 ), "\n";

=head1 DESCRIPTION

Calls the B-spline and smoothing-spline functions of the C library through
L<Math::RiceMath::Interp::FFI>. Each name has a double version and a C<_f32> single version.
Arrays are array references. A failed call throws a C<Math::RiceMath::Interp::Error::*> object.

=head1 FUNCTIONS

Degree C<$k> is 0 to 7. A spline with C<n> coefficients has C<n+k+1> knots. Knots are
finite and not decreasing. C<$x> must be inside the knots unless stated.

=head2 bspline_basis

C<bspline_basis($t, $k, $x)> returns an array reference of the C<k+1> basis values at C<$x>
and the span index. Errors: C<OutsideGrid>, C<InvalidInput>.

=head2 bspline_basis_derivs

C<bspline_basis_derivs($t, $k, $x, $order)> returns the basis values and derivatives of orders
0 to C<$order> (row by row) and the span index.

=head2 bspline_value

C<bspline_value($t, $c, $k, $x)> returns the spline value at C<$x>. C<$c> holds the coefficients.

=head2 bspline_derivative

C<bspline_derivative($t, $c, $k, $x, $order, $extrapolate)> returns the derivative of the
given order. C<$extrapolate> is 0 to reject outside points, or 1 to extend the end piece.

=head2 bspline_integral

C<bspline_integral($t, $c, $k, $a, $b)> returns the integral from C<$a> to C<$b>.

=head2 bspline_insert_knot

C<bspline_insert_knot($t, $c, $k, $x)> returns new knots and coefficients with the knot
C<$x> added. The curve does not change.

=head2 bspline_interpolate_knots

C<bspline_interpolate_knots($t, $x, $y, $k)> returns the coefficients of the spline on knots
C<$t> that passes through the points. Errors: C<InvalidInput> when the knots and points break
the Schoenberg-Whitney rule.

=head2 bspline_interpolate

C<bspline_interpolate($x, $y, $k)> returns knots and coefficients of the interpolating spline
with not-a-knot ends.

=head2 bspline_interpolate_end

C<bspline_interpolate_end($x, $y, $k, $end, $left, $right)> returns knots and coefficients.
C<$end> is 0 not-a-knot, 1 natural, or 2 clamped (odd C<$k>); the arrays C<$left> and C<$right>
hold the C<(k-1)/2> end derivatives for 2.

=head2 bspline_least_squares

C<bspline_least_squares($t, $x, $y, $k)> returns the least-squares coefficients on knots C<$t>.

=head2 smoothing_spline_lambda

C<smoothing_spline_lambda($x, $y, $w, $lambda)> returns a hash reference with C<fit>, C<slopes>,
C<lambda>, C<edf> and C<sse>. C<$w> is an array reference of weights, or C<undef> for unit
weights. C<$lambda> is the penalty, at least 0. Error: C<InvalidInput>.

=head2 smoothing_spline_sse

C<smoothing_spline_sse($x, $y, $w, $target)> picks lambda so the weighted squared error is
C<$target>. Same result as L</smoothing_spline_lambda>.

=head2 smoothing_spline_gcv

C<smoothing_spline_gcv($x, $y, $w)> picks lambda by generalized cross-validation.

=head2 floater_hormann_weights

C<floater_hormann_weights($x, $d)> returns an array reference of the Floater-Hormann weights
for the nodes C<$x> (strictly increasing) with blending degree C<$d> (0 to C<n-1>).
Errors: C<TooFewPoints>, C<NotIncreasing>, C<InvalidInput>.

=head2 barycentric_rational_eval

C<barycentric_rational_eval($x, $y, $w, $t, $ext)> returns the value at C<$t> of the rational
interpolant with the weights C<$w>. C<$ext> is 0 (error outside the nodes, the default) or 1
(continue the formula). Errors: C<OutsideGrid>, C<LengthMismatch>, C<NotFinite>.

=head2 barycentric_rational_derivative

C<barycentric_rational_derivative($x, $y, $w, $t, $ext)> returns the first derivative of the same
interpolant at C<$t>.

=head2 floater_hormann

C<floater_hormann($x, $y, $d, $t, $ext)> computes the weights and returns the value at C<$t>
in one call.

The C<_f32> names of every function above compute in single precision.

=cut
