package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/../lib";
use Math::RiceMath::Interp::Splines
    qw(bspline_value bspline_value_f32 bspline_derivative bspline_integral
    bspline_interpolate smoothing_spline_lambda smoothing_spline_gcv);

my $eps  = 2.220446049250313e-16;
my $root = "$Bin/../../tests";
plan( skip_all => 'repository checkout required' )
    if !-e "$root/bspline_data/bspline.tsv";

sub rows {
    my ( $file, $kind ) = @_;
    open my $fh, '<', "$root/$file" or croak "open $file: $!";
    chomp( my @text = <$fh> );
    close $fh or croak "close $file: $!";
    my @rows = map { [ split /\t/msx, $_, -1 ] } grep { !/\A\#/msx } @text;
    return grep { $_->[0] eq $kind } @rows;
}

sub list {
    my ($text) = @_;
    return [ length $text ? map { $_ + 0 } split /;/msx, $text : () ];
}

sub near {
    my ( $got, $want, $scale, $k ) = @_;
    $scale = 1 if $scale < 1;
    return abs( $got - $want ) <= $k * $eps * $scale;
}

sub maxabs {
    my @v = @_;
    my $m = 0;
    for (@v) { $m = abs if abs > $m }
    return $m;
}

my $bad = 0;
for my $r ( rows( 'bspline_data/bspline.tsv', 'value' ) ) {
    my ( $t, $c ) = ( list( $r->[2] ), list( $r->[3] ) );
    my $scale = maxabs( @{$c} ) * 16**$r->[5];
    $bad++
        if !near( bspline_derivative( $t, $c, $r->[1], $r->[4], $r->[5], 0 ), $r->[6], $scale,
        256 );
}
is( $bad, 0, 'value rows' );
$bad = 0;
for my $r ( rows( 'bspline_data/bspline.tsv', 'integral' ) ) {
    my ( $t, $c, $ab ) = ( list( $r->[2] ), list( $r->[3] ), list( $r->[4] ) );
    $bad++ if !near( bspline_integral( $t, $c, $r->[1], @{$ab} ), $r->[6], maxabs( @{$c} ), 256 );
}
is( $bad, 0, 'integral rows' );
$bad = 0;
for my $r ( rows( 'smoothing_data/smoothing.tsv', 'lam' ) ) {
    my ( $x, $y, $w ) = ( list( $r->[2] ), list( $r->[3] ), list( $r->[4] ) );
    my $f    = smoothing_spline_lambda( $x, $y, ( @{$w} ? $w : undef ), $r->[5] );
    my $want = list( $r->[6] );
    for my $i ( 0 .. $#{$want} ) {
        $bad++ if !near( $f->{fit}[$i], $want->[$i], maxabs( @{$y} ), 4096 );
    }
    $bad++ if !near( $f->{edf}, $r->[7], scalar @{$x}, 4096 );
}
is( $bad, 0, 'smoothing rows' );

my ( $t, $c ) = bspline_interpolate( [ 0 .. 4 ], [ 1, 3, 2, 5, 4 ], 3 );
ok( abs( bspline_value( $t, $c, 3, 2 ) - 2 ) < 1e-12, 'interpolation passes through a point' );
is( bspline_value( [ 0, 0, 1, 1 ], [ 0, 1 ], 1, 0.25 ),     0.25, 'page example' );
is( bspline_value_f32( [ 0, 0, 1, 1 ], [ 0, 1 ], 1, 0.25 ), 0.25, 'page example f32' );
is( scalar @{ smoothing_spline_gcv( [ 0 .. 4 ], [ 1, 3, 2, 5, 4 ] )->{fit} }, 5, 'gcv fit length' );

my $e = dies { bspline_value( [ 0, 0, 1, 1 ], [ 0, 1 ], 1, 5 ) };
isa_ok( $e, ['Math::RiceMath::Interp::Error::OutsideGrid'], 'x outside the knots' );
$e = dies { smoothing_spline_lambda( [ 0, 1, 2 ], [ 1, 2, 3 ], undef, -1 ) };
isa_ok( $e, ['Math::RiceMath::Interp::Error::InvalidInput'], 'negative lambda' );
$e = dies { bspline_value( [ 0, 0, 1, 1 ], [ 0, 1 ], 9, 0.5 ) };
isa_ok( $e, ['Math::RiceMath::Interp::Error::InvalidInput'], 'degree above 7' );
done_testing;
1;
