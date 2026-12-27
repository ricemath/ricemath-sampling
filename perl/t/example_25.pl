use 5.020;
use strict;
use warnings;
use Math::RiceMath::Sampling qw(reservoir_offer);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
my @items = (0) x 3;
my $seen  = 0;
reservoir_offer( \@items, \$seen, $_, $rng ) for 1 .. 10;
say "[@items] $seen";
