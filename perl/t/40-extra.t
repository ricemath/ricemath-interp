package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/../lib";
use Math::RiceMath::Interp          ();
use Math::RiceMath::Interp::Extra   ();
use Math::RiceMath::Interp::Splines ();

my $root = "$Bin/../..";
plan( skip_all => 'repository checkout required' )
    if !-e "$root/capi/include/ricemath_interp.h";

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

# Coverage: every function of the C header is exported, or it is named here with its reason.
my %except = (
    aaa_work_len              => 'the module sizes the work array itself',
    bspline_work_len          => 'the module sizes the work array itself',
    rbf_coef_len              => 'the module sizes the arrays itself',
    rbf_tail_len              => 'the module sizes the arrays itself',
    rbf_work_len              => 'the module sizes the arrays itself',
    smoothing_spline_work_len => 'the module sizes the work array itself',
    tricubic_slopes_len       => 'the module sizes the slopes array itself',
    version                   => 'the module has the package variable VERSION',
    error_kind      => 'errors are exception classes, no status number reaches the caller',
    error_kind_name => 'errors are exception classes, no status number reaches the caller',
    status_name     => 'errors are exception classes, no status number reaches the caller',
);
my %have = map { $_ => 1 } (
    @Math::RiceMath::Interp::EXPORT_OK,
    @Math::RiceMath::Interp::Splines::EXPORT_OK,
    @Math::RiceMath::Interp::Extra::EXPORT_OK
);
my $header = slurp("$root/capi/include/ricemath_interp.h");
my %names;
for my $name ( $header =~ /\brm_interp_(\w+?)\(/gmsx ) {
    $name =~ s/_f32\z//msx;

    # The number forms of this language come with their own task.
    my $base = $name;
    $base =~ s/_(?:ratio|i64)\z//msx;
    next if $base ne $name && $have{$base};
    $names{$name} = 1;
}
my @missing = sort grep { !$have{$_} && !$except{$_} } keys %names;
is( \@missing, [], 'every function of the C header is in Perl, or has a reason' );
my @stale = sort grep { $have{$_} } keys %except;
is( \@stale, [], 'no excepted name is in the module' );

# Replay of the files of the Rust tests.
sub list {
    my ($text) = @_;
    return [ map { $_ + 0 } split /;/msx, $text ];
}

sub rows {
    my ($file) = @_;
    open my $fh, '<', "$root/tests/$file" or croak "$file: $!";
    chomp( my @lines = <$fh> );
    close $fh or croak "$file: $!";
    return map { [ split /\t/msx, $_, -1 ] } grep { !/\A\#/msx && length } @lines;
}

my $bad = 0;
for my $r ( rows('aaa_data/aaa.tsv') ) {
    my $tol = $r->[0] eq 'rational33' ? 1e-12 : 1e-8;
    my $fit = Math::RiceMath::Interp::Extra::aaa_fit(
        list( $r->[3] ),
        list( $r->[4] ),
        $r->[1] + 0,
        $r->[2] + 0
    );
    my ( $q, $e ) = ( list( $r->[5] ), list( $r->[6] ) );
    for my $i ( 0 .. $#{$q} ) {
        my $got   = Math::RiceMath::Interp::Extra::aaa_eval( $fit, $q->[$i] );
        my $scale = abs( $e->[$i] ) > 1 ? abs $e->[$i] : 1;
        $bad++ if abs( $got - $e->[$i] ) / $scale >= $tol;
    }
}
is( $bad, 0, 'aaa_fit and aaa_eval replay' );

$bad = 0;
for my $r ( rows('fd_weights_data/fd_weights.tsv') ) {
    my $want = list( $r->[4] );
    my $got
        = Math::RiceMath::Interp::Extra::fd_weights( $r->[1] + 0, list( $r->[2] ), $r->[3] + 0 );
    my $scale = 0;
    for ( @{$want} ) { $scale = abs if abs > $scale }
    $scale = 1 if $scale < 1e-300;
    $bad++     if @{$got} != @{$want};
    for my $i ( 0 .. $#{$want} ) {
        $bad++ if abs( $got->[$i] - $want->[$i] ) > 1e-12 * $scale;
    }
}
is( $bad, 0, 'fd_weights replay' );

# Small checks with known answers.
is( Math::RiceMath::Interp::Extra::noise_gain( [ 3, 4 ] ), 5, 'noise_gain of 3 and 4' );
is( Math::RiceMath::Interp::Extra::linear_eval( [ 0, 1, 2 ], [ 0, 2, 4 ], 1.5, 0 ),
    3, 'linear_eval' );
is( Math::RiceMath::Interp::Extra::linear_integral( [ 0, 1, 2 ], [ 0, 2, 4 ], 0, 2, 0 ),
    4, 'linear_integral' );
is( Math::RiceMath::Interp::Extra::idw_value( 1, [ 0, 2 ], [ 1, 3 ], 2, [1] ),
    2, 'idw_value midpoint' );
my $u = Math::RiceMath::Interp::Extra::linear_u( [ 0, 1 ], [ 0, 2 ], [ 0, 0 ], 0.5 );
is( [ $u->{value}, $u->{uncertainty} ], [ 1, 0 ], 'linear_u without uncertainty' );

# Invalid input: the caller gets the error classes of the folder.
my $e = dies { Math::RiceMath::Interp::Extra::aaa_fit( [ 0, 1, 1, 2 ], [ 1, 2, 3, 4 ], 1e-8, 4 ) };
ok( $e, 'aaa_fit with a repeated point throws' );
$e = dies { Math::RiceMath::Interp::Extra::aaa_fit( [ 0, 1, 2, 3 ], [ 1, 2, 3 ], 1e-8, 4 ) };
isa_ok( $e, ['Math::RiceMath::Interp::Error::LengthMismatch'], 'aaa_fit length' );
$e = dies { Math::RiceMath::Interp::Extra::fd_weights( 0, [0], 1 ) };
ok( $e, 'fd_weights with one node throws' );
$e = dies { Math::RiceMath::Interp::Extra::linear_u( [ 0, 1 ], [ 0, 2 ], [0], 0.5 ) };
isa_ok( $e, ['Math::RiceMath::Interp::Error::LengthMismatch'], 'linear_u length' );
$e = dies {
    Math::RiceMath::Interp::Extra::linear3( [ 0, 1 ], [ 0, 1 ], [ 0, 1 ], [ (0) x 8 ], [ 0, 0 ], 0 )
};
isa_ok( $e, ['Math::RiceMath::Interp::Error::LengthMismatch'], 'linear3 point length' );
done_testing;
1;
