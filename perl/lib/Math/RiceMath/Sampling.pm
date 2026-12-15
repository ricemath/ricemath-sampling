package Math::RiceMath::Sampling;

use 5.020;
use strict;
use warnings;

use Exporter                        qw(import);
use Math::RiceMath::Sampling::Error ();

our $VERSION = 'v0.1.1';

# Loaded when this module runs, not when it compiles (a syntax check needs no FFI::Platypus).
require Math::RiceMath::Sampling::FFI;

# Row: Perl name, C name, argument names, tokens in C order (T float, u uint64, s size_t, r source;
# <x read only, =x array in place, &x scalar reference, >x result; x is T u i z b). A twin _f32 uses float for T.
my @TABLE = (
    [ 'uniform_open',  'uniform_open',  'bits',                                 'u >T' ],
    [ 'uniform_fine',  'uniform_fine',  'rng',                                  'r >T' ],
    [ 'uniform_below', 'uniform_below', 'n rng',                                'u r >u' ],
    [ 'shuffle',       'shuffle_u64',   'items rng',                            '=u r' ],
    [ 'alias_build',   'alias_build',   'weights threshold alias work',         '<u =u =i =i >u' ],
    [ 'alias_sample',  'alias_sample',  'threshold alias total rng',            '<u <i u r >z' ],
    [ 'alias_weights_from_float', 'alias_weights_from_float', 'weights scaled', '<T =u >i' ],
    [   'alias_build_float',                   'alias_build_float',
        'weights scaled threshold alias work', '<T =u =u =i =i >u'
    ],
    [ 'exponential',         'exponential',      'rate rng',                      'T r >T' ],
    [ 'weibull',             'weibull',          'shape scale rng',               'T T r >T' ],
    [ 'gumbel',              'gumbel',           'location scale rng',            'T T r >T' ],
    [ 'logistic',            'logistic',         'location scale rng',            'T T r >T' ],
    [ 'cauchy',              'cauchy',           'location scale rng',            'T T r >T' ],
    [ 'pareto',              'pareto',           'shape scale rng',               'T T r >T' ],
    [ 'standard_normal',     'standard_normal',  'rng',                           'r >T' ],
    [ 'normal',              'normal',           'mean standard_deviation rng',   'T T r >T' ],
    [ 'normal_tail',         'normal_tail',      'a rng',                         'T r >T' ],
    [ 'normal_truncated',    'normal_truncated', 'lower upper rng',               'T T r >T' ],
    [ 'normal_between',      'normal_between',   'mean std_dev lower upper rng',  'T T T T r >T' ],
    [ 'cholesky_lower',      'cholesky_lower',   'covariance n lower',            '<T s =T' ],
    [ 'multivariate_normal', 'multivariate_normal', 'mean lower out rng',         '<T <T =T r' ],
    [ 'unit_sphere',         'unit_sphere',         'out rng',                    '=T r' ],
    [ 'unit_ball',           'unit_ball',           'out rng',                    '=T r' ],
    [ 'gamma',               'gamma',               'shape scale rng',            'T T r >T' ],
    [ 'beta',                'beta',                'a b rng',                    'T T r >T' ],
    [ 'chi_squared',         'chi_squared',         'degrees_of_freedom rng',     'T r >T' ],
    [ 'student_t',           'student_t',           'degrees_of_freedom rng',     'T r >T' ],
    [ 'dirichlet',           'dirichlet',           'alpha out rng',              '<T =T r' ],
    [ 'fisher_f',            'fisher_f',            'd1 d2 rng',                  'T T >T r' ],
    [ 'poisson',             'poisson',             'mean rng',                   'T >u r' ],
    [ 'binomial',            'binomial',            'n p rng',                    'u T >u r' ],
    [ 'bernoulli',           'bernoulli',           'p rng',                      'T r >b' ],
    [ 'bernoulli_ratio',     'bernoulli_ratio',     'numerator denominator rng',  'u u r >b' ],
    [ 'geometric',           'geometric',           'p rng',                      'T r >u' ],
    [ 'hypergeometric',      'hypergeometric',  'population successes draws rng', 'u u u >u r' ],
    [ 'multinomial',         'multinomial',     'n weights out rng',              'u <T =u r' ],
    [ 'stratified',          'stratified',      'out rng',                        '=T r' ],
    [ 'latin_hypercube',     'latin_hypercube', 'n out perm rng',                 's =T =i r' ],
    [ 'latin_hypercube_centered', 'latin_hypercube_centered', 'n out perm rng',      's =T =i r' ],
    [ 'jittered_grid',            'jittered_grid',            'k d out rng',         'i s =T r' ],
    [ 'choose_sorted',            'choose_sorted',            'n out rng',           'u =u r' ],
    [ 'reservoir_offer',          'reservoir_offer',          'items seen item rng', '=u &u u r' ],
    [ 'reservoir_skip_start',     'reservoir_skip_start',     'k rng',               'u >T r' ],
    [ 'reservoir_skip_next',      'reservoir_skip_next',      'k w rng', 'u &T >u >u r' ],
    [   'weighted_reservoir_offer',       'weighted_reservoir_offer',
        'items keys len item weight rng', '=u =T &z u T r'
    ],
);

# The C library has no float twin for these; the _f32 name calls the same C function.
my %NO_NATIVE_F32 = map { $_ => 1 }
    qw(uniform_below shuffle alias_build alias_sample bernoulli_ratio hypergeometric choose_sorted reservoir_offer);
my %C_TYPE      = ( u => 'uint64', s => 'size_t', i => 'uint32', z => 'size_t', b => 'sint32' );
my %PACK        = ( u => 'Q', i => 'L', z => 'J', b => 'l' );
my @DETAIL_BITS = (
    [ 1,  'expected' ],
    [ 2,  'found' ],
    [ 4,  'index' ],
    [ 8,  'expected_value' ],
    [ 16, 'found_value' ]
);
our ( @EXPORT_OK, %ARGUMENTS );    # %ARGUMENTS: the argument names of each function, for the tests
sub _token { my ($token) = @_; return length $token == 1 ? ( q{}, $token ) : split //msx, $token }

sub _type_of {
    my ( $token, $type ) = @_;
    my ( $m,     $k )    = _token($token);
    return ( 'next_u64', 'opaque' ) if $k eq 'r';
    return $type->{$k}              if $m eq q{};
    return ( $m eq '>' || $m eq '&' ) ? 'opaque' : ( 'opaque', 'size_t' );
}

sub _types_for {
    my ( $tokens, $float ) = @_;
    my %type  = ( %C_TYPE, T => $float );
    my @types = map { _type_of( $_, \%type ) } @{$tokens};
    return \@types;
}

sub _word_source {
    my ( $rng, $failures ) = @_;
    return sub {
        my $word = eval {
            ref $rng eq 'CODE' ? $rng->() : ( shift @{$rng} // die "random source is exhausted\n" );
        };
        return $word if defined $word;
        push @{$failures}, $@ || "random source gave no word\n";
        return 1 << 63;
    };
}

# Pack the buffers; return the C arguments, the packed buffers, the in-place ones and the result.
sub _arguments {
    my ( $tokens, $values, $pack, $source ) = @_;
    my ( @c_args, @keep, @changed, @result );
    my @values = @{$values};
    for my $token ( @{$tokens} ) {
        my ( $mode, $kind ) = _token($token);
        if ( $kind eq 'r' ) { push @c_args, $source, undef; next }
        if ( $mode eq q{} ) { push @c_args, shift @values; next }
        my $value = $mode eq '>' ? [0]           : shift @values;
        my $array = $mode eq '&' ? [ ${$value} ] : $value;
        push @keep,    pack $pack->{$kind} . q{*}, @{$array};
        push @c_args,  Math::RiceMath::Sampling::FFI::buffer_pointer( $keep[-1] );
        push @c_args,  scalar @{$array}                   if $mode ne '>' && $mode ne '&';
        push @changed, [ $value, $#keep, $pack->{$kind} ] if $mode eq q{=} || $mode eq '&';
        push @result,  [ $#keep, $pack->{$kind} ]         if $mode eq '>';
    }
    return ( \@c_args, \@keep, \@changed, \@result );
}
sub _text { my ($text) = @_; $text //= q{}; $text =~ s/\0.*//msx; return $text }

sub _throw {
    my ( $code, $detail ) = @_;
    my %fields = (
        status    => $code,
        kind      => Math::RiceMath::Sampling::FFI::kind($code),
        kind_name => Math::RiceMath::Sampling::FFI::kind_name($code),
        field     => _text( $detail->field ),
        reason    => _text( $detail->reason ),
        position  => ( $code >> 8 ) ? ( $code >> 8 ) - 1 : undef,
    );
    for my $bit (@DETAIL_BITS) {
        $fields{ $bit->[1] } = $detail->${ \$bit->[1] } if $detail->set & $bit->[0];
    }
    Math::RiceMath::Sampling::Error->class_for_kind( $fields{kind} )->throw(%fields);
    return;
}

sub _make {
    my ( $c_name, $names, $spec, $suffix, $native_suffix ) = @_;
    my @tokens = split q{ }, $spec;
    my $pack   = { %PACK, T => $suffix ? 'f' : 'd' };
    my $types  = _types_for( \@tokens, $suffix ? 'float' : 'double' );
    my $call
        = Math::RiceMath::Sampling::FFI::function( "rm_sampling_$c_name$native_suffix", $types );
    my @names = split q{ }, $names;
    return sub {
        die 'expected ' . scalar(@names) . " arguments ($names)\n" if @_ != @names;
        my ( @failures, %arg );
        @arg{@names} = @_;
        my $source
            = exists $arg{rng}
            ? Math::RiceMath::Sampling::FFI::callback( _word_source( $arg{rng}, \@failures ) )
            : undef;
        my ( $c_args, $keep, $changed, $result )
            = _arguments( \@tokens, [ map { $arg{$_} } grep { $_ ne 'rng' } @names ], $pack,
            $source );
        my $detail = Math::RiceMath::Sampling::FFI::Detail->new;
        my $code   = $call->call( @{$c_args}, $detail->pointer );
        for my $buffer ( @{$changed} ) {
            my @values = unpack $buffer->[2] . q{*}, $keep->[ $buffer->[1] ];
            if   ( ref $buffer->[0] eq 'SCALAR' ) { ${ $buffer->[0] } = $values[0] }
            else                                  { @{ $buffer->[0] } = @values }
        }
        die $failures[0]         if @failures;    ## no critic (ErrorHandling::RequireCarping) -- rethrows the source's own error unchanged
        _throw( $code, $detail ) if $code;
        my @values = map { unpack $_->[1], $keep->[ $_->[0] ] } @{$result};
        return @values if @values > 1;
        return $values[0];
    };
}

for my $row (@TABLE) {
    my ( $name, $c_name, $names, $spec ) = @{$row};
    $ARGUMENTS{$name} = $names;
    for my $suffix ( q{}, '_f32' ) {
        no strict 'refs';                         ## no critic (TestingAndDebugging::ProhibitNoStrict) -- one table builds every public sub
        *{ __PACKAGE__ . "::$name$suffix" }
            = _make( $c_name, $names, $spec, $suffix, $NO_NATIVE_F32{$name} ? q{} : $suffix );
        push @EXPORT_OK, "$name$suffix";
    }
}

# Deprecated spellings forward to the public canonical entry points in both precisions.
for my $suffix ( q{}, '_f32' ) {
    my $canonical = __PACKAGE__->can("latin_hypercube_centered$suffix");
    my $name      = "latin_hypercube_centred$suffix";
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- install the deprecated forwarding aliases
    *{ __PACKAGE__ . "::$name" } = sub { return $canonical->(@_) };
    $ARGUMENTS{$name} = $ARGUMENTS{latin_hypercube_centered} if $suffix eq q{};
    push @EXPORT_OK, $name;
}

1;

__END__

=head1 NAME

Math::RiceMath::Sampling - Random samples, weighted choices, and sample designs

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Sampling qw(uniform_open exponential normal);

    # Fixed words repeat this example. Supply independent random words in applications.
    my $rng = sub { return 1 << 63 };
    printf "uniform: %.6f\n", uniform_open(1 << 63);
    printf "exponential: %.6f\n", exponential(2, $rng);
    printf "normal: %.6f\n", normal(10, 2, $rng);

This prints C<uniform: 0.500000>, C<exponential: 0.490415>, and C<normal: 13.910758>.

=head1 DESCRIPTION

This module draws samples from normal, gamma, beta, and other distributions. It also makes weighted
choices, subsets, stream samples, and space-filling designs. You supply the random bits. The module
has no random generator of its own. It calls the verified Rust core through the C shared library
C<ricemath-sampling-capi> with L<FFI::Platypus>. Prebuilt libraries are at
L<https://github.com/ricemath/ricemath-sampling/releases>. Set C<RICEMATH_SAMPLING_LIB> to choose
the library file.

=head1 INSTALLATION

Use Perl 5.20 or later with 64-bit unsigned integers and FFI::Platypus 2.00 or later. Install the
prebuilt C<ricemath-sampling-capi> shared library for your platform from
L<https://github.com/ricemath/ricemath-sampling/releases>. The library architecture must match the
Perl process. Set C<RICEMATH_SAMPLING_LIB> to its absolute path, or install it in a system library
directory. Then install the Perl module:

    cpanm Math::RiceMath::Sampling

=head1 EXPORTS

Nothing is exported by default. Select names from C<@EXPORT_OK>:

    use Math::RiceMath::Sampling qw(normal normal_f32);

All function names below are in C<@EXPORT_OK>, including the deprecated aliases.

=over 4

=item uniform_open, uniform_open_f32, uniform_fine, uniform_fine_f32, uniform_below, uniform_below_f32, shuffle, shuffle_f32, alias_build, alias_build_f32, alias_sample, alias_sample_f32, alias_weights_from_float, alias_weights_from_float_f32, alias_build_float, alias_build_float_f32, exponential, exponential_f32, weibull, weibull_f32, gumbel, gumbel_f32, logistic, logistic_f32

=item cauchy, cauchy_f32, pareto, pareto_f32, standard_normal, standard_normal_f32, normal, normal_f32, normal_tail, normal_tail_f32, normal_truncated, normal_truncated_f32, normal_between, normal_between_f32, cholesky_lower, cholesky_lower_f32, multivariate_normal, multivariate_normal_f32, unit_sphere, unit_sphere_f32, unit_ball, unit_ball_f32, gamma, gamma_f32

=item beta, beta_f32, chi_squared, chi_squared_f32, student_t, student_t_f32, dirichlet, dirichlet_f32, fisher_f, fisher_f_f32, poisson, poisson_f32, binomial, binomial_f32, bernoulli, bernoulli_f32, bernoulli_ratio, bernoulli_ratio_f32, geometric, geometric_f32, hypergeometric, hypergeometric_f32, multinomial, multinomial_f32

=item stratified, stratified_f32, latin_hypercube, latin_hypercube_f32, latin_hypercube_centered, latin_hypercube_centered_f32, jittered_grid, jittered_grid_f32, choose_sorted, choose_sorted_f32, reservoir_offer, reservoir_offer_f32, reservoir_skip_start, reservoir_skip_start_f32, reservoir_skip_next, reservoir_skip_next_f32, weighted_reservoir_offer, weighted_reservoir_offer_f32, latin_hypercube_centred, latin_hypercube_centred_f32

=back

=head1 FUNCTIONS

Call forms below also serve as short usage examples. Import each function before use. C<$rng> is
your code reference that returns an unsigned 64-bit word per call, or an array reference of words
consumed from the front. Use independent uniform words in applications. Fixed words are for examples
only. Allocate each output array at its final length before the call. Arrays contain numbers; they
are not lists of arbitrary Perl objects. C<seen>, C<len>, and C<w> arguments are scalar references.
Inputs are checked before draws. Buffers can change on failure.

Each entry names its normal core errors. These names refer to subclasses of
C<Math::RiceMath::Sampling::Error>. All functions can also report the binding errors in L</ERRORS>.
Each paired C<_f32> name shares the call form, domains, return type, errors, and example of its base
heading, with the precision rules in L</NUMBER TYPES AND ACCURACY>. Replace the function name in
that example to use its twin.

=head2 uniform_open

Makes a uniform fraction from one word. bits is any unsigned 64-bit integer. Returns a Perl number
strictly between 0 and 1. Errors: None from the core. Example: C<< my $u = uniform_open(1 << 63);
>>.

=head2 uniform_open_f32

Uses binary32 float inputs and calculations for L</uniform_open>. The arguments, input limits,
return type, and errors are described there. Integer values keep their integer types.

Example: C<< my $u = uniform_open_f32(1 << 63); >>.

=head2 uniform_fine

Makes a uniform fraction with fine detail near zero. rng supplies unsigned 64-bit words. Returns a
Perl number strictly between 0 and 1. Errors: None from the core; source failures are rethrown.
Example: C<< my $u = uniform_fine($rng); >>.

=head2 uniform_fine_f32

Uses binary32 float inputs and calculations for L</uniform_fine>. The arguments, input limits,
return type, and errors are described there. Integer values keep their integer types.

Example: C<< my $u = uniform_fine_f32($rng); >>.

=head2 uniform_below

Picks an unbiased integer. n is an unsigned 64-bit integer above zero. Returns an integer from 0
through n - 1. Errors: InvalidInput, NoConvergence. Example: C<< my $i = uniform_below(6, $rng); >>.

=head2 uniform_below_f32

Calls the same integer function as L</uniform_below>. The arguments, input limits, return type, and
errors are described there. Integer values keep their integer types.

Example: C<< my $i = uniform_below_f32(6, $rng); >>.

=head2 shuffle

Puts integer items in random order. items is an array reference of unsigned 64-bit integers; its
length must fit in u64. Returns undef; changes items in place. Errors: InvalidInput, NoConvergence.
Example: C<< my @items = (1 .. 5); shuffle(\@items, $rng); >>.

=head2 shuffle_f32

Calls the same integer function as L</shuffle>. The arguments, input limits, return type, and errors
are described there. Integer values keep their integer types.

Example: C<< my @items = (1 .. 5); shuffle_f32(\@items, $rng); >>.

=head2 alias_build

Prepares exact weighted choices. weights is nonempty, has fewer than 2^32 unsigned integer entries,
and has a sum in 1..2^64-1. threshold, alias, and work are arrays of the same length. Returns the
integer sum; fills threshold and alias, and uses work as scratch space. Errors: InvalidInput.
Example: C<< my $total = alias_build([3, 1, 2], [(0) x 3], [(0) x 3], [(0) x 3]); >>.

=head2 alias_build_f32

Calls the same integer function as L</alias_build>. The arguments, input limits, return type, and
errors are described there. Integer values keep their integer types.

Example: C<< my $total = alias_build_f32([3, 1, 2], [(0) x 3], [(0) x 3], [(0) x 3]); >>.

=head2 alias_sample

Picks an index with the weights of a prepared table. threshold and alias are nonempty equal-length
arrays from alias_build; total is the positive integer sum. Indices must be valid. Returns the
chosen zero-based integer index. Errors: InvalidInput, NoConvergence. Example: C<< my $i =
alias_sample([1], [0], 1, $rng); >>.

=head2 alias_sample_f32

Calls the same integer function as L</alias_sample>. The arguments, input limits, return type, and
errors are described there. Integer values keep their integer types.

Example: C<< my $i = alias_sample_f32([1], [0], 1, $rng); >>.

=head2 alias_weights_from_float

Converts fractional weights to integers. weights is nonempty, finite, nonnegative, and not all zero.
scaled is an output array of the same length. Returns the integer count of positive weights rounded
to zero; fills scaled with u64 weights. Errors: InvalidInput. Example: C<< my @scaled = (0, 0); my
$lost = alias_weights_from_float([0.5, 1], \@scaled); >>.

=head2 alias_weights_from_float_f32

Uses binary32 float inputs and calculations for L</alias_weights_from_float>. The arguments, input
limits, return type, and errors are described there. Integer values keep their integer types.

Example: C<< my @scaled = (0, 0); my $lost = alias_weights_from_float_f32([0.5, 1], \@scaled); >>.

=head2 alias_build_float

Prepares a table from fractional weights. weights is nonempty, finite, nonnegative, and not all
zero. scaled, threshold, alias, and work have the same length. The scaled table must meet
alias_build limits. Returns the integer scaled sum; fills scaled, threshold, alias, and scratch
work. Errors: InvalidInput. Example: C<< my $total = alias_build_float([0.5], [0], [0], [0], [0]);
>>.

=head2 alias_build_float_f32

Uses binary32 float inputs and calculations for L</alias_build_float>. The arguments, input limits,
return type, and errors are described there. Integer values keep their integer types.

Example: C<< my $total = alias_build_float_f32([0.5], [0], [0], [0], [0]); >>.

=head2 exponential

Draws a waiting time. rate is finite and positive. Returns a finite Perl number. Rounding can give
zero for a small positive result. Errors: InvalidInput, NoValue, NoConvergence. Example: C<< my $x =
exponential(2, $rng); >>.

=head2 exponential_f32

Uses binary32 float inputs and calculations for L</exponential>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = exponential_f32(2, $rng); >>.

=head2 weibull

Draws a lifetime. shape and scale are finite and positive. Returns a finite Perl number. Rounding
can give zero for a small positive result. Errors: InvalidInput, NoValue, NoConvergence. Example:
C<< my $x = weibull(2, 3, $rng); >>.

=head2 weibull_f32

Uses binary32 float inputs and calculations for L</weibull>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = weibull_f32(2, 3, $rng); >>.

=head2 gumbel

Draws an extreme value. location is finite; scale is finite and positive. Returns a finite Perl
number. Rounding can give zero for a small positive result. Errors: InvalidInput, NoValue,
NoConvergence. Example: C<< my $x = gumbel(0, 1, $rng); >>.

=head2 gumbel_f32

Uses binary32 float inputs and calculations for L</gumbel>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = gumbel_f32(0, 1, $rng); >>.

=head2 logistic

Draws a value with longer tails than a normal sample. location is finite; scale is finite and
positive. Returns a finite Perl number. Rounding can give zero for a small positive result. Errors:
InvalidInput, NoValue, NoConvergence. Example: C<< my $x = logistic(0, 1, $rng); >>.

=head2 logistic_f32

Uses binary32 float inputs and calculations for L</logistic>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = logistic_f32(0, 1, $rng); >>.

=head2 cauchy

Draws a value with very heavy tails. location is finite; scale is finite and positive. Returns a
finite Perl number. Rounding can give zero for a small positive result. Errors: InvalidInput,
NoValue, NoConvergence. Example: C<< my $x = cauchy(0, 1, $rng); >>.

=head2 cauchy_f32

Uses binary32 float inputs and calculations for L</cauchy>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = cauchy_f32(0, 1, $rng); >>.

=head2 pareto

Draws a size with rare large values. shape and scale are finite and positive. Returns a finite Perl
number. Rounding can give zero for a small positive result. Errors: InvalidInput, NoValue,
NoConvergence. Example: C<< my $x = pareto(2, 1, $rng); >>.

=head2 pareto_f32

Uses binary32 float inputs and calculations for L</pareto>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = pareto_f32(2, 1, $rng); >>.

=head2 standard_normal

Draws a normal sample with mean 0 and standard deviation 1. rng supplies unsigned 64-bit words.
Returns a finite Perl number. Errors: NoConvergence. Example: C<< my $z = standard_normal($rng); >>.

=head2 standard_normal_f32

Uses binary32 float inputs and calculations for L</standard_normal>. The arguments, input limits,
return type, and errors are described there. Integer values keep their integer types.

Example: C<< my $z = standard_normal_f32($rng); >>.

=head2 normal

Draws a normal sample with your mean and spread. mean is finite; standard_deviation is finite and
positive. Returns a finite Perl number in the unit of mean. Errors: InvalidInput, NoValue,
NoConvergence. Example: C<< my $x = normal(10, 2, $rng); >>.

=head2 normal_f32

Uses binary32 float inputs and calculations for L</normal>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = normal_f32(10, 2, $rng); >>.

=head2 normal_tail

Draws a standard normal sample above a limit. a is finite, nonnegative, and at most 2^32. Returns a
Perl number at least a. Errors: InvalidInput, NoConvergence. Example: C<< my $x = normal_tail(2,
$rng); >>.

=head2 normal_tail_f32

Uses binary32 float inputs and calculations for L</normal_tail>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = normal_tail_f32(2, $rng); >>.

=head2 normal_truncated

Draws a standard normal sample between two limits. lower and upper are not NaN; infinities are
allowed; lower < upper. A mirrored standardised tail limit must not exceed 2^32. Returns a finite
Perl number between the limits. Errors: InvalidInput, NoConvergence. Example: C<< my $x =
normal_truncated(-1, 1, $rng); >>.

=head2 normal_truncated_f32

Uses binary32 float inputs and calculations for L</normal_truncated>. The arguments, input limits,
return type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = normal_truncated_f32(-1, 1, $rng); >>.

=head2 normal_between

Draws a normal sample between two limits. mean is finite; std_dev is finite and positive. lower and
upper are not NaN; infinities are allowed; lower < upper. The transformed tail limit must not exceed
2^32. Returns a finite Perl number between the limits. Errors: InvalidInput, NoValue, NoConvergence.
Example: C<< my $x = normal_between(10, 2, 8, 12, $rng); >>.

=head2 normal_between_f32

Uses binary32 float inputs and calculations for L</normal_between>. The arguments, input limits,
return type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = normal_between_f32(10, 2, 8, 12, $rng); >>.

=head2 cholesky_lower

Factors a covariance matrix. covariance has n*n finite row-major entries; it is exactly symmetric
and positive definite. n is positive. lower has n*n entries. Returns undef; fills lower with a lower
triangular factor L, where L times its transpose equals covariance. Errors: InvalidInput. Example:
C<< my @lower = (0) x 4; cholesky_lower([1, 0, 0, 1], 2, \@lower); >>.

=head2 cholesky_lower_f32

Uses binary32 float inputs and calculations for L</cholesky_lower>. The arguments, input limits,
return type, and errors are described there. Integer values keep their integer types.

Example: C<< my @lower = (0) x 4; cholesky_lower_f32([1, 0, 0, 1], 2, \@lower); >>.

=head2 multivariate_normal

Draws normal measurements that can vary together. mean is a nonempty finite vector of length n.
lower has n*n finite row-major entries with positive diagonal. out has n entries. Returns undef;
fills out with mean + L*z. Errors: InvalidInput, NoValue, NoConvergence. Example: C<< my @out = (0,
0); multivariate_normal([0, 0], [1, 0, 0, 1], \@out, $rng); >>.

=head2 multivariate_normal_f32

Uses binary32 float inputs and calculations for L</multivariate_normal>. The arguments, input
limits, return type, and errors are described there. Integer values keep their integer types.

Example: C<< my @out = (0, 0); multivariate_normal_f32([0, 0], [1, 0, 0, 1], \@out, $rng); >>.

=head2 unit_sphere

Draws a uniform direction on a sphere of radius 1. out has from 1 through 2^32-1 entries. Returns
undef; fills out with coordinates of length 1 within rounding error. Errors: InvalidInput,
NoConvergence. Example: C<< my @out = (0) x 3; unit_sphere(\@out, $rng); >>.

=head2 unit_sphere_f32

Uses binary32 float inputs and calculations for L</unit_sphere>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my @out = (0) x 3; unit_sphere_f32(\@out, $rng); >>.

=head2 unit_ball

Draws a uniform point in a ball of radius 1. out has from 1 through 2^32-1 entries. Returns undef;
fills out with coordinates of length at most 1 within rounding error. Errors: InvalidInput,
NoConvergence. Example: C<< my @out = (0) x 3; unit_ball(\@out, $rng); >>.

=head2 unit_ball_f32

Uses binary32 float inputs and calculations for L</unit_ball>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my @out = (0) x 3; unit_ball_f32(\@out, $rng); >>.

=head2 gamma

Draws a gamma sample. shape and scale are finite and positive. Returns a nonnegative Perl number.
Errors: InvalidInput, NoValue, NoConvergence. Example: C<< my $x = gamma(2, 3, $rng); >>.

=head2 gamma_f32

Uses binary32 float inputs and calculations for L</gamma>. The arguments, input limits, return type,
and errors are described there. Integer values keep their integer types.

Example: C<< my $x = gamma_f32(2, 3, $rng); >>.

=head2 beta

Draws a random fraction. a and b are finite and positive. Returns a Perl number in [0, 1]. Errors:
InvalidInput, NoValue, NoConvergence. Example: C<< my $x = beta(2, 3, $rng); >>.

=head2 beta_f32

Uses binary32 float inputs and calculations for L</beta>. The arguments, input limits, return type,
and errors are described there. Integer values keep their integer types.

Example: C<< my $x = beta_f32(2, 3, $rng); >>.

=head2 chi_squared

Draws a chi-squared sample. degrees_of_freedom is finite and positive. Returns a nonnegative Perl
number. Errors: InvalidInput, NoValue, NoConvergence. Example: C<< my $x = chi_squared(4, $rng); >>.

=head2 chi_squared_f32

Uses binary32 float inputs and calculations for L</chi_squared>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = chi_squared_f32(4, $rng); >>.

=head2 student_t

Draws a Student t sample. degrees_of_freedom is finite and positive. Returns a finite Perl number.
Errors: InvalidInput, NoValue, NoConvergence. Example: C<< my $x = student_t(4, $rng); >>.

=head2 student_t_f32

Uses binary32 float inputs and calculations for L</student_t>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = student_t_f32(4, $rng); >>.

=head2 dirichlet

Draws fractions that add up to 1. alpha is a nonempty array of finite positive shapes. out has the
same length. Returns undef; fills out with fractions in [0, 1] whose sum is 1 within rounding error.
Errors: InvalidInput, NoValue, NoConvergence. Example: C<< my $x = dirichlet([2, 3], [0, 0], $rng);
>>.

=head2 dirichlet_f32

Uses binary32 float inputs and calculations for L</dirichlet>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = dirichlet_f32([2, 3], [0, 0], $rng); >>.

=head2 fisher_f

Draws a ratio of two measures of spread. d1 and d2 are finite and positive. Returns a nonnegative
Perl number. Errors: InvalidInput, NoValue, NoConvergence. Example: C<< my $x = fisher_f(4, 6,
$rng); >>.

=head2 fisher_f_f32

Uses binary32 float inputs and calculations for L</fisher_f>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = fisher_f_f32(4, 6, $rng); >>.

=head2 poisson

Draws an event count. mean is finite, nonnegative, and below 2^53 (2^24 for f32). Returns a
nonnegative integer. Errors: InvalidInput, NoValue, NoConvergence. Example: C<< my $x = poisson(3,
$rng); >>.

=head2 poisson_f32

Uses binary32 float inputs and calculations for L</poisson>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = poisson_f32(3, $rng); >>.

=head2 binomial

Counts successes in n independent trials. n is a nonnegative integer below 2^53 (2^24 for f32). p is
finite and in [0, 1]. Returns an integer in [0, n]. Errors: InvalidInput, NoValue, NoConvergence.
Example: C<< my $x = binomial(10, 0.25, $rng); >>.

=head2 binomial_f32

Uses binary32 float inputs and calculations for L</binomial>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $x = binomial_f32(10, 0.25, $rng); >>.

=head2 bernoulli

Draws an exact yes or no trial for a float probability. p is finite and in [0, 1]. Returns integer 1
with probability p; otherwise 0. Errors: InvalidInput, NoConvergence. Example: C<< my $yes =
bernoulli(0.25, $rng); >>.

=head2 bernoulli_f32

Uses binary32 float inputs and calculations for L</bernoulli>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $yes = bernoulli_f32(0.25, $rng); >>.

=head2 bernoulli_ratio

Draws an exact trial for an integer ratio. numerator and denominator are u64 integers; denominator
is positive; numerator <= denominator. Returns integer 1 with probability numerator/denominator;
otherwise 0. Errors: InvalidInput, NoConvergence. Example: C<< my $yes = bernoulli_ratio(1, 3,
$rng); >>.

=head2 bernoulli_ratio_f32

Calls the same integer function as L</bernoulli_ratio>. The arguments, input limits, return type,
and errors are described there. Integer values keep their integer types.

Example: C<< my $yes = bernoulli_ratio_f32(1, 3, $rng); >>.

=head2 geometric

Counts failures before the first success. p is finite and in (0, 1]. Returns a nonnegative u64
integer. Errors: InvalidInput, NoValue. Example: C<< my $count = geometric(0.25, $rng); >>.

=head2 geometric_f32

Uses binary32 float inputs and calculations for L</geometric>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my $count = geometric_f32(0.25, $rng); >>.

=head2 hypergeometric

Counts marked items picked without replacement. population is a nonnegative integer below 2^32;
successes and draws are integers no greater than population. Returns an integer from max(0, draws +
successes - population) through min(draws, successes). Errors: InvalidInput, NoConvergence. Example:
C<< my $count = hypergeometric(100, 30, 10, $rng); >>.

=head2 hypergeometric_f32

Calls the same integer function as L</hypergeometric>. The arguments, input limits, return type, and
errors are described there. Integer values keep their integer types.

Example: C<< my $count = hypergeometric_f32(100, 30, 10, $rng); >>.

=head2 multinomial

Splits n events among weighted groups. n is a nonnegative integer below 2^53 (2^24 for f32). weights
is nonempty, finite, and nonnegative with finite positive sum. out has the same length. Returns
undef; fills out with integer counts whose sum is n. Errors: InvalidInput, NoValue, NoConvergence.
Example: C<< my @out = (0, 0); multinomial(10, [1, 2], \@out, $rng); >>.

=head2 multinomial_f32

Uses binary32 float inputs and calculations for L</multinomial>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my @out = (0, 0); multinomial_f32(10, [1, 2], \@out, $rng); >>.

=head2 stratified

Places one random point in each equal part of [0, 1]. out has from 1 through 2^32-1 entries. Returns
undef; fills out with Perl numbers. Rounding can reach a stratum boundary. Errors: InvalidInput.
Example: C<< my @out = (0) x 4; stratified(\@out, $rng); >>.

=head2 stratified_f32

Uses binary32 float inputs and calculations for L</stratified>. The arguments, input limits, return
type, and errors are described there. Integer values keep their integer types.

Example: C<< my @out = (0) x 4; stratified_f32(\@out, $rng); >>.

=head2 latin_hypercube

Covers each dimension with one point per equal part. n is in 1..2^32-1. out has a positive multiple
of n entries. perm has n integer scratch entries. Returns undef; fills out in point-major order and
updates perm. Errors: InvalidInput, NoConvergence. Example: C<< my @out = (0) x 6; my @perm = (0) x
3; latin_hypercube(3, \@out, \@perm, $rng); >>.

=head2 latin_hypercube_f32

Uses binary32 float inputs and calculations for L</latin_hypercube>. The arguments, input limits,
return type, and errors are described there. Integer values keep their integer types.

Example: C<< my @out = (0) x 6; my @perm = (0) x 3; latin_hypercube_f32(3, \@out, \@perm, $rng); >>.

=head2 latin_hypercube_centered

Uses the centre of each part in a Latin hypercube. n is in 1..2^32-1. out has a positive multiple of
n entries. perm has n integer scratch entries. Returns undef; fills out with midpoint coordinates in
point-major order and updates perm. Errors: InvalidInput, NoConvergence. Example: C<< my @out = (0)
x 6; my @perm = (0) x 3; latin_hypercube_centered(3, \@out, \@perm, $rng); >>.

=head2 latin_hypercube_centered_f32

Uses binary32 float inputs and calculations for L</latin_hypercube_centered>. The arguments, input
limits, return type, and errors are described there. Integer values keep their integer types.

Example: C<< my @out = (0) x 6; my @perm = (0) x 3; latin_hypercube_centered_f32(3, \@out, \@perm,
$rng); >>.

=head2 jittered_grid

Places one random point in each cell of a cube. k is a positive u32 integer; d is positive; k^d <
2^32. out has k^d*d entries. Returns undef; fills out with k^d points in point-major order. Errors:
InvalidInput. Example: C<< my @out = (0) x 8; jittered_grid(2, 2, \@out, $rng); >>.

=head2 jittered_grid_f32

Uses binary32 float inputs and calculations for L</jittered_grid>. The arguments, input limits,
return type, and errors are described there. Integer values keep their integer types.

Example: C<< my @out = (0) x 8; jittered_grid_f32(2, 2, \@out, $rng); >>.

=head2 choose_sorted

Picks distinct integers in increasing order. n is u64; out has k entries, with k <= n. Returns
undef; fills out with k distinct integers in [0, n). Errors: InvalidInput, NoConvergence. Example:
C<< my @out = (0) x 4; choose_sorted(10, \@out, $rng); >>.

=head2 choose_sorted_f32

Calls the same integer function as L</choose_sorted>. The arguments, input limits, return type, and
errors are described there. Integer values keep their integer types.

Example: C<< my @out = (0) x 4; choose_sorted_f32(10, \@out, $rng); >>.

=head2 reservoir_offer

Offers one integer item to a fair stream sample. items is a nonempty u64 array. seen is a scalar
reference initially 0, below 2^64-1. item is u64. Returns undef; updates items and seen. Errors:
InvalidInput, NoConvergence. Example: C<< my @items = (0) x 3; my $seen = 0;
reservoir_offer(\@items, \$seen, 1, $rng); >>.

=head2 reservoir_offer_f32

Calls the same integer function as L</reservoir_offer>. The arguments, input limits, return type,
and errors are described there. Integer values keep their integer types.

Example: C<< my @items = (0) x 3; my $seen = 0; reservoir_offer_f32(\@items, \$seen, 1, $rng); >>.

=head2 reservoir_skip_start

Starts a stream sampler that skips items. k is a positive u64 count. First fill the reservoir with
the first k items. Returns the initial Perl number w; rounding can reach an endpoint. Errors:
InvalidInput. Example: C<< my $w = reservoir_skip_start(3, $rng); >>.

=head2 reservoir_skip_start_f32

Uses binary32 float inputs and calculations for L</reservoir_skip_start>. The arguments, input
limits, return type, and errors are described there. Integer values keep their integer types.

Example: C<< my $w = reservoir_skip_start_f32(3, $rng); >>.

=head2 reservoir_skip_next

Finds a skip count and a slot to replace. k is a positive u64 count. w is a scalar reference to a
finite number strictly between 0 and 1. Returns (skip, slot) in list context and updates w. Both
results are integers; slot is in [0, k). Errors: InvalidInput, NoValue, NoConvergence. Example: C<<
my $w = 0.5; my ($skip, $slot) = reservoir_skip_next(3, \$w, $rng); >>.

=head2 reservoir_skip_next_f32

Uses binary32 float inputs and calculations for L</reservoir_skip_next>. The arguments, input
limits, return type, and errors are described there. Integer values keep their integer types.

Example: C<< my $w = 0.5; my ($skip, $slot) = reservoir_skip_next_f32(3, \$w, $rng); >>.

=head2 weighted_reservoir_offer

Offers one item to a weighted stream sample. items is a nonempty u64 array; keys has the same
length. len is a scalar reference initially 0, at most the capacity. item is u64. weight is finite
and nonnegative. Returns undef; updates items, keys, and len. Zero weight is ignored. Errors:
InvalidInput, NoValue. Example: C<< my @items = (0) x 3; my @keys = (0) x 3; my $len = 0;
weighted_reservoir_offer(\@items, \@keys, \$len, 1, 2, $rng); >>.

=head2 weighted_reservoir_offer_f32

Uses binary32 float inputs and calculations for L</weighted_reservoir_offer>. The arguments, input
limits, return type, and errors are described there. Integer values keep their integer types.

Example: C<< my @items = (0) x 3; my @keys = (0) x 3; my $len = 0;
weighted_reservoir_offer_f32(\@items, \@keys, \$len, 1, 2, $rng); >>.

=head2 latin_hypercube_centred

Deprecated: use C<latin_hypercube_centered>. See L</latin_hypercube_centered> for inputs, limits,
results, and errors. Example: C<< my @out = (0) x 6; my @perm = (0) x 3; latin_hypercube_centred(3,
\@out, \@perm, $rng); >>.

=head2 latin_hypercube_centred_f32

Deprecated: use C<latin_hypercube_centered_f32>. See L</latin_hypercube_centered_f32> for inputs,
limits, results, and errors.

Example: C<< my @out = (0) x 6; my @perm = (0) x 3; latin_hypercube_centred_f32(3, \@out, \@perm,
$rng); >>.

=head1 ERRORS

C errors throw objects derived from L<Math::RiceMath::Sampling::Error>. The subclasses below use the
prefix C<Math::RiceMath::Sampling::Error::>:

=over 4

=item C<InvalidInput> - An argument or buffer length is outside its domain.

=item C<NoValue> - A result cannot be represented, or a required sum is zero.

=item C<NoConvergence> - A rejection loop reached its round limit. Check the random source.

=item C<NullPointer> - A required C pointer or callback is null.

=item C<Panic> - The C boundary caught an internal Rust panic in a std build.

=item C<UnknownError> - The C boundary returned an unrecognized core error.

=item C<LibraryNotFound> - The native library could not be found. The reason gives installation guidance. This can occur when the module loads.

=back

All subclasses inherit C<message> and string conversion to that message. They expose C<status> (the
full C code), C<kind>, C<kind_name>, C<field>, C<reason>, and C<position> (zero-based C argument
position, or undef). C<expected>, C<found>, C<index>, C<expected_value>, and C<found_value> return
undef unless the C detail marks them present. LibraryNotFound supplies a reason; fields that were
not supplied are undef. C<< Class->throw(%fields) >> throws a new object. C<<
Math::RiceMath::Sampling::Error->class_for_kind($kind) >> returns its subclass name.

Wrong argument counts and random-source failures are plain Perl exceptions. A used-up word array or
callback error is rethrown after the C call returns. Buffers are copied back even on errors. Do not
assume rollback. Catch failures with C<eval> and save C<$@> immediately:

    my $ok = eval { exponential(-1, $rng); 1 };
    if (!$ok) {
        my $error = $@;
        die $error unless ref $error
            && $error->isa('Math::RiceMath::Sampling::Error::InvalidInput');
        warn $error->field . ': ' . $error->reason;
    }

=head1 NUMBER TYPES AND ACCURACY

Base functions use IEEE binary64 (f64), with 53 significant binary digits. The C<_f32> forms round
float inputs and buffer entries to binary32 (f32), with 24 significant binary digits. Float results
return as Perl numbers. Integer arguments, buffers, and results keep their integer C types in both
forms. Bernoulli results are integer 0 or 1. Buffer- only functions return undef.
C<reservoir_skip_next> returns two integers in list context.

Use a Perl build with 64-bit unsigned integers. A u64 is in 0..18446744073709551615; a u32 is in
0..4294967295. C<size_t> counts elements and depends on the platform. Give values in range: the
binding packs or passes them to the declared C type. Use exact integer scalars for large words and
counts. A decimal string can be converted by Perl or FFI for its C argument type; it does not
provide arbitrary precision. Do not convert a large integer through a float: f64 cannot represent
every integer above 2^53. Perl C<rand> alone does not supply a full 64-bit random word.

Arrays are array references. Read-only inputs stay unchanged. Outputs are copied back in place. Keep
callbacks and mutable buffers separate for concurrent calls. Use one random source per thread. The C
library stores no state between calls. A location, scale, and sample share your chosen unit. A rate
uses its inverse unit. Probabilities, shapes, indices, and degrees of freedom have no unit. Rounding
can give zero for a small positive sample or reach a stratum boundary.

The Perl module gives the Rust results for the same random words through the same C library. Tests
compare samples with independent high-precision values and use each fixture row's bound: a small
multiple of machine epsilon times the scale of the calculation. Whole-number checks are exact. These
are checks of tested inputs, not a universal error bound. See the L<validation
report|https://github.com/ricemath/ricemath-sampling/blob/HEAD/docs/validation-report.json>.

=head1 SEE ALSO

L<Math::RiceMath>, L<Math::RiceMath::Sampling::Error>, L<Math::RiceMath::Sampling::Library>,
L<Math::RiceMath::Sampling::FFI>,
L<https://github.com/ricemath/ricemath-sampling/blob/HEAD/docs/perl.md>,
L<https://github.com/ricemath/ricemath-sampling/blob/HEAD/docs/c-api.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report problems at L<https://github.com/ricemath/ricemath-sampling/issues>. Read the module page at
L<https://metacpan.org/pod/Math::RiceMath::Sampling>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under C<MIT OR Apache-2.0>, at your choice. See
L<https://justanyone.com>.

=cut
