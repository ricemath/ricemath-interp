package main;

use strict;
use warnings;
use Test2::V0;
use Carp    qw(croak);
use version ();
use File::Find;
use File::Spec;
use FindBin qw($Bin);

my $root = File::Spec->catdir( $Bin, File::Spec->updir );

sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my @lines = <$fh>;
    close $fh or croak "$path: $!";
    return @lines;
}

sub clean_line {
    my ($line) = @_;
    $line =~ s/\s+\z//msx;
    return $line;
}

my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gmsx;
            return if $rel =~ m{\A(?:MY)?META[.](?:yml|json)\z}msx;
            return if $rel =~ m{\A(?:Makefile|pm_to_blib)\z}msx;
            return if $rel =~ m{\Ablib/}msx;
            $on_disk{$rel} = 1;
            return;
        },
    },
    $root
);

my %listed = map { ( ( split /\s/msx, clean_line($_) )[0] => 1 ) }
    grep {/\S/msx} read_lines( File::Spec->catfile( $root, 'MANIFEST' ) );

for my $f ( sort keys %on_disk ) {
    ok( $listed{$f}, "on disk and in MANIFEST: $f" );
}
for my $f ( sort keys %listed ) {
    next if $f =~ m{\A(?:MY)?META[.](?:yml|json)\z}msx;
    ok( -f File::Spec->catfile( $root, split m{/}msx, $f ), "in MANIFEST and on disk: $f" );
}

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
ok( lives { require Math::RiceMath::Interp; 1 },          'module loads' );
ok( version::is_strict($Math::RiceMath::Interp::VERSION), 'VERSION is a strict version' );
if ( -f $cargo ) {
    my ($version) = map { /^version\s*=\s*"([^"]+)"/msx ? ($1) : () } read_lines($cargo);
    ( my $have = $Math::RiceMath::Interp::VERSION ) =~ s/\Av//msx;
    is( $have, $version, 'VERSION equals Cargo.toml' );
}

done_testing;

1;
