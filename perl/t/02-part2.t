package main;

use 5.020;
use strict;
use warnings;
use autodie qw(open close);

use FindBin qw($Bin);
use IPC::Open3 qw(open3);

BEGIN {
    if ( !eval { require Test2::V0; Test2::V0->import; 1; } ) {
        print "1..0 # SKIP Test2::V0 is not installed\n";
        exit 0;
    }
    if ( !eval { require FFI::Platypus; require FFI::Platypus::Buffer; 1; } ) {
        print "1..0 # SKIP FFI::Platypus is not installed\n";
        exit 0;
    }
    require Math::RiceMath::Sampling;
}

# The expected bits come from one run of the Rust core (the wasm example fixture_results):
# it prints one "R" row per fixture case, with the arguments and the results as hex bits.
# Floats of f32 rows are f64 bits of the f32 value; compare them after pack 'f'.
sub number {
    my ($hex) = @_;
    return unpack 'd', pack 'Q', hex $hex;
}

my %NAMES = (
    uniform_open             => 'bits',
    uniform_fine             => 'rng',
    uniform_below            => 'n rng',
    shuffle                  => 'items rng',
    alias_build              => 'weights threshold alias work',
    alias_sample             => 'threshold alias total rng',
    alias_weights_from_float => 'weights scaled',
    alias_build_float        => 'weights scaled threshold alias work',
    exponential              => 'rate rng',
    weibull                  => 'shape scale rng',
    gumbel                   => 'location scale rng',
    logistic                 => 'location scale rng',
    cauchy                   => 'location scale rng',
    pareto                   => 'shape scale rng',
    standard_normal          => 'rng',
    normal                   => 'mean standard_deviation rng',
    normal_tail              => 'a rng',
    normal_truncated         => 'lower upper rng',
    normal_between           => 'mean std_dev lower upper rng',
    cholesky_lower           => 'covariance n lower',
    multivariate_normal      => 'mean lower out rng',
    unit_sphere              => 'out rng',
    unit_ball                => 'out rng',
);
my %BUFFER_OUT = (
    alias_build              => [qw(threshold alias work)],
    alias_weights_from_float => [qw(scaled)],
    alias_build_float        => [qw(scaled threshold alias work)],
    shuffle                  => [qw(items)],
    cholesky_lower           => [qw(lower)],
    multivariate_normal      => [qw(out)],
    unit_sphere              => [qw(out)],
    unit_ball                => [qw(out)],
);
my %SPLIT = map { $_ => 1 } qw(alias_sample multivariate_normal cholesky_lower shuffle);
my %BOTH  = map { $_ => 1 } qw(uniform_below shuffle alias_build alias_sample);

sub cases {
    my ( %counts, %seen, @rows );
    open my $source, '<', $ENV{RICEMATH_SAMPLING_RESULTS} // "$Bin/../../target/perl/fixture_results.tsv";
    while ( my $line = <$source> ) {
        my @f = split q{ }, $line;
        next if !@f || $f[0] ne 'R';
        my ( undef, $precision, $name, undef, $arguments, $expected, $status ) = @f;
        my $key = "$precision $name";
        next if !$NAMES{$name} || $status ne '0' || ( $counts{$key} // 0 ) >= 2 || $seen{"$key $arguments"}++;
        $counts{$key}++;
        push @rows, [ $precision, $name, $arguments, $expected ];
        push @rows, [ 'f32', $name, $arguments, $expected ] if $BOTH{$name};
    }
    close $source;
    is( scalar keys %counts, 2 * keys(%NAMES) - 4, 'two Rust rows for each function and precision' );
    return @rows;
}

sub scalar_parameter {
    my ( $name, $param, $raw, $values, $cursor ) = @_;
    my $value = ( $param =~ /\A(?:bits|total)\z/msx || $name eq 'uniform_below' ) ? $raw->[$cursor] : $values->[$cursor];
    return $param eq 'n' ? int $value : $value;
}

sub parameters {
    my ( $name, $raw, $values ) = @_;
    my ( %params, $cursor );
    $cursor = 0;
    my $build = $name =~ /\Aalias_(?:build|build_float|weights_from_float)\z/msx;
    for my $param ( split q{ }, $NAMES{$name} ) {
        if ( $param eq 'rng' ) { $params{$param} = [ @{$raw}[ $cursor .. $#{$raw} ] ] }
        elsif ($build) {
            $params{$param} = $param eq 'weights' ? [ @{ $name eq 'alias_build' ? $raw : $values } ] : [ (0) x @{$values} ];
        }
        elsif ( $param eq 'lower' && $name eq 'cholesky_lower' ) { $params{$param} = [ (0) x $params{n}**2 ] }
        elsif ( $param eq 'out' ) { $params{$param} = [ (0) x int $values->[ $cursor++ ] ] }
        elsif ( $SPLIT{$name} && $param =~ /\A(?:threshold|alias|covariance|mean|lower|items)\z/msx ) {
            my $count = int $values->[ $cursor++ ];
            my $integer = $name eq 'shuffle' || $param eq 'threshold';
            $params{$param} = [ @{ $integer ? $raw : $values }[ $cursor .. $cursor + $count - 1 ] ];
            $params{$param} = [ map { int } @{ $params{$param} } ] if $param eq 'alias';
            $cursor += $count;
        }
        else { $params{$param} = scalar_parameter( $name, $param, $raw, $values, $cursor++ ) }
    }
    return \%params;
}

sub same_bits {
    my ( $precision, $name, $params, $index, $actual, $bits ) = @_;
    my $count = @{ $params->{weights} // [] };
    my $exact = ( $name =~ /\A(?:shuffle|uniform_below)\z/msx )
        || ( $name =~ /\Aalias_build(?:_float)?\z/msx && $index <= $count * ( $name eq 'alias_build_float' ? 2 : 1 ) )
        || ( $name eq 'alias_weights_from_float' && $index > 0 );
    return $actual == $bits if $exact;
    my $format = $precision eq 'f32' ? 'f' : 'd';
    return pack( $format, $actual ) eq pack( $format, number( sprintf '%016x', $bits ) );
}

# Given the C library and the Rust rows, when each function runs, then it gives the Rust bits.
for my $case ( cases() ) {
    my ( $precision, $name, $arguments, $expected ) = @{$case};
    my @raw      = $arguments eq q{-} ? () : map { hex } split /,/msx, $arguments;
    my @values   = $arguments eq q{-} ? () : map { number($_) } split /,/msx, $arguments;
    my $params   = parameters( $name, \@raw, \@values );
    my $function = \&{ 'Math::RiceMath::Sampling::' . $name . ( $precision eq 'f32' ? '_f32' : q{} ) };
    my $result   = $function->( @{$params}{ split q{ }, $NAMES{$name} } );
    my @outputs  = ( defined $result ? $result : (), map { @{ $params->{$_} } } @{ $BUFFER_OUT{$name} // [] } );
    my @bits     = $expected eq q{-} ? () : map { hex } split /,/msx, $expected;
    is( scalar @outputs, scalar @bits, "$precision $name: output count ($arguments)" );
    my @bad = grep { !same_bits( $precision, $name, $params, $_, $outputs[$_], $bits[$_] ) } 0 .. $#bits;
    is( \@bad, [], "$precision $name: every output has the Rust bits ($arguments)" );
}

# Given invalid input in each module, when called, then the class and the C detail fields come out.
for my $suffix ( q{}, '_f32' ) {
    my @errors = (
        [ 'uniform_below', [ 0, [] ],                    'n' ],
        [ 'exponential',   [ -1, [] ],                   'rate' ],
        [ 'normal',        [ 9**9**9 / 9**9**9, 1, [] ], 'mean' ],
        [ 'alias_build',   [ [], [], [], [] ],           'weights' ],
    );
    for my $error (@errors) {
        my ( $name, $args, $field ) = @{$error};
        my $caught = dies { no strict 'refs'; &{"Math::RiceMath::Sampling::$name$suffix"}( @{$args} ) };    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- calls by name
        isa_ok( $caught, ['Math::RiceMath::Sampling::Error::InvalidInput'], "$name$suffix throws InvalidInput" );
        is( [ @{$caught}{qw(status kind kind_name field position)} ], [ 257, 1, 'invalid_input', $field, 0 ], "$name$suffix detail" );
        ok( length $caught->reason, "$name$suffix has a reason" );
        is( $caught->expected, undef, "$name$suffix has no number field" );
        like( "$caught", qr/invalid_input/msx, "$name$suffix stringifies to the message" );
    }
}

# Given a random source that dies, when called, then its error comes out after the call.
like( dies { Math::RiceMath::Sampling::uniform_fine( sub { die "boom\n" } ) }, qr/\Aboom/msx, 'source error is rethrown' );

# Given the exports, when the POD is read, then every name has an item.
open my $module, '<', "$Bin/../lib/Math/RiceMath/Sampling.pm";
my $text = do { local $/ = undef; <$module> };
close $module;
is( scalar @Math::RiceMath::Sampling::EXPORT_OK, 2 * keys %NAMES, 'EXPORT_OK has every function and twin' );
for my $name (@Math::RiceMath::Sampling::EXPORT_OK) {
    like( $text, qr/^=item\s[^\n]*\b\Q$name\E\b/msx, "POD item for $name" );
}

# Given a missing library path, when the module loads, then both places are named.
{
    local $ENV{RICEMATH_SAMPLING_LIB} = '/nonexistent/libricemath_sampling_capi.so';
    my $pid = open3( my $in, my $out, undef, $^X, "-I$Bin/../lib", '-e', 'require Math::RiceMath::Sampling' );
    my $report = do { local $/ = undef; <$out> };
    waitpid $pid, 0;
    isnt( $? >> 8, 0, 'load fails' );
    like( $report, qr{/nonexistent/libricemath_sampling_capi[.]so}msx, 'names the explicit path' );
    like( $report, qr{target/release}msx, 'names the built path' );
}

done_testing;

1;
