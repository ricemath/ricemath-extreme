package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Extreme qw(gev_cdf);

# Given a valid GEV input, when called, then the binding returns a probability.
ok( gev_cdf( 0, 0, 1, 0 ) > 0, q{GEV binding exists} );
done_testing;

1;
