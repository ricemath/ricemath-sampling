package main;

use 5.020;
use strict;
use warnings;
use autodie      qw(open close);
use File::Find   qw(find);
use File::Spec   ();
use File::Temp   qw(tempfile);
use FindBin      qw($Bin);
use Pod::Checker ();
use Test2::V0;
use lib "$Bin/../lib";

sub read_text {
    my ($path) = @_;
    open my $file, '<', $path;
    my $text = do { local $/ = undef; <$file> };
    close $file;
    return $text;
}

my $dist   = File::Spec->rel2abs("$Bin/..");
my $lib    = "$dist/lib";
my $source = read_text("$lib/Math/RiceMath/Sampling.pm");
my ( undef, $pod ) = split /^__END__\s*$/msx, $source, 2;
$pod //= q{};

# Given all modules, when Pod::Checker reads them, then no error or warning is found.
my @modules;
find(
    {   no_chdir => 1,
        wanted   => sub {
            push @modules, $File::Find::name if -f $File::Find::name && /[.]pm\z/msx;
        }
    },
    $lib
);
ok( scalar @modules, 'distribution contains Perl modules' );
for my $path ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $path, File::Spec->devnull );
    is( $checker->num_errors,   0, "$path has no POD errors" );
    is( $checker->num_warnings, 0, "$path has no POD warnings" );
}

# Given the main POD, when headings are read, then all CPAN sections occur in order.
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE'
);
my @headings = $pod =~ /^=head1\s+([^\n]+)$/gmsx;
is( \@headings, \@required, '13 standard sections in order' );
like( $pod, qr{https://justanyone[.]com}msx, 'copyright holder home page' );

require Math::RiceMath::Sampling::Library;
my $native = eval { Math::RiceMath::Sampling::Library::find() };
ok( $native || !$ENV{RICEMATH_SAMPLING_LIB}, 'an explicit native library must exist' );
my @exports;
if ($native) {
    require Math::RiceMath::Sampling;
    @exports = @Math::RiceMath::Sampling::EXPORT_OK;
}
else {
    # Without a native library, derive the same names from the declarative export table.
    my ($table) = $source =~ /my\s+\@TABLE\s*=\s*\((.*?)^\);/msx;
    my @base = ( $table // q{} ) =~ /\[\s*'([a-z_]+)'/gmsx;
    push @base, 'latin_hypercube_centred';
    @exports = map { ( $_, "${_}_f32" ) } @base;
}
ok( @exports > 2, 'public function inventory is nonempty' );

# Given every export, when its head2 is read, then it has nonempty documentation.
my %entries;
while ( $pod =~ /^=head2\s+([^\n]+)\n(.*?)(?=^=head[12]|\z)/gmsx ) {
    my ( $names, $body ) = ( $1, $2 );
    $entries{$names} = $body;
}
for my $name (@exports) {
    ok( defined $entries{$name} && $entries{$name} =~ /\S/msx,
        "$name has its own documented head2" );
    like( $entries{$name} // q{}, qr/\b\Q$name\E\(/msx, "$name has a call example" );
}

# Given the release, when Changes is read, then it names the current version.
my ($version) = $source =~ /our\s+\$VERSION\s*=\s*'v?([^']+)'/msx;
ok( defined $version,   'module declares its version' );
ok( -f "$dist/Changes", 'Changes is in the distribution' );
like(
    read_text("$dist/Changes"),
    qr/(?<![\d.])v?\Q$version\E(?![\d.])/msx,
    'Changes mentions the current version'
);

# Given SYNOPSIS, when its actual code runs, then it prints results and exits zero.
my ($synopsis) = $pod =~ /^=head1\s+SYNOPSIS\s*\n(.*?)(?=^=head1|\z)/msx;
my @code       = ( $synopsis // q{} ) =~ /^(?:[ ]{4}|\t)([^\n]*)$/gmsx;
my $program    = join "\n", @code;
like( $program, qr/use\s+strict/msx,                        'synopsis enables strict' );
like( $program, qr/use\s+warnings/msx,                      'synopsis enables warnings' );
like( $program, qr/use\s+Math::RiceMath::Sampling\s+qw/msx, 'synopsis imports functions' );
unlike( $program, qr/\$VERSION/msx, 'synopsis prints calculations, not the version' );
SKIP: {
    skip 'no native library installed on this machine', 2 if !$native;
    my ( $file, $path ) = tempfile( SUFFIX => '.pl', TMPDIR => 1, UNLINK => 1 );
    print {$file} "$program\n";
    close $file;
    open my $run, '-|', $^X, "-I$lib", $path;
    my $output = do { local $/ = undef; <$run> };
    close $run;
    is( $?, 0, 'extracted synopsis exits zero' );
    like( $output, qr/\S/msx, 'extracted synopsis prints nonempty output' );
}

done_testing;

1;
