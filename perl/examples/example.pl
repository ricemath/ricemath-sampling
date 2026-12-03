use 5.020;
use strict;
use warnings;

use Math::RiceMath::Sampling qw(uniform_open exponential normal bernoulli stratified);

# Fixed words make this example repeatable; use a uniform random-bit source in applications.
my $rng = sub { return 1 << 63 };
printf "uniform: %.6f\n",     uniform_open( 1 << 63 );
printf "exponential: %.6f\n", exponential( 2, $rng );
printf "normal: %.6f\n",      normal( 10, 2, $rng );
printf "bernoulli: %d\n",     bernoulli( 0.25, $rng );
my @strata = (0) x 4;
stratified( \@strata, $rng );
printf "stratified: %s\n", join q{ }, map { sprintf '%.6f', $_ } @strata;

my $success = eval { exponential( -1, $rng ); 1 };
if ( !$success ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Sampling::Error::InvalidInput');
    printf "error: %s (%s)\n", $error->kind_name, $error->field;
}
