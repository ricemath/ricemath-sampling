package main;

use 5.020;
use strict;
use warnings;
use autodie qw(open close);

use File::Find qw(find);
use FindBin    qw($Bin);

BEGIN {
    if ( !eval { require Test2::V0; Test2::V0->import; 1; } ) {
        print "1..0 # SKIP Test2::V0 is not installed\n";
        exit 0;
    }
}

# Given the dist, when its inventory is read, then MANIFEST covers every file.
my $dist = "$Bin/..";
open my $manifest, '<', "$dist/MANIFEST";
my @listed = <$manifest>;
chomp @listed;
@listed = sort @listed;
close $manifest;
my @found;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $path = $File::Find::name;
            $path =~ s{\A\Q$dist\E/}{}msx;
            return if $path =~ m{\A(?:META[.](?:yml|json)|MYMETA[.].*)\z}msx;
            push @found, $path;
        },
    },
    $dist,
);
is( \@listed, [ sort @found ], 'MANIFEST lists every distribution file exactly once' );
for my $path (@listed) {
    ok( -f "$dist/$path", "MANIFEST entry exists: $path" );
}

# Given the crate version, when the module loads, then its version agrees.
ok( lives { require Math::RiceMath::Sampling; }, 'module loads' );
if ( -f "$dist/../Cargo.toml" ) {
    open my $cargo, '<', "$dist/../Cargo.toml";
    my $version;
    while ( my $line = <$cargo> ) {
        if ( $line =~ /\Aversion\s*=\s*"([^"]+)"/msx ) {
            $version = $1;
            last;
        }
    }
    close $cargo;
    ok( defined $version, 'Cargo.toml declares a version' );
    ( my $perl_version = $Math::RiceMath::Sampling::VERSION ) =~ s/\Av//msx;
    is( $perl_version, $version, 'Perl and Cargo versions agree' );
}

done_testing;

1;
