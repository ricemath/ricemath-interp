package main;
use strict;
use warnings;
use Test2::V0;
use Carp                   qw(croak);
use FindBin                qw($Bin);
use Math::RiceMath::Interp ();
use Math::RiceMath::Interp::Error;

# Read the native Rust function run produced by the gate's fixture_results
# example. Its f32 results are promoted to f64; pack f rounds them back.
my $path = $ENV{RICEMATH_INTERP_RESULTS} // "$Bin/../../target/perl/fixture_results.tsv";
open my $fh, '<', $path or croak "$path: $!";
my @lines = <$fh>;
close $fh or croak "$path: $!";
my %seen;
{
    local $ENV{RICEMATH_INTERP_LIB} = '/nonexistent/ricemath-interp';
    my $error = dies { call_public( 'check_grid', 'x', [ 0, 1 ], 2 ) };
    isa_ok( $error, ['Math::RiceMath::Interp::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_INTERP_LIB=.*default=/msx, 'both search locations' );
}

sub decode {
    my ($text) = @_;
    return [ map { unpack 'd>', pack 'H*', $_ } split /,/msx, $text ];
}

sub call_public {
    my ( $name, @args ) = @_;
    return Math::RiceMath::Interp->can($name)->(@args);
}

sub replay {
    my ( $name, $rule, $args ) = @_;
    my @a = @{$args};
    if ( $name =~ /\Afind_interval(?:_f32)?\z/msx ) {
        my $t = shift @a;
        return [ call_public( $name, \@a, $t ) ];
    }
    if ( $name =~ /\A(?:bilinear|bicubic)(?:_f32)?\z/msx ) {
        my ( $px, $py, $nx, $ny ) = splice @a, 0, 4;
        my @x    = splice @a, 0, $nx;
        my @y    = splice @a, 0, $ny;
        my @z    = splice @a, 0, $nx * $ny;
        my @args = ( \@x, \@y, \@z );
        push @args, \@a if $name =~ /bicubic/msx;
        my $result = call_public( $name, @args, [ $px, $py ], $rule );
        return [ @{$result}{qw(value dx dy)} ];
    }
    if ( $name =~ /bicubic_slopes/msx ) {
        my ( $nx, $ny ) = splice @a, 0, 2;
        my @x    = splice @a, 0, $nx;
        my @y    = splice @a, 0, $ny;
        my @work = (0) x ( 3 * ( $nx > $ny ? $nx : $ny ) );
        my @d    = (0) x ( 3 * $nx * $ny );
        call_public( $name, \@x, \@y, \@a, \@work, \@d );
        return \@d;
    }
    my @end  = $name =~ /cubic_spline/msx ? splice @a, 0, 2 : ();
    my $n    = shift @a;
    my @x    = splice @a, 0, $n;
    my @d    = (0) x $n;
    my @work = (0) x ( 2 * $n );
    my @args = ( \@x, \@a );
    push @args, { kind => $rule, left => $end[0], right => $end[1] } if @end;
    push @args, \@work if $name =~ /spline/msx;
    call_public( $name, @args, \@d );
    return \@d;
}

sub replay_lines {
    for my $line (@lines) {
        chomp $line;
        my ( $tag, $precision, $file, $case, $name, $rule, $args, $status, $expected )
            = split /\t/msx, $line;
        next if $tag ne 'C' || $status || !Math::RiceMath::Interp->can($name);
        my $public = $name . ( $precision eq 'f32' ? '_f32' : q{} );
        next if ( $seen{$public} // 0 ) >= 2;
        my $got  = replay( $public, $rule, decode($args) );
        my $pack = $precision eq 'f32' ? 'f*' : 'd*';
        is( pack( $pack, @{$got} ),
            pack( $pack, @{ decode($expected) } ),
            "$public $case Rust bits"
        );
        $seen{$public}++;
    }
    return;
}
replay_lines();

sub errors {
    for my $suffix ( q{}, '_f32' ) {
        for my $x ( [ 0, 1 ], [ -2, 0, 3 ] ) {
            is( call_public( "check_grid$suffix",   'x', $x, 2 ), undef, 'valid grid' );
            is( call_public( "check_values$suffix", 'v', $x, scalar @{$x} ), undef,
                'valid values' );
        }
        for my $name (
            qw(akima_slopes makima_slopes pchip_slopes periodic_spline_slopes
            cubic_spline_slopes bilinear bicubic_slopes bicubic)
            )
        {
            my @args = ( [1], [1] );
            push @args, [1] if $name =~ /bi(?:linear|cubic)/msx;
            push @args, { kind => 0, left => 0, right => 0 } if $name eq 'cubic_spline_slopes';
            push @args, [ 0, 0, 0 ] if $name =~ /spline|bicubic_slopes/msx;
            push @args, [ 0, 0, 0 ] if $name eq 'bicubic';
            push @args,
                $name =~ /slopes/msx
                ? ( $name eq 'bicubic_slopes' ? [ 0, 0, 0 ] : [0] )
                : ( [ 1, 1 ], 0 );
            my $error = dies { call_public( "$name$suffix", @args ) };
            isa_ok( $error, ['Math::RiceMath::Interp::Error::TooFewPoints'] );
            is( [ $error->kind, $error->position, $error->field, $error->found ],
                [ 1,            0,                'x',           1 ],
                'C error detail'
            );
            is( $error->expected, $name =~ /periodic/msx ? 3 : 2, 'C needed count' );
            is( $error->index,    undef,                          'unset numeric field' );
        }
        my $error = dies { call_public( "check_grid$suffix", 'knots', [ 0, 0 ], 2 ) };
        isa_ok( $error, ['Math::RiceMath::Interp::Error::NotIncreasing'] );
        is( [ $error->index, $error->field, $error->status ],
            [ 1,             'knots',       258 ],
            'index and custom name'
        );
        $error = dies { call_public( "check_values$suffix", 'data', [1], 2 ) };
        isa_ok( $error, ['Math::RiceMath::Interp::Error::LengthMismatch'] );
        is( [ $error->expected, $error->found ], [ 2, 1 ], 'length detail' );
    }
    return;
}
errors();
open my $pod, '<', "$Bin/../lib/Math/RiceMath/Interp.pm" or croak $!;
my $text = do { local $/ = undef; <$pod> };
close $pod or croak $!;
($text) = ( split /__END__/msx, $text )[1];
for my $name (@Math::RiceMath::Interp::EXPORT_OK) {
    like( $text, qr/\b\Q$name\E\b/msx, "$name documented" );
    is( $seen{$name}, 2, "$name has two native cases" ) if $name !~ /check_/msx;
}
done_testing;
1;
