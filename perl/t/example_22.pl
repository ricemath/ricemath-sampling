use 5.020;
use strict;
use warnings;
use Math::RiceMath::Sampling qw(alias_build alias_sample);

my $rng = [ (0x9e3779b97f4a7c15, 0xbf58476d1ce4e5b9, 0x94d049bb133111eb, 0x2545f4914f6cdd1d) x 8 ];
my @weights   = ( 3, 1, 2 );
my @threshold = (0) x 3;
my @alias     = (0) x 3;
my @work      = (0) x 3;
my $total = alias_build( \@weights, \@threshold, \@alias, \@work );
say alias_sample( \@threshold, \@alias, $total, $rng );
