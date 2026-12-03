use strict;
use warnings;
use Test2::V0;
use File::Find;
use File::Spec;
use FindBin qw($Bin);

my $root = File::Spec->catdir( $Bin, File::Spec->updir );

my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gmsx;
            $on_disk{$rel} = 1;
        },
    },
    $root
);

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or die "MANIFEST: $!";
my %listed = map { s/\s+\z//msx; $_ => 1 } grep { /\S/msx } <$fh>;
close $fh;

for my $f ( sort keys %on_disk ) {
    ok( $listed{$f}, "on disk and in MANIFEST: $f" );
}
for my $f ( sort keys %listed ) {
    ok( -f File::Spec->catfile( $root, split m{/}msx, $f ), "in MANIFEST and on disk: $f" );
}

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cfh, '<', $cargo or die "Cargo.toml: $!";
my ($version) = map { /^version\s*=\s*"([^"]+)"/msx ? $1 : () } <$cfh>;
close $cfh;

require_ok('Math::RiceMath::Interp');
is( $Math::RiceMath::Interp::VERSION, $version, 'VERSION equals Cargo.toml' );

done_testing;
