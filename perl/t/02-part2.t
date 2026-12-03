package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Cosmo qw(growth_factor omega_matter);

is( growth_factor( { h0 => 70, om0 => 1 }, 0 ), 1, 'growth today' );
is( omega_matter( { h0 => 70, om0 => 1 }, 0 ), 1, 'matter today' );
done_testing;

1;
