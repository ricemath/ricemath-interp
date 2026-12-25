package main;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use FindBin qw($Bin);
use lib "$Bin/../lib";
use Math::RiceMath::Interp qw(linear_values_sorted cubic_values_sorted);

BEGIN {
    my $up = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
    plan( skip_all => 'repository checkout required' )
        if !-e File::Spec->catfile( $up, '.git' );
}
if ( !eval { Math::RiceMath::Interp::FFI::library(); 1 } ) {
    plan( skip_all => 'no native library found' );
}

# Given the reference rows of tests/fixtures/points.tsv (read in place),
# when each case is evaluated in one sorted batch,
# then every value is within k * eps * s0 of the reference, as in tests/batch.rs.
my $path = File::Spec->catfile( $Bin, ( File::Spec->updir ) x 2, qw(tests fixtures points.tsv) );
open my $fh, '<', $path or croak "$path: $!";
my @lines = <$fh>;
close $fh or croak "$path: $!";
my %cases;
my @order;
for my $line (@lines) {
    chomp $line;
    next if $line =~ /\A(?:\#|item\t)/msx;
    my ($item,  $case, $x,    $y,  $extra, $ext,  $t, $error,
        $value, undef, undef, $s0, undef,  undef, $k
    ) = split /\t/msx, $line;
    next if $item ne 'linear' && $item ne 'hermite';
    next if $error ne q{-};
    my $key = "$item $case $ext";
    push @order, $key if !$cases{$key};
    $cases{$key} //= {
        item => $item,
        x    => [ split /,/msx, $x ],
        y    => [ split /,/msx, $y ],
        d    => $extra eq q{-} ? undef : [ split /,/msx, $extra ],
        ext  => $ext eq 'end'  ? 1     : 0,
        rows => []
    };
    push @{ $cases{$key}{rows} }, [ $t, $value, $s0, $k ];
}
ok( scalar @order, 'reference cases were read' );
my $eps = 2**-52;
my $bad = 0;
for my $key (@order) {
    my $c    = $cases{$key};
    my @rows = sort { $a->[0] <=> $b->[0] } @{ $c->{rows} };
    my @t    = map  { $_->[0] } @rows;
    my $out
        = $c->{item} eq 'linear'
        ? linear_values_sorted( $c->{x}, $c->{y}, \@t, $c->{ext} )
        : cubic_values_sorted( $c->{x}, $c->{y}, $c->{d}, \@t, $c->{ext} );
    $bad++ if @{$out} != @rows;
    for my $i ( 0 .. $#rows ) {
        my ( undef, $want, $s0, $k ) = @{ $rows[$i] };
        $bad++ if abs( $out->[$i] - $want ) > $k * $eps * $s0;
    }
}
is( $bad, 0, 'sorted batch values meet the reference tolerance' );

# Invalid input throws.
isa_ok(
    dies { linear_values_sorted( [ 0, 1 ], [ 1, 2 ], [ 0.5, 1.5 ], 0 ) },
    ['Math::RiceMath::Interp::Error'],
    'point outside the knots is rejected without extrapolation'
);
isa_ok(
    dies { linear_values_sorted( [ 0, 0 ], [ 1, 2 ], [0.5], 0 ) },
    ['Math::RiceMath::Interp::Error::NotIncreasing'],
    'knots must increase'
);
isa_ok(
    dies { cubic_values_sorted( [ 0, 1 ], [ 1, 2 ], [1], [0.5], 0 ) },
    ['Math::RiceMath::Interp::Error::LengthMismatch'],
    'slopes need one entry per knot'
);
done_testing;
1;
