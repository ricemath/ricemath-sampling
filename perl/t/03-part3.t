package main;

use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use FindBin qw($Bin);

BEGIN {
    for my $module ( [ 'Test2::V0', 'Test2::V0' ], [ 'FFI::Platypus', 'FFI::Platypus::Buffer' ] ) {
        next if eval { require "$_.pm" =~ s{::}{/}grmsx for @{$module}; 1 };    ## no critic (Modules::RequireBarewordIncludes) -- loads test dependencies by name
        print "1..0 # SKIP $module->[0] is not installed\n";
        exit 0;
    }
    Test2::V0->import;
    require Math::RiceMath::Sampling;
}

my @NAMES = qw(gamma beta chi_squared student_t dirichlet fisher_f poisson binomial bernoulli
    bernoulli_ratio geometric hypergeometric multinomial stratified latin_hypercube
    latin_hypercube_centred jittered_grid choose_sorted reservoir_offer reservoir_skip_start
    reservoir_skip_next weighted_reservoir_offer);
# Given the part 3 API, when loaded, then all functions and precision twins exist.
for my $name (@NAMES) {
    can_ok( 'Math::RiceMath::Sampling', [ $name, "${name}_f32" ] );
}

done_testing;

1;
