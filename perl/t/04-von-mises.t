package main;

use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use FindBin qw($Bin);

BEGIN {
    for my $module (qw(Test2::V0 FFI::Platypus)) {
        ( my $file = "$module.pm" ) =~ s{::}{/}gmsx;
        next if eval { require $file; 1 };    ## no critic (Modules::RequireBarewordIncludes) -- loads test dependencies by name
        print "1..0 # SKIP $module is not installed\n";
        exit 0;
    }
    Test2::V0->import;
}

plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";

require Math::RiceMath::Sampling;
Math::RiceMath::Sampling->import(qw(von_mises von_mises_f32 uniform_below));

my $PI    = 4 * atan2 1, 1;
my $DRAWS = 200_000;

# A small random source (SplitMix64) that returns 64-bit words.
sub splitmix {
    my ($state) = @_;
    return sub {
        use integer;
        $state += 0x9e3779b97f4a7c15;
        my $z = $state;
        $z = ( $z ^ ( ( $z >> 30 ) & 0x3ffffffff ) ) * 0xbf58476d1ce4e5b9;
        $z = ( $z ^ ( ( $z >> 27 ) & 0x1fffffffff ) ) * 0x94d049bb133111eb;
        return $z ^ ( ( $z >> 31 ) & 0x1ffffffff );
    };
}

# Given the reference file, when 200000 angles are drawn per row, then the mean cosine agrees.
open my $file, '<', "$Bin/../../tests/fixtures/von_mises.tsv";
chomp( my @lines = <$file> );
my @rows = grep { length && !/^\#/msx } @lines;
close $file;
ok( @rows >= 5, 'the reference file has rows' );
my $bound = 5 * 0.71 / sqrt $DRAWS;
for my $row (@rows) {
    my ( undef, $k, $mean ) = split /\t/msx, $row;
    my ( $sum, $bad ) = ( 0, 0 );
    my $rng = splitmix(11);
    for ( 1 .. $DRAWS ) {
        my $x = von_mises( 0, $k, $rng );
        $bad++ if !( $x > -$PI - 1e-12 && $x <= $PI );
        $sum += cos $x;
    }
    is( $bad, 0, "k $k: every angle is in range" );
    ok( abs( $sum / $DRAWS - $mean ) < $bound, "k $k: mean cosine agrees" );
}

# Given the single-precision form, when it draws, then the angle is in range.
my $f = von_mises_f32( 0.5, 2, splitmix(3) );
ok( $f > -3.1416 && $f <= 3.1416, 'the f32 angle is in range' );

# Given a bad input, when called, then the C status and the field name come back as an error object.
my $bad_k = dies { von_mises( 0, -1, splitmix(3) ) };
ok( $bad_k->isa('Math::RiceMath::Sampling::Error::InvalidInput'),
    'a negative concentration gives InvalidInput' );
is( $bad_k->field,    'concentration', 'the field is concentration' );
is( $bad_k->position, 1,               'the position is 1' );
my $bad_loc = dies { von_mises( 9**9**9 / 9**9**9, 1, splitmix(3) ) };
is( $bad_loc->field, 'location', 'a NaN location names location' );

# Given a source that dies, when called, then its own error comes back and the library still works.
my $boom = dies {
    von_mises( 0, 1, sub { die "boom\n" } )
};
is( $boom, "boom\n", 'the error of the source passes through' );
ok( uniform_below( 10, splitmix(5) ) < 10, 'the library works after the error' );

done_testing;

1;
