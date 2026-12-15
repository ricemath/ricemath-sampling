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

# MakeMaker adds metadata entries with descriptions to the packed MANIFEST.
s/\s.*\z//msx for @listed;
@listed = sort grep { !/\AMETA[.](?:yml|json)\z/msx } @listed;
close $manifest;
my @found;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $path = $File::Find::name;
            $path =~ s{\A\Q$dist\E/}{}msx;
            return
                if $path =~ m{\A(?:META[.](?:yml|json)|MYMETA[.].*|Makefile|pm_to_blib)\z}msx;
            return if $path =~ m{\Ablib/}msx;
            return if $path =~ m{\At/example_\d+[.]pl\z}msx;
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
require Math::RiceMath::Sampling::Library;
SKIP: {
    my $found = eval { Math::RiceMath::Sampling::Library::find() };
    skip 'no native library installed: module load skipped', ( -f "$dist/../Cargo.toml" ? 3 : 1 )
        if !$found;
    ok( lives { require Math::RiceMath::Sampling; }, 'module loads' );
    if ( -f "$dist/../Cargo.toml" ) {
        open my $cargo, '<', "$dist/../Cargo.toml";
        my $text = do { local $/ = undef; <$cargo> };
        my ($version) = $text =~ /^version\s*=\s*"([^"]+)"/msx;
        close $cargo;
        ok( defined $version, 'Cargo.toml declares a version' );
        ( my $perl_version = $Math::RiceMath::Sampling::VERSION ) =~ s/\Av//msx;
        is( $perl_version, $version, 'Perl and Cargo versions agree' );
    }
}

# Given the CPAN workflow, when its release rules are read, then it builds and tests the tarball and gates upload on tag pushes.
SKIP: {
    my $workflow = "$dist/../.github/workflows/cpan.yml";
    skip 'repository checkout required', 15 if !-f $workflow;
    open my $yml, '<', $workflow;
    my $text = do { local $/ = undef; <$yml> };
    close $yml;
    like(
        $text,
        qr/tags:\s*\[\s*'v[*]',\s*'perl-v[*]'\s*\]/msx,
        'workflow triggers on v* and perl-v* tags'
    );
    like( $text, qr/^\s*workflow_dispatch:/msx, 'workflow has a manual trigger' );
    like(
        $text,
        qr/^\s*publish:.*?^\s*environment:\s*cpan\b/msx,
        'publish job uses environment cpan'
    );
    like(
        $text,
        qr{fastapi[.]metacpan[.]org/v1/release/Math-RiceMath-Sampling-}msx,
        'workflow checks MetaCPAN for duplicates'
    );
    like( $text, qr/if:.*github[.]event_name.*push/msx, 'publish requires a push event' );
    like( $text, qr/refs\/tags\/v/msx,                  'publish accepts v tags' );
    like( $text, qr/refs\/tags\/perl-v/msx,             'publish accepts perl-v tags' );
    my ($publish) = $text =~ /^\s*publish:(.*)\z/msx;
    ok( defined $publish && $publish =~ /cpan-upload\s+-u\s+"\$PAUSE_USER"/msx,
        'cpan-upload is in the publish job' );
    like( $text, qr/cargo\ build/msx,           'workflow builds with Cargo' );
    like( $text, qr/ricemath-sampling-capi/msx, 'workflow builds the C library' );
    like( $text, qr/make\ distcheck/msx,        'workflow checks the distribution' );
    like( $text, qr/tar\ -xzf/msx,              'workflow unpacks the tarball' );
    like( $text, qr/RICEMATH_SAMPLING_LIB/msx,  'workflow sets the C library path' );
    like( $text, qr/make\ test/msx,             'workflow tests the unpacked tarball' );
}

done_testing;

1;
