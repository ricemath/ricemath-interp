package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Interp qw(check_grid check_values find_interval akima_slopes
    makima_slopes pchip_slopes periodic_spline_slopes cubic_spline_slopes
    bilinear bicubic_slopes bicubic);

# Expected values below will be replaced by replay of the native Rust trace
# produced by the gate, not by decimal values transcribed from fixtures.
ok( lives { check_grid( "x", [ 0, 1 ], 2 ) }, grid
