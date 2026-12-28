package main;

# Each perl block of docs/perl.md runs as a program of its own (exit 0);
# a text block that follows it is the expected output.

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use IPC::Open3 qw(open3);
use Symbol     qw(gensym);
use File::Temp qw(tempdir);
use FindBin    qw($Bin);

BEGIN {
    my $up = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
    plan( skip_all => 'repository checkout required' )
        if !-e File::Spec->catfile( $up, '.git' );
}

my $root = File::Spec->catdir( $Bin,  File::Spec->updir );
my $lib  = File::Spec->catdir( $root, 'lib' );
my $doc  = File::Spec->catfile( $root, File::Spec->updir, 'docs', 'perl.md' );

# Blocks that are no program (a form with names in place of values), with the reason.
my %not_a_program = ();

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

# Returns a list of [ index, program text, expected output or undef ].
sub perl_blocks {
    my ($text) = @_;
    my @lines  = split /\n/msx, $text;
    my @found;
    my $i = 0;
    while ( $i < @lines ) {
        if ( $lines[$i] !~ /\A```perl\z/msx ) {
            $i++;
            next;
        }
        my $start = $i + 1;
        my $end   = $start;
        $end++ while $end < @lines && $lines[$end] !~ /\A```\z/msx;
        my $code = join "\n", @lines[ $start .. $end - 1 ];
        my $j    = $end + 1;
        $j++ while $j < @lines && ( $lines[$j] =~ /\A\s*\z/msx || $lines[$j] =~ /\A<!--/msx );
        my $expected;

        if ( $j < @lines && $lines[$j] =~ /\A```text\z/msx ) {
            my $k = $j + 1;
            my @want;
            while ( $k < @lines && $lines[$k] !~ /\A```\z/msx ) {
                push @want, $lines[$k];
                $k++;
            }
            $expected = join "\n", @want;
        }
        push @found, [ scalar @found + 1, $code, $expected ];
        $i = $end + 1;
    }
    return @found;
}

sub run_program {
    my ($code) = @_;
    my $dir    = tempdir( CLEANUP => 1 );
    my $file   = File::Spec->catfile( $dir, 'example.pl' );
    open my $fh, '>', $file or croak "$file: $!";
    print {$fh} $code, "\n" or croak "$file: $!";
    close $fh or croak "$file: $!";
    my $err = gensym();
    my $pid = open3( my $in, my $out_fh, $err, $^X, '-I', $lib, $file );
    close $in or croak "$file: $!";
    my $out = do { local $/ = undef; <$out_fh> }
        // q{};
    my $msg = do { local $/ = undef; <$err> }
        // q{};
    waitpid $pid, 0;
    return ( $out . $msg, $? >> 8 );
}

my $text   = slurp($doc);
my @blocks = perl_blocks($text);
ok( scalar @blocks > 0, 'the document has perl blocks' );

for my $block (@blocks) {
    my ( $n, $code, $expected ) = @{$block};
    next if exists $not_a_program{$n};
    my ( $out, $status ) = run_program($code);
    is( $status, 0, "perl block $n runs as a program with exit code 0" );
    next if !defined $expected;
    my @want = split /\n/msx, $expected;
    my @got  = split /\n/msx, $out;
    is( \@got, \@want, "perl block $n prints the text block that follows it" );
}

done_testing;

1;
