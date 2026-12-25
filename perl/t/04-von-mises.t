package main;

use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use FindBin qw($Bin);

BEGIN {
    for my $module ( [ 'Test2::V0', 'Test2::V0' ], [ 'FFI::Platypus', 'FFI::Platypus::Buffer' ] ) {
        next if eval { require "$_.pm" =~ s{::}{/}grmsx for @{$module}; 1 };    ## no critic (Modules::RequireBarewordIncludes) -- loads a module by a computed name
        print "1..0 # SKIP $module->[0] is not installed\n";
        exit 0;
    }
    Test2::V0->import;
    require Math::RiceMath::Sampling::Library;
    plan( skip_all => 'no native library installed' )
        if !eval { Math::RiceMath::Sampling::Library::find(); 1 };
    require Math::RiceMath::Sampling;
    Math::RiceMath::Sampling->import(qw(von_mises von_mises_f32));
}

plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../tests/fixtures/von_mises.tsv";

# The SplitMix64 words of the fixtures of this repository; the products wrap as signed integers.
sub wrap_mul { use integer; return $_[0] * $_[1] }    ## no critic (Subroutines::RequireArgUnpacking) -- one-line helper on two arguments

sub splitmix {
    my ($seed) = @_;
    my $state = $seed;
    return sub {
        {
            use integer;
            $state = $state + 0x9E3779B97F4A7C15;
        }
        my $z = $state;
        $z = wrap_mul( ( $z ^ ( $z >> 30 ) ), 0xBF58476D1CE4E5B9 );
        $z = wrap_mul( ( $z ^ ( $z >> 27 ) ), 0x94D049BB133111EB );
        return $z ^ ( $z >> 31 );
    };
}

# Given the reference table, when the mean of cos is measured, then it is within 5 standard errors.
my @rows;
open my $table, '<', "$Bin/../../tests/fixtures/von_mises.tsv";
while ( my $line = <$table> ) {
    chomp $line;
    my @f = split /\t/msx, $line;
    next if $line =~ /^\#/msx || $f[0] ne 'von_mises' || $f[1] < 0.3 || $f[1] > 20;
    push @rows, [ $f[1] + 0, $f[2] + 0 ];
}
close $table;
is( scalar @rows, 5, 'five reference rows' );
my $n = 5000;
for my $row (@rows) {
    my ( $k, $want ) = @{$row};
    for my $name (qw(von_mises von_mises_f32)) {
        my $draw = \&{$name};
        my $rng  = splitmix(7);
        my @c    = map { cos( $draw->( 0.7, $k, $rng ) - 0.7 ) } 1 .. $n;
        my $mean = 0;
        $mean += $_ / $n for @c;
        my $var = 0;
        $var += ( $_ - $mean )**2 / ( $n - 1 ) for @c;
        my $tolerance = ( 5 * sqrt( $var / $n ) ) + ( $name =~ /f32/msx ? 1e-4 : 0 );
        ok( abs( $mean - $want ) <= $tolerance, "$name k=$k mean of cos" );
    }
}

# Given a negative concentration, when called, then InvalidInput is raised.
my $caught = dies { von_mises( 0, -1, splitmix(1) ) };
isa_ok( $caught, ['Math::RiceMath::Sampling::Error::InvalidInput'] );

# Given a source that dies, when called, then the error crosses no C frame.
like(
    dies {
        von_mises( 0, 1, sub { die "source failed\n" } )
    },
    qr/source[ ]failed/msx,
    'source error'
);

done_testing;

1;
