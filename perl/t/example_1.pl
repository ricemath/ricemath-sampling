use 5.020;
use strict;
use warnings;
use Math::RiceMath::Sampling qw(uniform_open);

printf "%.6g\n", uniform_open( 1 << 63 );
