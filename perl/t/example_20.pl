use 5.020;
use strict;
use warnings;
use Math::RiceMath::Sampling qw(geometric);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
printf "%d\n", geometric( 0.2, $rng );
