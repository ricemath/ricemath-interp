package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use File::Temp qw(tempfile);
use FindBin qw($Bin);

my $root = File::Spec->catdir( $Bin, File::Spec->updir );
my $doc  = File::Spec->catfile( $root, File::Spec->updir, 'docs', 'perl.md' );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

# Skip the file when the module or the C library cannot load.
my $loaded = eval {
    require Math::RiceMath::Interp;
    Math::RiceMath::Interp::check_grid( 'x', [ 0, 1 ], 2 );
    1;
};
if ( !$loaded ) {
    plan skip_all => 'the C library or FFI::Platypus is not available';
}

my $text = slurp($doc);
my $count = 0;

# Each function section holds a perl block, then a text block with its output.
while ( $text =~ /^```perl\n(.*?)^```\n\n```text\n(.*?)^```$/gmsx ) {
    my ( $code, $want ) = ( $1, $2 );
    next if $code !~ /^use\ Math::RiceMath::Interp\ qw\(/msx;
    my ( $fh, $file ) = tempfile( 'page-example-XXXXXX', TMPDIR => 1, UNLINK => 1 );
    print {$fh} "use strict;\nuse warnings;\n$code\n" or croak "write: $!";
    close $fh or croak "close: $!";
    open my $pipe, '-|', $^X, '-I', File::Spec->catdir( $root, 'lib' ), $file
        or croak "run $file: $!";
    local $/ = undef;
    my $got = <$pipe>;
    close $pipe or croak "example failed: $?";
    $count++;
    is( $got, $want, "page example $count prints the text of the page" );
}

ok( $count >= 11, 'the page has an example for each function' );

done_testing;

1;
