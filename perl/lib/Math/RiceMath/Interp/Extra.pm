package Math::RiceMath::Interp::Extra;
use strict;
use warnings;
use Exporter 'import';
use Symbol                qw(qualify_to_ref);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Interp::FFI;
our $VERSION = 'v0.1.2';
our @EXPORT_OK;

# A call frame: packed buffers stay alive until the call is done.
sub _frame {
    my ($single) = @_;
    return {
        single => $single,
        pack   => $single ? 'f*'    : 'd*',
        real   => $single ? 'float' : 'double'
    };
}

sub _keep {
    my ( $f, $bytes ) = @_;
    my $buffer = $bytes;
    push @{ $f->{keep} }, \$buffer;
    my ($pointer) = scalar_to_buffer($buffer);
    return ( $pointer, \$buffer );
}

# Items are [kind, value]. in: a array, q size_t array, z size_t, T real, i sint32, u uint32,
# e end record, c curve; out: o array of N reals (returned), w scratch of N reals, M size_t
# (returned), R sint32 (returned). The outputs come back in the order of the items.
my %TYPE = (
    a => 'opaque',
    q => 'opaque',
    z => 'size_t',
    i => 'sint32',
    u => 'uint32',
    o => 'opaque',
    w => 'opaque',
    M => 'opaque',
    R => 'opaque',
    c => 'curve',
);

sub _packed {
    my ( $f, $v ) = @_;
    my ($pointer) = _keep( $f, pack $f->{pack}, @{$v} ? @{$v} : 0 );
    return $pointer;
}

my %MAKE = (
    a => sub { my ( $f, $v ) = @_; return _packed( $f, $v ) },
    q => sub { my ( $f, $v ) = @_; return ( _keep( $f, pack 'Q*', @{$v} ? @{$v} : 0 ) )[0] },
    c => sub {    # a curve: [x, y, d or undef, extrapolate]
        my ( $f, $v ) = @_;
        my ( $x, $y, $d, $ext ) = @{$v};
        my $py = _packed( $f, $y );
        return Math::RiceMath::Interp::FFI::Curve->new(
            x           => _packed( $f, $x ),
            y           => $py,
            d           => $d ? _packed( $f, $d ) : $py,
            n           => scalar @{$x},
            extrapolate => $ext // 0
        );
    },
    e => sub {
        my ( $f, $v ) = @_;
        my $class = 'Math::RiceMath::Interp::FFI::' . ( $f->{single} ? 'End32' : 'End' );
        return $class->new( left => 0, right => 0, %{$v} );
    },
);

# Output and scratch items: the pointer, and the output record when the item is returned.
sub _make_out {
    my ( $f, $kind, $v ) = @_;
    my $template = $kind eq 'M' ? 'Q' : $kind eq 'R' ? 'l' : $f->{pack};
    my $bytes = $kind =~ /\A[ow]\z/msx ? pack( $template, (0) x ( $v || 1 ) ) : pack $template, 0;
    my ( $pointer, $ref ) = _keep( $f, $bytes );
    return ( $pointer, $kind eq 'w' ? () : [ $kind eq 'o' ? $f->{pack} : $template, $ref ] );
}

sub _go {
    my ( $single, $cname, @items ) = @_;
    my $f = _frame($single);
    my ( @types, @args, @outs );
    for my $item (@items) {
        my ( $kind, $v ) = @{$item};
        push @types, $TYPE{$kind} // ( $kind eq 'T' ? $f->{real} : $single ? 'end32' : 'end' );
        if    ( $MAKE{$kind} ) { push @args, $MAKE{$kind}->( $f, $v ) }
        elsif ( $kind =~ /\A[owMR]\z/msx ) {
            my ( $pointer, @out ) = _make_out( $f, $kind, $v );
            push @args, $pointer;
            push @outs, @out;
        }
        else { push @args, $v }
    }
    my $detail = Math::RiceMath::Interp::FFI::Detail->new;
    my $symbol = "rm_interp_$cname" . ( $single ? '_f32' : q{} );
    my $status
        = Math::RiceMath::Interp::FFI::library()
        ->function( $symbol => [ @types, 'detail' ] => 'sint32' )
        ->call( @args, $detail );
    Math::RiceMath::Interp::FFI::failure($detail) if $status;
    return map {
        $_->[0] eq $f->{pack}
            ? [ unpack $f->{pack}, ${ $_->[1] } ]
            : unpack( $_->[0], ${ $_->[1] } )
    } @outs;
}

sub _lib_size {
    my ( $name, @args ) = @_;
    return Math::RiceMath::Interp::FFI::library()
        ->function( "rm_interp_$name" => [ ('size_t') x @args ] => 'size_t' )
        ->call(@args);
}

sub _array {    # a checked array: its pointer and its length
    my ( $v, $field, $position ) = @_;
    Math::RiceMath::Interp::FFI::length_check( $v, 0, $field, $position, 1 );
    return ( [ a => $v ], [ z => scalar @{$v} ] );
}

sub _same {    # an array of the length of the first
    my ( $v, $n, $field, $position ) = @_;
    Math::RiceMath::Interp::FFI::length_check( $v, $n, $field, $position, 0 );
    return ( [ a => $v ], [ z => scalar @{$v} ] );
}

sub _pair {
    my ( $x, $y, $u, $ufield ) = @_;
    my @x = _array( $x, 'x', 0 );
    return (
        @x,
        _same( $y, $x[1][1],                                                  'y',              1 ),
        _same( $u, $x[1][1] * ( $ufield && $ufield eq 'cov' ? $x[1][1] : 1 ), $ufield // 'u_y', 2 )
    );
}

sub _flat {    # axes: an array reference of array references
    my ($axes) = @_;
    Math::RiceMath::Interp::FFI::length_check( $axes, 0, 'axes', 0, 1 );
    my @lens = map { scalar @{$_} } @{$axes};
    return ( [ a => [ map { @{$_} } @{$axes} ] ], [ q => \@lens ], [ z => scalar @lens ] );
}

my %KIND = ( thin_plate => 0, cubic => 1, gaussian => 2, multiquadric => 3 );

my %IMPL = (
    aaa_fit => sub {
        my ( $s, $z, $f, $tol, $degree ) = @_;
        my @z  = _array( $z, 'z', 0 );
        my @f  = _same( $f, $z[1][1], 'f', 1 );
        my $nw = _lib_size( 'aaa_work_len', $z[1][1], $degree );
        my ( $out, $m ) = _go(
            $s, 'aaa_fit', $z[0], $f[0], $z[1],
            [ T => $tol ],
            [ z => $degree ],
            [ o => 3 * $degree ],
            [ z => 3 * $degree ],
            [ w => $nw ],
            [ z => $nw ], ['M']
        );
        return [ @{$out}[ 0 .. 3 * $m - 1 ] ];
    },
    aaa_eval => sub {
        my ( $s, $fit, $x ) = @_;
        my @a = _array( $fit, 'fit', 0 );
        return ( _go( $s, 'aaa_eval', @a, [ T => $x ], [ o => 1 ] ) )[0][0];
    },
    fd_weights => sub {
        my ( $s, $x0, $nodes, $order ) = @_;
        my @a = _array( $nodes, 'nodes', 1 );
        my $n = $a[1][1];
        return (
            _go($s,
                'fd_weights',
                [ T => $x0 ],
                @a,
                [ z => $order ],
                [ o => $n ],
                [ z => $n ],
                [ w => $n ],
                [ z => $n ]
            )
        )[0];
    },
    fd_weights_all_orders => sub {
        my ( $s, $x0, $nodes, $max_order ) = @_;
        my @a = _array( $nodes, 'nodes', 1 );
        my $n = ( $max_order + 1 ) * $a[1][1];
        return (
            _go($s, 'fd_weights_all_orders', [ T => $x0 ],
                @a,
                [ z => $max_order ],
                [ o => $n ],
                [ z => $n ]
            )
        )[0];
    },
    fd_stencil_uniform => sub {
        my ( $s, $order, $accuracy, $kind ) = @_;
        my ( $out, $count ) = _go(
            $s, 'fd_stencil_uniform',
            [ z => $order ],
            [ z => $accuracy ],
            [ i => $kind ],
            [ o => 33 ],
            [ z => 33 ], ['M']
        );
        return [ @{$out}[ 0 .. $count - 1 ] ];
    },
    derivative_sampled => sub {
        my ( $s, $x, $y, $order, $points ) = @_;
        my @x = _array( $x, 'x', 0 );
        my @y = _same( $y, $x[1][1], 'y', 1 );
        return (
            _go($s,              'derivative_sampled', @x,                @y,
                [ z => $order ], [ z => $points ],     [ o => $x[1][1] ], [ z => $x[1][1] ]
            )
        )[0];
    },
    derivative_at => sub {
        my ( $s, $x, $y, $xq, $order, $points ) = @_;
        my @x = _array( $x, 'x', 0 );
        my @y = _same( $y, $x[1][1], 'y', 1 );
        return (
            _go($s,           'derivative_at', @x,               @y,
                [ T => $xq ], [ z => $order ], [ z => $points ], [ o => 1 ]
            )
        )[0][0];
    },
    derivative_sampled_u => sub {
        my ( $s, $x, $y, $u, $order, $points ) = @_;
        my @a = _pair( $x, $y, $u );
        my $n = $a[1][1];
        my ( $v, $e ) = _go(
            $s, 'derivative_sampled_u', @a,
            [ z => $order ],
            [ z => $points ],
            [ o => $n ],
            [ z => $n ],
            [ o => $n ],
            [ z => $n ]
        );
        return { value => $v, uncertainty => $e };
    },
    derivative_at_u => sub {
        my ( $s, $x, $y, $u, $xq, $order, $points ) = @_;
        my $o = (
            _go($s,
                'derivative_at_u',
                _pair( $x, $y, $u ),
                [ T => $xq ],
                [ z => $order ],
                [ z => $points ],
                [ o => 2 ]
            )
        )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    noise_gain => sub {
        my ( $s, $w ) = @_;
        return ( _go( $s, 'noise_gain', _array( $w, 'weights', 0 ), [ o => 1 ] ) )[0][0];
    },
    influence_weights_linear => sub {
        my ( $s, $x, $xq ) = @_;
        my @x = _array( $x, 'x', 0 );
        return (
            _go($s,                'influence_weights_linear',
                @x,                [ T => $xq ],
                [ o => $x[1][1] ], [ z => $x[1][1] ]
            )
        )[0];
    },
    influence_weights_cubic => sub {
        my ( $s, $x, $end, $xq ) = @_;
        my @x = _array( $x, 'x', 0 );
        my $n = $x[1][1];
        return (
            _go($s, 'influence_weights_cubic', @x,
                [ e => $end ],
                [ T => $xq ],
                [ o => $n ],
                [ z => $n ],
                [ w => 3 * $n ],
                [ z => 3 * $n ]
            )
        )[0];
    },
    linear_u => sub {
        my ( $s, $x, $y, $u, $xq ) = @_;
        my $o = ( _go( $s, 'linear_u', _pair( $x, $y, $u ), [ T => $xq ], [ o => 2 ] ) )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    linear_u_cov => sub {
        my ( $s, $x, $y, $cov, $xq ) = @_;
        my $o
            = ( _go( $s, 'linear_u_cov', _pair( $x, $y, $cov, 'cov' ), [ T => $xq ], [ o => 2 ] ) )
            [0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    linear_u_xq => sub {
        my ( $s, $x, $y, $u, $xq, $u_xq ) = @_;
        my $o
            = (
            _go( $s, 'linear_u_xq', _pair( $x, $y, $u ), [ T => $xq ], [ T => $u_xq ], [ o => 2 ] )
            )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    covariance_between_linear => sub {
        my ( $s, $x, $u, $q1, $q2 ) = @_;
        my @x = _array( $x, 'x', 0 );
        return (
            _go($s, 'covariance_between_linear', @x,
                _same( $u, $x[1][1], 'u_y', 1 ),
                [ T => $q1 ],
                [ T => $q2 ],
                [ o => 1 ]
            )
        )[0][0];
    },
    cubic_u => sub {
        my ( $s, $x, $y, $u, $end, $xq ) = @_;
        my @a = _pair( $x, $y, $u );
        my $w = 4 * $a[1][1];
        my $o = (
            _go($s,
                'cubic_u',
                @a,
                [ e => $end ],
                [ T => $xq ],
                [ w => $w ],
                [ z => $w ],
                [ o => 2 ]
            )
        )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    cubic_u_cov => sub {
        my ( $s, $x, $y, $cov, $end, $xq ) = @_;
        my @a = _pair( $x, $y, $cov, 'cov' );
        my $w = 4 * $a[1][1];
        my $o = (
            _go($s,
                'cubic_u_cov',
                @a,
                [ e => $end ],
                [ T => $xq ],
                [ w => $w ],
                [ z => $w ],
                [ o => 2 ]
            )
        )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    cubic_u_xq => sub {
        my ( $s, $x, $y, $u, $end, $xq, $u_xq ) = @_;
        my @a = _pair( $x, $y, $u );
        my $w = 4 * $a[1][1];
        my $o = (
            _go($s,
                'cubic_u_xq',
                @a,
                [ e => $end ],
                [ T => $xq ],
                [ T => $u_xq ],
                [ w => $w ],
                [ z => $w ],
                [ o => 2 ]
            )
        )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    covariance_between_cubic => sub {
        my ( $s, $x, $u, $end, $q1, $q2 ) = @_;
        my @x = _array( $x, 'x', 0 );
        my $w = 5 * $x[1][1];
        return (
            _go($s, 'covariance_between_cubic', @x,
                _same( $u, $x[1][1], 'u_y', 1 ),
                [ e => $end ],
                [ T => $q1 ],
                [ T => $q2 ],
                [ w => $w ],
                [ z => $w ],
                [ o => 1 ]
            )
        )[0][0];
    },
);

# pchip_u and akima_u: work 3n, rule_switch returned. The xq forms add the uncertainty of xq.
for my $name (qw(pchip_u akima_u pchip_u_xq akima_u_xq)) {
    my $with_xq = $name =~ /_xq\z/msx;
    $IMPL{$name} = sub {
        my ( $s, $x, $y, $u, $xq, $u_xq ) = @_;
        my @a = _pair( $x, $y, $u );
        my $w = 3 * $a[1][1];
        my ( $o, $rule ) = _go(
            $s, $name, @a,
            [ T => $xq ],
            ( $with_xq ? [ T => $u_xq ] : () ),
            [ w => $w ],
            [ z => $w ],
            [ o => 2 ], ['R']
        );
        return { value => $o->[0], uncertainty => $o->[1], rule_switch => $rule };
    };
}

# Grids in 3 and more dimensions.
my %ND = ( linear_nd => 1, nearest_nd => 0, linear_nd_grad => 2 );
for my $name ( keys %ND ) {
    my $grad = $ND{$name} == 2;
    $IMPL{$name} = sub {
        my ( $s, $axes, $z, $p, $outside ) = @_;
        my @z  = _array( $z, 'z', 1 );
        my @p  = _array( $p, 'p', 2 );
        my $nd = @{$axes};
        my ( $o, $g ) = _go(
            $s, $name, _flat($axes), @z, @p,
            [ i => $outside // 0 ],
            [ o => 1 ],
            ( $grad ? ( [ o => $nd ], [ z => $nd ] ) : () )
        );
        return $grad ? { value => $o->[0], grad => $g } : $o->[0];
    };
}
$IMPL{linear3} = sub {
    my ( $s, $x, $y, $w, $z, $p, $outside ) = @_;
    Math::RiceMath::Interp::FFI::length_check( $p, 3, 'p', 4, 0 );
    my $o = (
        _go($s,
            'linear3',
            _array( $x, 'x', 0 ),
            _array( $y, 'y', 1 ),
            _array( $w, 'w', 2 ),
            _array( $z, 'z', 3 ),
            [ a => $p ],
            [ i => $outside // 0 ],
            [ o => 4 ]
        )
    )[0];
    return { value => $o->[0], dx => $o->[1], dy => $o->[2], dw => $o->[3] };
};
$IMPL{tricubic_slopes} = sub {
    my ( $s, $x, $y, $w, $z ) = @_;
    my @a = ( _array( $x, 'x', 0 ), _array( $y, 'y', 1 ), _array( $w, 'w', 2 ),
        _array( $z, 'z', 3 ) );
    my ( $nx, $ny, $nw ) = map { scalar @{$_} } ( $x, $y, $w );
    my $len  = _lib_size( 'tricubic_slopes_len', $nx, $ny, $nw );
    my $work = 3 * ( sort { $b <=> $a } $nx, $ny, $nw )[0];
    return (
        _go($s,
            'tricubic_slopes',
            @a,
            [ w => $work ],
            [ z => $work ],
            [ o => $len ],
            [ z => $len ]
        )
    )[0];
};
$IMPL{tricubic} = sub {
    my ( $s, $x, $y, $w, $z, $slopes, $p, $outside ) = @_;
    Math::RiceMath::Interp::FFI::length_check( $p, 3, 'p', 5, 0 );
    my $o = (
        _go($s,
            'tricubic',
            _array( $x,      'x',      0 ),
            _array( $y,      'y',      1 ),
            _array( $w,      'w',      2 ),
            _array( $z,      'z',      3 ),
            _array( $slopes, 'slopes', 4 ),
            [ a => $p ],
            [ i => $outside // 0 ],
            [ o => 4 ]
        )
    )[0];
    return { value => $o->[0], dx => $o->[1], dy => $o->[2], dw => $o->[3] };
};

# Scattered points. The kernel is a number 0 to 3 or a name: thin_plate, cubic, gaussian, multiquadric.
sub _kernel { my ($k) = @_; return $k =~ /\A\d+\z/msx ? $k : $KIND{$k} // -1 }

$IMPL{rbf_fit} = sub {
    my ( $s, $kernel, $dim, $pts, $y, $shape, $smoothing ) = @_;
    my $k = _kernel($kernel);
    Math::RiceMath::Interp::FFI::length_check( $y, 0, 'y', 3, 1 );
    my $n  = @{$y};
    my $nc = _lib_size_k( 'rbf_coef_len', $k, $dim, $n );
    my $nw = _lib_size_k( 'rbf_work_len', $k, $dim, $n );
    Math::RiceMath::Interp::FFI::length_check( $pts, $n * $dim, 'pts', 2, 0 );
    my ( $coef, $cond ) = _go(
        $s,
        'rbf_fit',
        [ i => $k ],
        [ z => $dim ],
        [ a => $pts ],
        [ a => $y ],
        [ z => $n ],
        [ T => $shape ],
        [ T => $smoothing ],
        [ w => $nw ],
        [ z => $nw ],
        [ o => $nc ],
        [ z => $nc ],
        [ o => 1 ]
    );
    return { coef => $coef, cond => $cond->[0] };
};
$IMPL{rbf_value} = sub {
    my ( $s, $kernel, $dim, $pts, $coef, $shape, $p ) = @_;
    my $k = _kernel($kernel);
    my $n = $dim ? int( @{$pts} / $dim ) : 0;
    Math::RiceMath::Interp::FFI::length_check( $p, $dim, 'p', 5, 0 );
    return (
        _go($s, 'rbf_value',
            [ i => $k ],
            [ z => $dim ],
            [ a => $pts ],
            [ z => $n ],
            _array( $coef, 'coef', 3 ),
            [ T => $shape ],
            [ a => $p ],
            [ o => 1 ]
        )
    )[0][0];
};
$IMPL{idw_value} = sub {
    my ( $s, $dim, $pts, $y, $power, $p ) = @_;
    Math::RiceMath::Interp::FFI::length_check( $p, $dim, 'p', 4, 0 );
    return (
        _go($s,
            'idw_value',
            [ z => $dim ],
            [ a => $pts ],
            [ a => $y ],
            [ z => scalar @{$y} ],
            [ u => $power ],
            [ a => $p ],
            [ o => 1 ]
        )
    )[0][0];
};

sub _lib_size_k {
    my ( $name, $kernel, $dim, $n ) = @_;
    return Math::RiceMath::Interp::FFI::library()
        ->function( "rm_interp_$name" => [ 'sint32', 'size_t', 'size_t' ] => 'size_t' )
        ->call( $kernel, $dim, $n );
}

# Curve functions: the sorted knots x, the values y, the slopes d (cubic only).
for my $row (
    [ linear_eval     => 0, 0 ],
    [ cubic_eval      => 1, 0 ],
    [ linear_integral => 0, 1 ],
    [ cubic_integral  => 1, 1 ]
    )
{
    my ( $name, $cubic, $integral ) = @{$row};
    $IMPL{$name} = sub {
        my ( $s, $x, $y, @rest ) = @_;
        my $d = $cubic ? shift @rest : undef;
        my ( @point, $ext );
        if ($integral) { ( @point[ 0, 1 ], $ext ) = @rest }
        else           { ( $point[0], $ext ) = @rest }
        my @x = _array( $x, 'x', 0 );
        _same( $y, $x[1][1], 'y', 1 );
        _same( $d, $x[1][1], 'd', 2 ) if $cubic;
        my $o = (
            _go($s, $name,
                [ c => [ $x, $y, $d, $ext ] ],
                ( map { [ T => $_ ] } grep {defined} @point ),
                [ o => 1 ]
            )
        )[0];
        return $o->[0];
    };
}

for my $name ( sort keys %IMPL ) {
    for my $single ( 0, 1 ) {
        my $public = $name . ( $single ? '_f32' : q{} );
        my $code   = $IMPL{$name};
        push @EXPORT_OK, $public;
        *{ qualify_to_ref($public) } = sub { return $code->( $single, @_ ) };
    }
}
1;

__END__

=head1 NAME

Math::RiceMath::Interp::Extra - Finite differences, values with uncertainty, grids in 3 and more dimensions, scattered points and AAA fits

=head1 SYNOPSIS

    use Math::RiceMath::Interp::Extra qw(fd_weights noise_gain);
    my $w = fd_weights( 0, [ -1, 0, 1 ], 1 );    # -0.5, 0, 0.5
    print noise_gain($w), "\n";

=head1 DESCRIPTION

Every function has a double version and an C<_f32> version. Arrays are array references.
A wrong input throws a C<Math::RiceMath::Interp::Error::*> object, as in
L<Math::RiceMath::Interp>. The module calls the C library like L<Math::RiceMath::Interp::FFI>.
Allocate nothing: the module makes the output and work arrays.

=head1 FUNCTIONS

=head2 aaa_fit, aaa_eval

C<aaa_fit($z, $f, $tolerance, $max_degree)> returns the support points, their values and the
weights, one after the other (3*m numbers). C<$max_degree> is 1 to 60. C<aaa_eval($fit, $x)>
returns the value at C<$x>.

=head2 fd_weights, fd_weights_all_orders, fd_stencil_uniform

C<fd_weights($x0, $nodes, $order)> returns the weights of the derivative of the given order.
C<fd_weights_all_orders($x0, $nodes, $max_order)> returns the weights of the orders 0 to
C<$max_order>, row by row. C<fd_stencil_uniform($order, $accuracy, $kind)> returns the weights of
a standard stencil on spacing 1. C<$kind> is 0 central, 1 forward or 2 backward.

=head2 derivative_sampled, derivative_at, derivative_sampled_u, derivative_at_u

C<derivative_sampled($x, $y, $order, $points)> returns the derivative at every sample.
C<derivative_at($x, $y, $xq, $order, $points)> returns it at C<$xq>. The C<_u> versions take
C<$u> (the uncertainty of each C<$y>) after C<$y> and return a hash reference with C<value> and
C<uncertainty>.

=head2 noise_gain, influence_weights_linear, influence_weights_cubic

C<noise_gain($weights)> returns sqrt(sum of squares). C<influence_weights_linear($x, $xq)> and
C<influence_weights_cubic($x, $end, $xq)> return the weights of the table values at C<$xq>.
C<$end> is a hash reference like C<{ kind =E<gt> 0 }> (see C<cubic_spline_slopes>).

=head2 Values with uncertainty

C<linear_u($x, $y, $u, $xq)>, C<linear_u_cov($x, $y, $cov, $xq)>,
C<linear_u_xq($x, $y, $u, $xq, $u_xq)>, C<cubic_u($x, $y, $u, $end, $xq)>,
C<cubic_u_cov($x, $y, $cov, $end, $xq)>, C<cubic_u_xq($x, $y, $u, $end, $xq, $u_xq)>,
C<pchip_u($x, $y, $u, $xq)>, C<pchip_u_xq($x, $y, $u, $xq, $u_xq)>, C<akima_u(...)> and
C<akima_u_xq(...)> return a hash reference with C<value> and C<uncertainty>. The C<pchip> and
C<akima> versions add C<rule_switch>. C<$cov> is the n*n covariance matrix, row by row.
C<covariance_between_linear($x, $u, $xq1, $xq2)> and
C<covariance_between_cubic($x, $u, $end, $xq1, $xq2)> return the covariance of two values.

=head2 Curve functions

C<linear_eval($x, $y, $t, $ext)>, C<linear_integral($x, $y, $a, $b, $ext)>,
C<cubic_eval($x, $y, $d, $t, $ext)> and C<cubic_integral($x, $y, $d, $a, $b, $ext)>.
C<$d> holds the slopes.

=head2 Grids in 3 and more dimensions

C<linear_nd($axes, $z, $p, $outside)>, C<nearest_nd(...)> and C<linear_nd_grad(...)> take
C<$axes> as an array reference of axis arrays. C<z> is row-major, last axis fastest.
C<linear_nd_grad> returns C<value> and C<grad>. C<$outside> is 0 error, 1 edge or 2 extend.
C<linear3($x, $y, $w, $z, $p, $outside)> and C<tricubic($x, $y, $w, $z, $slopes, $p, $outside)>
return C<value>, C<dx>, C<dy> and C<dw>. C<tricubic_slopes($x, $y, $w, $z)> returns the slopes.

=head2 Scattered points

C<rbf_fit($kernel, $dim, $pts, $y, $shape, $smoothing)> returns C<coef> and C<cond>.
C<rbf_value($kernel, $dim, $pts, $coef, $shape, $p)> returns the value. C<$kernel> is 0 to 3 or
C<thin_plate>, C<cubic>, C<gaussian>, C<multiquadric>. C<idw_value($dim, $pts, $y, $power, $p)>
returns the inverse-distance-weighted value.

=cut
