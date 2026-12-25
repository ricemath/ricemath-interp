package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/../lib";
use Math::RiceMath::Interp::Splines
    qw(floater_hormann_weights barycentric_rational_eval barycentric_rational_derivative
    floater_hormann floater_hormann_f32 floater_hormann_weights_f32 barycentric_rational_eval_f32);

my $x = [ 0.0, 0.3, 0.5, 1.1, 1.4, 2.0, 2.7 ];
sub p  { my ($t) = @_; return 1 - 2 * $t + 0.5 * $t * $t - $t**3 }
sub dp { my ($t) = @_; return -2 + $t - 3 * $t * $t }
my $y = [ map { p($_) } @{$x} ];
my $w = floater_hormann_weights( $x, 3 );
for my $t ( 0.1, 0.77, 1.25, 1.9, 2.4 ) {
    ok( abs( barycentric_rational_eval( $x, $y, $w, $t ) - p($t) ) < 1e-11,       "value $t" );
    ok( abs( barycentric_rational_derivative( $x, $y, $w, $t ) - dp($t) ) < 1e-9, "derivative $t" );
    ok( abs( floater_hormann( $x, $y, 3, $t ) - p($t) ) < 1e-11,                  "one call $t" );
}
my $wf = floater_hormann_weights_f32( $x, 3 );
ok( abs( barycentric_rational_eval_f32( $x, $y, $wf, 1.25 ) - p(1.25) ) < 1e-3, 'f32 value' );
ok( abs( floater_hormann_f32( $x, $y, 3, 1.25 ) - p(1.25) ) < 1e-3,             'f32 one call' );
ok( dies { floater_hormann( $x, $y, 3, 9.0 ) },                  'outside the nodes dies' );
ok( abs( floater_hormann( $x, $y, 3, 9.0, 1 ) - p(9.0) ) < 1e-6, 'formula past the ends' );
ok( dies { floater_hormann_weights( $x, 7 ) },                   'd too large dies' );
done_testing;
1;
