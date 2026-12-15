package main;
use 5.020;
use strict;
use warnings;
use autodie      qw(open close);
use File::Find   qw(find);
use File::Spec   ();
use FindBin      qw($Bin);
use Pod::Checker ();
use Test2::V0;
use lib "$Bin/../lib";

sub read_text {
    my ($path) = @_;
    open my $file, '<', $path;
    return do { local $/ = undef; <$file> };
}
my $dist   = File::Spec->rel2abs("$Bin/..");
my $lib    = "$dist/lib";
my $source = read_text("$lib/Math/RiceMath/Sampling.pm");
my ($pod)  = $source =~ /^__END__\s*$(.*)/msx;

# Given all modules, when Pod::Checker reads them, then no error or warning is found.
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name || !/[.]pm\z/msx;
            my $checker = Pod::Checker->new( -warnings => 2 );
            $checker->parse_from_file( $File::Find::name, File::Spec->devnull );
            is( $checker->num_errors + $checker->num_warnings,
                0, "$File::Find::name has no POD errors or warnings" );
        }
    },
    $lib
);

# Given the main POD, when headings are read, then all CPAN sections occur in order.
my @required = split /[|]/msx,
    'NAME|VERSION|SYNOPSIS|DESCRIPTION|INSTALLATION|EXPORTS|FUNCTIONS|ERRORS|'
    . 'NUMBER TYPES AND ACCURACY|SEE ALSO|SUPPORT|AUTHOR|COPYRIGHT AND LICENSE';
my @headings = $pod =~ /^=head1\s+([^\n]+)$/gmsx;
is( \@headings, \@required, '13 standard sections in order' );
like( $pod, qr{https://justanyone[.]com}msx, 'copyright holder home page' );
require Math::RiceMath::Sampling::Library;
my $native = eval { Math::RiceMath::Sampling::Library::find() };
ok( $native || !$ENV{RICEMATH_SAMPLING_LIB}, 'an explicit native library must exist' );

# A bare machine can check coverage from the declarative table without loading FFI.
my ($table) = $source =~ /my\s+\@TABLE\s*=\s*\((.*?)^\);/msx;
my @exports = map { ( $_, "${_}_f32" ) }
    ( ( $table // q{} ) =~ /\[\s*'([a-z_]+)'/gmsx, 'latin_hypercube_centred' );
if ($native) {
    require Math::RiceMath::Sampling;
    @exports = @Math::RiceMath::Sampling::EXPORT_OK;
}
ok( @exports > 2, 'public function inventory is nonempty' );

# Given every export, when its head2 is read, then it has nonempty documentation.
my %entries = $pod =~ /^=head2\s+([^\n]+)\n(.*?)(?=^=head[12]|\z)/gmsx;
like( $entries{$_} // q{}, qr/\b\Q$_\E\(/msx, "$_ has a call example" ) for @exports;

# Given the release, when Changes is read, then it names the current version.
my ($version) = $source =~ /our\s+\$VERSION\s*=\s*'v?([^']+)'/msx;
ok( defined $version, 'module declares its version' );
like(
    read_text("$dist/Changes"),
    qr/(?<![\d.])v?\Q$version\E(?![\d.])/msx,
    'Changes exists and mentions the current version'
);

# Given SYNOPSIS, when its actual code runs, then it prints results and exits zero.
my ($synopsis) = $pod =~ /^=head1\s+SYNOPSIS\s*\n(.*?)(?=^=head1|\z)/msx;
my @code       = ( $synopsis // q{} ) =~ /^(?:[ ]{4}|\t)([^\n]*)$/gmsx;
my $program    = join "\n", @code;
like( $program, qr/use\s+Math::RiceMath::Sampling\s+qw/msx, 'synopsis imports functions' );
unlike( $program, qr/\$VERSION/msx, 'synopsis prints calculations, not the version' );
SKIP: {
    skip 'no native library installed on this machine', 2 if !$native;
    open my $run, '-|', $^X, "-I$lib", '-e', $program;
    my $output = do { local $/ = undef; <$run> };
    close $run;
    is( $?, 0, 'extracted synopsis exits zero' );
    like( $output, qr/\S/msx, 'extracted synopsis prints nonempty output' );
}
done_testing;
1;
