package Math::RiceMath::Interp::Extra;
use strict;
use warnings;
use Exporter 'import';
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Interp::FFI;
our $VERSION = 'v0.1.2';
our @EXPORT_OK;

# A call frame: packed buffers stay alive until the call is done.
sub _frame {
    my ($single) = @_;
    return { single => $single, pack => $single ? 'f*' : 'd*', real => $single ? 'float' : 'double' };
}

sub _keep {
    my ( $f, $bytes ) = @_;
    my $buffer = $bytes;
    push @{ $f->{keep} }, \$buffer;
    my ($pointer) = scalar_to_buffer($buffer);
    return ( $pointer, \$buffer );
}

# Items are [kind, value]. in: a array, q size_t array, z size_t, T real, i sint32, u uint32,
# e end record; out: o array of N reals (returned), w scratch of N reals, M size_t (returned),
# R sint32 (returned). The outputs come back in the order of the items.
sub _go {
    my ( $single, $cname, @items ) = @_;
    my $f = _frame($single);
    my ( @types, @args, @outs );
    my $map = {
        a => 'opaque', q => 'opaque', z => 'size_t', T => $f->{real}, i => 'sint32',
        u => 'uint32', e => $single ? 'end32' : 'end', o => 'opaque', w => 'opaque',
        M => 'opaque', R => 'opaque', c => 'curve',
    };
    for my $item (@items) {
        my ( $kind, $v ) = @{$item};
        push @types, $map->{$kind};
        if ( $kind eq 'a' ) {
            ( $args[@types - 1] ) = _keep( $f, pack $f->{pack}, @{$v} ? @{$v} : 0 );
        }
        elsif ( $kind eq 'q' ) {
            ( $args[@types - 1] ) = _keep( $f, pack 'Q*', @{$v} ? @{$v} : 0 );
        }
        elsif ( $kind eq 'c' ) {    # a curve: [x, y, d or undef, extrapolate]
            my ( $x, $y, $d, $ext ) = @{$v};
            my ( $px, $py, $pd );
            ($px) = _keep( $f, pack $f->{pack}, @{$x} ? @{$x} : 0 );
            ($py) = _keep( $f, pack $f->{pack}, @{$y} ? @{$y} : 0 );
            $pd = $d ? ( _keep( $f, pack $f->{pack}, @{$d} ? @{$d} : 0 ) )[0] : $py;
            $args[@types - 1] = Math::RiceMath::Interp::FFI::Curve->new(
                x => $px, y => $py, d => $pd, n => scalar @{$x}, extrapolate => $ext // 0 );
        }
        elsif ( $kind eq 'e' ) {
            my $class = 'Math::RiceMath::Interp::FFI::' . ( $single ? 'End32' : 'End' );
            $args[@types - 1] = $class->new( left => 0, right => 0, %{$v} );
        }
        elsif ( $kind =~ /\A[ow]\z/msx ) {
            my ( $p, $ref ) = _keep( $f, pack $f->{pack}, (0) x ( $v || 1 ) );
            $args[@types - 1] = $p;
            push @outs, [ 'o', $ref ] if $kind eq 'o';
        }
        elsif ( $kind =~ /\A[MR]\z/msx ) {
            my $template = $kind eq 'M' ? 'Q' : 'l';
            my ( $p, $ref ) = _keep( $f, pack $template, 0 );
            $args[@types - 1] = $p;
            push @outs, [ $template, $ref ];
        }
        else {
            $args[@types - 1] = $v;
        }
    }
    my $detail = Math::RiceMath::Interp::FFI::Detail->new;
    my $symbol = "rm_interp_$cname" . ( $single ? '_f32' : q{} );
    my $status = Math::RiceMath::Interp::FFI::library()
        ->function( $symbol => [ @types, 'detail' ] => 'sint32' )->call( @args, $detail );
    Math::RiceMath::Interp::FFI::failure($detail) if $status;
    return map { $_->[0] eq 'o' ? [ unpack $f->{pack}, ${ $_->[1] } ] : unpack( $_->[0], ${ $_->[1] } ) } @outs;
}

sub _lib_size {
    my ( $name, @args ) = @_;
    return Math::RiceMath::Interp::FFI::library()
        ->function( "rm_interp_$name" => [ ('size_t') x @args ] => 'size_t' )->call(@args);
}

sub _array {    # a checked array: its pointer and its length
    my ( $v, $field, $position ) = @_;
    Math::RiceMath::Interp::FFI::length_check( $v, 0, $field, $position, 1 );
    return ( [ a => $v ], [ z => scalar @{$v} ] );
}

sub _same {     # an array of the length of the first
    my ( $v, $n, $field, $position ) = @_;
    Math::RiceMath::Interp::FFI::length_check( $v, $n, $field, $position, 0 );
    return ( [ a => $v ], [ z => scalar @{$v} ] );
}

sub _pair {
    my ( $x, $y, $u, $ufield ) = @_;
    my @x = _array( $x, 'x', 0 );
    return ( @x, _same( $y, $x[1][1], 'y', 1 ), _same( $u, $x[1][1] * ( $ufield && $ufield eq 'cov' ? $x[1][1] : 1 ), $ufield // 'u_y', 2 ) );
}

sub _flat {     # axes: an array reference of array references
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
        my ( $out, $m ) = _go( $s, 'aaa_fit', $z[0], $f[0], $z[1], [ T => $tol ], [ z => $degree ],
            [ o => 3 * $degree ], [ z => 3 * $degree ], [ w => $nw ], [ z => $nw ], ['M'] );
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
        return ( _go( $s, 'fd_weights', [ T => $x0 ], @a, [ z => $order ], [ o => $n ], [ z => $n ],
            [ w => $n ], [ z => $n ] ) )[0];
    },
    fd_weights_all_orders => sub {
        my ( $s, $x0, $nodes, $max_order ) = @_;
        my @a = _array( $nodes, 'nodes', 1 );
        my $n = ( $max_order + 1 ) * $a[1][1];
        return ( _go( $s, 'fd_weights_all_orders', [ T => $x0 ], @a, [ z => $max_order ],
            [ o => $n ], [ z => $n ] ) )[0];
    },
    fd_stencil_uniform => sub {
        my ( $s, $order, $accuracy, $kind ) = @_;
        my ( $out, $count ) = _go( $s, 'fd_stencil_uniform', [ z => $order ], [ z => $accuracy ],
            [ i => $kind ], [ o => 33 ], [ z => 33 ], ['M'] );
        return [ @{$out}[ 0 .. $count - 1 ] ];
    },
    derivative_sampled => sub {
        my ( $s, $x, $y, $order, $points ) = @_;
        my @x = _array( $x, 'x', 0 );
        my @y = _same( $y, $x[1][1], 'y', 1 );
        return ( _go( $s, 'derivative_sampled', @x, @y, [ z => $order ], [ z => $points ],
            [ o => $x[1][1] ], [ z => $x[1][1] ] ) )[0];
    },
    derivative_at => sub {
        my ( $s, $x, $y, $xq, $order, $points ) = @_;
        my @x = _array( $x, 'x', 0 );
        my @y = _same( $y, $x[1][1], 'y', 1 );
        return ( _go( $s, 'derivative_at', @x, @y, [ T => $xq ], [ z => $order ], [ z => $points ],
            [ o => 1 ] ) )[0][0];
    },
    derivative_sampled_u => sub {
        my ( $s, $x, $y, $u, $order, $points ) = @_;
        my @a = _pair( $x, $y, $u );
        my $n = $a[1][1];
        my ( $v, $e ) = _go( $s, 'derivative_sampled_u', @a, [ z => $order ], [ z => $points ],
            [ o => $n ], [ z => $n ], [ o => $n ], [ z => $n ] );
        return { value => $v, uncertainty => $e };
    },
    derivative_at_u => sub {
        my ( $s, $x, $y, $u, $xq, $order, $points ) = @_;
        my $o = ( _go( $s, 'derivative_at_u', _pair( $x, $y, $u ), [ T => $xq ], [ z => $order ],
            [ z => $points ], [ o => 2 ] ) )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    noise_gain => sub {
        my ( $s, $w ) = @_;
        return ( _go( $s, 'noise_gain', _array( $w, 'weights', 0 ), [ o => 1 ] ) )[0][0];
    },
    influence_weights_linear => sub {
        my ( $s, $x, $xq ) = @_;
        my @x = _array( $x, 'x', 0 );
        return ( _go( $s, 'influence_weights_linear', @x, [ T => $xq ], [ o => $x[1][1] ],
            [ z => $x[1][1] ] ) )[0];
    },
    influence_weights_cubic => sub {
        my ( $s, $x, $end, $xq ) = @_;
        my @x = _array( $x, 'x', 0 );
        my $n = $x[1][1];
        return ( _go( $s, 'influence_weights_cubic', @x, [ e => $end ], [ T => $xq ], [ o => $n ],
            [ z => $n ], [ w => 3 * $n ], [ z => 3 * $n ] ) )[0];
    },
    linear_u => sub {
        my ( $s, $x, $y, $u, $xq ) = @_;
        my $o = ( _go( $s, 'linear_u', _pair( $x, $y, $u ), [ T => $xq ], [ o => 2 ] ) )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    linear_u_cov => sub {
        my ( $s, $x, $y, $cov, $xq ) = @_;
        my $o = ( _go( $s, 'linear_u_cov', _pair( $x, $y, $cov, 'cov' ), [ T => $xq ], [ o => 2 ] ) )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    linear_u_xq => sub {
        my ( $s, $x, $y, $u, $xq, $u_xq ) = @_;
        my $o = ( _go( $s, 'linear_u_xq', _pair( $x, $y, $u ), [ T => $xq ], [ T => $u_xq ], [ o => 2 ] ) )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    covariance_between_linear => sub {
        my ( $s, $x, $u, $q1, $q2 ) = @_;
        my @x = _array( $x, 'x', 0 );
        return ( _go( $s, 'covariance_between_linear', @x, _same( $u, $x[1][1], 'u_y', 1 ),
            [ T => $q1 ], [ T => $q2 ], [ o => 1 ] ) )[0][0];
    },
    cubic_u => sub {
        my ( $s, $x, $y, $u, $end, $xq ) = @_;
        my @a = _pair( $x, $y, $u );
        my $w = 4 * $a[1][1];
        my $o = ( _go( $s, 'cubic_u', @a, [ e => $end ], [ T => $xq ], [ w => $w ], [ z => $w ], [ o => 2 ] ) )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    cubic_u_cov => sub {
        my ( $s, $x, $y, $cov, $end, $xq ) = @_;
        my @a = _pair( $x, $y, $cov, 'cov' );
        my $w = 4 * $a[1][1];
        my $o = ( _go( $s, 'cubic_u_cov', @a, [ e => $end ], [ T => $xq ], [ w => $w ], [ z => $w ], [ o => 2 ] ) )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    cubic_u_xq => sub {
        my ( $s, $x, $y, $u, $end, $xq, $u_xq ) = @_;
        my @a = _pair( $x, $y, $u );
        my $w = 4 * $a[1][1];
        my $o = ( _go( $s, 'cubic_u_xq', @a, [ e => $end ], [ T => $xq ], [ T => $u_xq ], [ w => $w ],
            [ z => $w ], [ o => 2 ] ) )[0];
        return { value => $o->[0], uncertainty => $o->[1] };
    },
    covariance_between_cubic => sub {
        my ( $s, $x, $u, $end, $q1, $q2 ) = @_;
        my @x = _array( $x, 'x', 0 );
        my $w = 5 * $x[1][1];
        return ( _go( $s, 'covariance_between_cubic', @x, _same( $u, $x[1][1], 'u_y', 1 ), [ e => $end ],
            [ T => $q1 ], [ T => $q2 ], [ w => $w ], [ z => $w ], [ o => 1 ] ) )[0][0];
    },
);

# pchip_u and akima_u: work 3n, rule_switch returned. The xq forms add the uncertainty of xq.
for my $name (qw(pchip_u akima_u pchip_u_xq akima_u_xq)) {
    my $with_xq = $name =~ /_xq\z/msx;
    $IMPL{$name} = sub {
        my ( $s, $x, $y, $u, $xq, $u_xq ) = @_;
        my @a = _pair( $x, $y, $u );
        my $w = 3 * $a[1][1];
        my ( $o, $rule ) = _go( $s, $name, @a, [ T => $xq ], ( $with_xq ? [ T => $u_xq ] : () ),
            [ w => $w ], [ z => $w ], [ o => 2 ], ['R'] );
        return { value => $o->[0], uncertainty => $o->[1], rule_switch => $rule };
    };
}

# Grids in 3 and more dimensions.
my %ND = ( linear_nd => 1, nearest_nd => 0, linear_nd_grad => 2 );
for my $name ( keys %ND ) {
    my $grad = $ND{$name} == 2;
    $IMPL{$name} = sub {
        my ( $s, $axes, $z, $p, $outside ) = @_;
        my @z = _array( $z, 'z', 1 );
        my @p = _array( $p, 'p', 2 );
        my $nd = @{$axes};
        my ( $o, $g ) = _go( $s, $name, _flat($axes), @z, @p, [ i => $outside // 0 ], [ o => 1 ],
            ( $grad ? ( [ o => $nd ], [ z => $nd ] ) : () ) );
        return $grad ? { value => $o->[0], grad => $g } : $o->[0];
    };
}
$IMPL{linear3} = sub {
    my ( $s, $x, $y, $w, $z, $p, $outside ) = @_;
    Math::RiceMath::Interp::FFI::length_check( $p, 3, 'p', 4, 0 );
    my $o = ( _go( $s, 'linear3', _array( $x, 'x', 0 ), _array( $y, 'y', 1 ), _array( $w, 'w', 2 ),
        _array( $z, 'z', 3 ), [ a => $p ], [ i => $outside // 0 ], [ o => 4 ] ) )[0];
    return { value => $o->[0], dx => $o->[1], dy => $o->[2], dw => $o->[3] };
};
$IMPL{tricubic_slopes} = sub {
    my ( $s, $x, $y, $w, $z ) = @_;
    my @a = ( _array( $x, 'x', 0 ), _array( $y, 'y', 1 ), _array( $w, 'w', 2 ), _array( $z, 'z', 3 ) );
    my ( $nx, $ny, $nw ) = map { scalar @{$_} } ( $x, $y, $w );
    my $len  = _lib_size( 'tricubic_slopes_len', $nx, $ny, $nw );
    my $work = 3 * ( sort { $b <=> $a } $nx, $ny, $nw )[0];
    return ( _go( $s, 'tricubic_slopes', @a, [ w => $work ], [ z => $work ], [ o => $len ],
        [ z => $len ] ) )[0];
};
$IMPL{tricubic} = sub {
    my ( $s, $x, $y, $w, $z, $slopes, $p, $outside ) = @_;
    Math::RiceMath::Interp::FFI::length_check( $p, 3, 'p', 5, 0 );
    my $o = ( _go( $s, 'tricubic', _array( $x, 'x', 0 ), _array( $y, 'y', 1 ), _array( $w, 'w', 2 ),
        _array( $z, 'z', 3 ), _array( $slopes, 'slopes', 4 ), [ a => $p ], [ i => $outside // 0 ],
        [ o => 4 ] ) )[0];
    return { value => $o->[0], dx => $o->[1], dy => $o->[2], dw => $o->[3] };
};

# Scattered points. The kernel is a number 0 to 3 or a name: thin_plate, cubic, gaussian, multiquadric.
sub _kernel { my ($k) = @_; return $k =~ /\A\d+\z/msx ? $k : $KIND{$k} // -1 }

$IMPL{rbf_fit} = sub {
    my ( $s, $kernel, $dim, $pts, $y, $shape, $smoothing ) = @_;
    my $k = _kernel($kernel);
    Math::RiceMath::Interp::FFI::length_check( $y, 0, 'y', 3, 1 );
    my $n    = @{$y};
    my $nc   = _lib_size_k( 'rbf_coef_len', $k, $dim, $n );
    my $nw   = _lib_size_k( 'rbf_work_len', $k, $dim, $n );
    Math::RiceMath::Interp::FFI::length_check( $pts, $n * $dim, 'pts', 2, 0 );
    my ( $coef, $cond ) = _go( $s, 'rbf_fit', [ i => $k ], [ z => $dim ], [ a => $pts ], [ a => $y ], [ z => $n ], [ T => $shape ], [ T => $smoothing ], [ w => $nw ], [ z => $nw ],
        [ o => $nc ], [ z => $nc ], [ o => 1 ] );
    return { coef => $coef, cond => $cond->[0] };
};
$IMPL{rbf_value} = sub {
    my ( $s, $kernel, $dim, $pts, $coef, $shape, $p ) = @_;
    my $k = _kernel($kernel);
    my $n = $dim ? int( @{$pts} / $dim ) : 0;
    Math::RiceMath::Interp::FFI::length_check( $p, $dim, 'p', 5, 0 );
    return ( _go( $s, 'rbf_value', [ i => $k ], [ z => $dim ], [ a => $pts ], [ z => $n ],
        _array( $coef, 'coef', 3 ), [ T => $shape ], [ a => $p ], [ o => 1 ] ) )[0][0];
};
$IMPL{idw_value} = sub {
    my ( $s, $dim, $pts, $y, $power, $p ) = @_;
    Math::RiceMath::Interp::FFI::length_check( $p, $dim, 'p', 4, 0 );
    return ( _go( $s, 'idw_value', [ z => $dim ], [ a => $pts ], [ a => $y ], [ z => scalar @{$y} ],
        [ u => $power ], [ a => $p ], [ o => 1 ] ) )[0][0];
};

sub _lib_size_k {
    my ( $name, $kernel, $dim, $n ) = @_;
    return Math::RiceMath::Interp::FFI::library()
        ->function( "rm_interp_$name" => [ 'sint32', 'size_t', 'size_t' ] => 'size_t' )
        ->call( $kernel, $dim, $n );
}

# Curve functions: the sorted knots x, the values y, the slopes d (cubic only).
for my $row ( [ linear_eval => 0, 0 ], [ cubic_eval => 1, 0 ], [ linear_integral => 0, 1 ], [ cubic_integral => 1, 1 ] ) {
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
        my $o = ( _go( $s, $name, [ c => [ $x, $y, $d, $ext ] ], ( map { [ T => $_ ] } grep { defined } @point ), [ o => 1 ] ) )[0];
        return $o->[0];
    };
}

for my $name ( sort keys %IMPL ) {
    for my $single ( 0, 1 ) {
        my $public = $name . ( $single ? '_f32' : q{} );
        my $code   = $IMPL{$name};
        push @EXPORT_OK, $public;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the fixed public function table.
        *{$public} = sub { return $code->( $single, @_ ) };
    }
}
1;
