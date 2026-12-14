import re

p = 'perl/t/00-dist.t'
s = open(p).read()
s = s.replace("use Carp qw(croak);", "use Carp qw(croak);\nuse version ();", 1)
s = s.replace(
    "            $rel =~ s{\\\\}{/}gmsx;\n",
    "            $rel =~ s{\\\\}{/}gmsx;\n"
    "            return if $rel =~ m{\\A(?:META|MYMETA)[.](?:yml|json)\\z|\\A(?:Makefile|Makefile[.]old|pm_to_blib)\\z|\\Ablib/}msx;\n",
    1)
a = s.index("my ($version)")
s = s[:a] + '''my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
ok( lives { require Math::RiceMath::Interp; 1 }, 'module loads' );
ok( version::is_strict($Math::RiceMath::Interp::VERSION), 'VERSION is a strict version' );
if ( -f $cargo ) {
    my ($version) = map { /^version\\s*=\\s*"([^"]+)"/msx ? ($1) : () } read_lines($cargo);
    ( my $have = $Math::RiceMath::Interp::VERSION ) =~ s/\\Av//msx;
    is( $have, $version, 'VERSION equals Cargo.toml' );
}

done_testing;

1;
'''
open(p, 'w').write(s)

chk = '''
BEGIN {
    my $up = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
    plan( skip_all => 'repository checkout required' )
        if !-e File::Spec->catfile( $up, '.git' );
}
'''
for f in ('20-docs', '21-dist'):
    p = 'perl/t/%s.t' % f
    s = open(p).read()
    s = re.sub(r"(use FindBin +qw\(\$Bin\);\n)", lambda m: m.group(1) + chk, s, 1)
    if f == '21-dist':
        s = s.replace("Math-RiceMath-Interp-*.tar.gz", "Math-RiceMath-Interp-v0.1.1.tar.gz")
    open(p, 'w').write(s)

p = 'perl/t/10-replay.t'
s = open(p).read()
s = s.replace("use FindBin qw($Bin);", "use File::Spec;\nuse FindBin qw($Bin);", 1)
s = s.replace("my $path = $ENV{RICEMATH_INTERP_RESULTS}\n", '''BEGIN {
    my $up = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
    plan( skip_all => 'repository checkout or RICEMATH_INTERP_RESULTS required' )
        if !$ENV{RICEMATH_INTERP_RESULTS} && !-e File::Spec->catfile( $up, '.git' );
}
my $path = $ENV{RICEMATH_INTERP_RESULTS}
''', 1)
open(p, 'w').write(s)

p = 'tools/gate.sh'
s = open(p).read()
m = 'prove -I perl/lib -r perl/t\n'
assert m in s
new = m + '''step "Perl: standalone tarball smoke test outside the repository"
perl_lib="$PWD/target/release/libricemath_interp_capi.so"
perl_tmp=$(mktemp -d)
cp -R perl "$perl_tmp/src"
(cd "$perl_tmp/src" && perl Makefile.PL >/dev/null && make distcheck >/dev/null && make dist >/dev/null)
mkdir "$perl_tmp/unpacked"
tar -xzf "$perl_tmp/src/Math-RiceMath-Interp-v0.1.1.tar.gz" -C "$perl_tmp/unpacked"
(cd "$perl_tmp/unpacked/Math-RiceMath-Interp-v0.1.1" && perl Makefile.PL >/dev/null && RICEMATH_INTERP_LIB="$perl_lib" make test)
'''
open(p, 'w').write(s.replace(m, new, 1))

p = 'perl/Makefile.PL'
s = open(p).read()
s = s.replace("    MIN_PERL", "    AUTHOR           => 'Kevin J. Rice <info@ricemath.com>',\n    MIN_PERL", 1)
s = s.replace("license => [qw(mit apache_2_0)] },", """license => [qw(mit apache_2_0)],
        resources => {
            homepage   => 'https://github.com/ricemath/ricemath-interp/blob/HEAD/docs/perl.md',
            repository => {
                type => 'git',
                url  => 'https://github.com/ricemath/ricemath-interp.git',
                web  => 'https://github.com/ricemath/ricemath-interp'
            },
            bugtracker => { web => 'https://github.com/ricemath/ricemath-interp/issues' },
        },
    },""", 1)
open(p, 'w').write(s)
