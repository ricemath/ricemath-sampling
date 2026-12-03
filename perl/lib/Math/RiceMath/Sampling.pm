package Math::RiceMath::Sampling;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);
use Math::RiceMath::Sampling::Error ();

our $VERSION = '0.1.0';

# Loaded when this module runs, not when it compiles (a syntax check needs no FFI::Platypus).
require Math::RiceMath::Sampling::FFI;

# Argument tokens in C order (the length of a buffer follows it, the detail is last):
#   T scalar float  u scalar uint64  s scalar size_t  r random source (next_u64, ctx)
#   <x buffer read only  =x buffer changed in place  >x scalar result (x: T float, u uint64, i uint32, z size_t)
# Row: Perl name, C name, Perl argument names, tokens. A twin _f32 uses float for T.
my @TABLE = (
    [ 'uniform_open',             'uniform_open',             'bits',                                'u >T' ],
    [ 'uniform_fine',             'uniform_fine',             'rng',                                 'r >T' ],
    [ 'uniform_below',            'uniform_below',            'n rng',                               'u r >u' ],
    [ 'shuffle',                  'shuffle_u64',              'items rng',                           '=u r' ],
    [ 'alias_build',              'alias_build',              'weights threshold alias work',        '<u =u =i =i >u' ],
    [ 'alias_sample',             'alias_sample',             'threshold alias total rng',           '<u <i u r >z' ],
    [ 'alias_weights_from_float', 'alias_weights_from_float', 'weights scaled',                      '<T =u >i' ],
    [ 'alias_build_float',        'alias_build_float',        'weights scaled threshold alias work', '<T =u =u =i =i >u' ],
    [ 'exponential',              'exponential',              'rate rng',                            'T r >T' ],
    [ 'weibull',                  'weibull',                  'shape scale rng',                     'T T r >T' ],
    [ 'gumbel',                   'gumbel',                   'location scale rng',                  'T T r >T' ],
    [ 'logistic',                 'logistic',                 'location scale rng',                  'T T r >T' ],
    [ 'cauchy',                   'cauchy',                   'location scale rng',                  'T T r >T' ],
    [ 'pareto',                   'pareto',                   'shape scale rng',                     'T T r >T' ],
    [ 'standard_normal',          'standard_normal',          'rng',                                 'r >T' ],
    [ 'normal',                   'normal',                   'mean standard_deviation rng',         'T T r >T' ],
    [ 'normal_tail',              'normal_tail',              'a rng',                               'T r >T' ],
    [ 'normal_truncated',         'normal_truncated',         'lower upper rng',                     'T T r >T' ],
    [ 'normal_between',           'normal_between',           'mean std_dev lower upper rng',        'T T T T r >T' ],
    [ 'cholesky_lower',           'cholesky_lower',           'covariance n lower',                  '<T s =T' ],
    [ 'multivariate_normal',      'multivariate_normal',      'mean lower out rng',                  '<T <T =T r' ],
    [ 'unit_sphere',              'unit_sphere',              'out rng',                             '=T r' ],
    [ 'unit_ball',                'unit_ball',                'out rng',                             '=T r' ],
);

# The C library has no float twin for these; the _f32 name calls the same C function.
my %NO_NATIVE_F32 = map { $_ => 1 } qw(uniform_below shuffle alias_build alias_sample);

my %C_TYPE = ( u => 'uint64', s => 'size_t', i => 'uint32', z => 'size_t' );
my %PACK   = ( u => 'Q', i => 'L', z => 'J' );
my @DETAIL_BITS = ( [ 1, 'expected' ], [ 2, 'found' ], [ 4, 'index' ], [ 8, 'expected_value' ], [ 16, 'found_value' ] );

our @EXPORT_OK;

sub _types_for {
    my ( $tokens, $float ) = @_;
    my %type = ( %C_TYPE, T => $float );
    my @types;
    for my $token ( @{$tokens} ) {
        my ( $mode, $kind ) = length $token == 1 ? ( q{}, $token ) : split //msx, $token;
        if    ( $kind eq 'r' ) { push @types, 'next_u64', 'opaque' }
        elsif ( $mode eq q{} ) { push @types, $type{$kind} }
        elsif ( $mode eq '<' || $mode eq '=' ) { push @types, 'opaque', 'size_t' }
        else                   { push @types, 'opaque' }
    }
    return \@types;
}

sub _word_source {
    my ( $rng, $failures ) = @_;
    return sub {
        my $word = eval { ref $rng eq 'CODE' ? $rng->() : ( shift @{$rng} // die "random source is exhausted\n" ) };
        return $word if defined $word;
        push @{$failures}, $@ || "random source gave no word\n";
        return 1 << 63;
    };
}

# Pack the buffers, return the C arguments, the in-place buffers and the result buffer.
sub _arguments {
    my ( $tokens, $values, $pack, $source ) = @_;
    my ( @c_args, @keep, @changed, $result );
    my @values = @{$values};
    for my $token ( @{$tokens} ) {
        my ( $mode, $kind ) = length $token == 1 ? ( q{}, $token ) : split //msx, $token;
        if ( $kind eq 'r' ) { push @c_args, $source, undef; next }
        if ( $mode eq q{} ) { push @c_args, shift @values; next }
        my $array = $mode eq '>' ? [0] : shift @values;
        push @keep, pack $pack->{$kind} . q{*}, @{$array};
        push @c_args, Math::RiceMath::Sampling::FFI::buffer_pointer( $keep[-1] );
        push @c_args, scalar @{$array} if $mode ne '>';
        push @changed, [ $array, $#keep, $pack->{$kind} ] if $mode eq q{=};
        $result = [ $#keep, $pack->{$kind} ] if $mode eq '>';
    }
    return ( \@c_args, \@keep, \@changed, $result );
}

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
        my $name = $bit->[1];
        $fields{$name} = $detail->$name if $detail->set & $bit->[0];
    }
    Math::RiceMath::Sampling::Error->class_for_kind( $fields{kind} )->throw(%fields);
    return;
}

sub _text { my ($text) = @_; $text //= q{}; $text =~ s/\0.*//msx; return $text }

sub _make {
    my ( $c_name, $names, $spec, $suffix, $native_suffix ) = @_;
    my @tokens = split q{ }, $spec;
    my $float  = $suffix ? 'float' : 'double';
    my $pack   = { %PACK, T => $suffix ? 'f' : 'd' };
    my $call   = Math::RiceMath::Sampling::FFI::function( "rm_sampling_$c_name$native_suffix", _types_for( \@tokens, $float ) );
    my @names  = split q{ }, $names;
    return sub {
        die 'expected ' . scalar(@names) . " arguments ($names)\n" if @_ != @names;
        my ( @failures, %arg );
        @arg{@names} = @_;
        my $source = exists $arg{rng} ? Math::RiceMath::Sampling::FFI::callback( _word_source( $arg{rng}, \@failures ) ) : undef;
        my ( $c_args, $keep, $changed, $result ) = _arguments( \@tokens, [ map { $arg{$_} } grep { $_ ne 'rng' } @names ], $pack, $source );
        my $detail = Math::RiceMath::Sampling::FFI::Detail->new;
        my $code   = $call->call( @{$c_args}, $detail->pointer );
        for my $buffer ( @{$changed} ) { @{ $buffer->[0] } = unpack $buffer->[2] . q{*}, $keep->[ $buffer->[1] ] }
        die $failures[0] if @failures;
        _throw( $code, $detail ) if $code;
        return $result ? unpack( $result->[1], $keep->[ $result->[0] ] ) : undef;
    };
}

for my $row (@TABLE) {
    my ( $name, $c_name, $names, $spec ) = @{$row};
    for my $suffix ( q{}, '_f32' ) {
        my $native_suffix = $NO_NATIVE_F32{$name} ? q{} : $suffix;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- one table builds every public sub
        *{ __PACKAGE__ . "::$name$suffix" } = _make( $c_name, $names, $spec, $suffix, $native_suffix );
        push @EXPORT_OK, "$name$suffix";
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Sampling - Sampling through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Sampling qw(uniform_below normal);

    my @words = ( 1, 2, 3 );
    my $index = uniform_below( 10, \@words );
    my $value = normal( 0, 1, sub { next_word() } );

=head1 DESCRIPTION

This distribution is the Perl binding for the RiceMath sampling C library, through
FFI::Platypus 2.x. Each function below also has a C<_f32> twin (C<uniform_open_f32>)
that uses C float. The four integer functions C<uniform_below>, C<shuffle>,
C<alias_build> and C<alias_sample> call the same C function for both names.

A C<$rng> argument is a code reference that returns one 64-bit word per call, or an
array reference of words that the call consumes in order. An array reference argument
that the C function fills (C<$items>, C<$threshold>, C<$out>) is changed in place.
A scalar result is the return value. The result of a function with no scalar result
is undef.

=head1 FUNCTIONS

=over 4

=item uniform_open( $bits ), uniform_open_f32

A value of the open grid in (0, 1) from 64 source bits.

=item uniform_fine( $rng ), uniform_fine_f32

A value in the range from the smallest positive number to 1.

=item uniform_below( $n, $rng ), uniform_below_f32

An integer in the range 0 up to but not including C<$n>.

=item shuffle( $items, $rng ), shuffle_f32

Shuffles the array of integers in place.

=item alias_build( $weights, $threshold, $alias, $work ), alias_build_f32

Builds the alias table in place; returns the total weight.

=item alias_sample( $threshold, $alias, $total, $rng ), alias_sample_f32

An index from a built table.

=item alias_weights_from_float( $weights, $scaled ), alias_weights_from_float_f32

Scales float weights to integers; returns the number of positive weights lost.

=item alias_build_float( $weights, $scaled, $threshold, $alias, $work ), alias_build_float_f32

Scales float weights and builds the table; returns the total weight.

=item exponential( $rate, $rng ), exponential_f32

An exponential value.

=item weibull( $shape, $scale, $rng ), weibull_f32

A Weibull value.

=item gumbel( $location, $scale, $rng ), gumbel_f32

A Gumbel value.

=item logistic( $location, $scale, $rng ), logistic_f32

A logistic value.

=item cauchy( $location, $scale, $rng ), cauchy_f32

A Cauchy value.

=item pareto( $shape, $scale, $rng ), pareto_f32

A Pareto value.

=item standard_normal( $rng ), standard_normal_f32

A standard normal value.

=item normal( $mean, $standard_deviation, $rng ), normal_f32

A normal value.

=item normal_tail( $a, $rng ), normal_tail_f32

A standard normal value of at least C<$a>.

=item normal_truncated( $lower, $upper, $rng ), normal_truncated_f32

A standard normal value inside the bounds.

=item normal_between( $mean, $std_dev, $lower, $upper, $rng ), normal_between_f32

A normal value inside the bounds.

=item cholesky_lower( $covariance, $n, $lower ), cholesky_lower_f32

Fills C<$lower> (n by n, row-major) with the lower Cholesky factor.

=item multivariate_normal( $mean, $lower, $out, $rng ), multivariate_normal_f32

Fills C<$out> with a multivariate normal vector.

=item unit_sphere( $out, $rng ), unit_sphere_f32

Fills C<$out> with a point on the unit sphere.

=item unit_ball( $out, $rng ), unit_ball_f32

Fills C<$out> with a point in the unit ball.

=back

=head1 ERRORS

A non-zero C code throws an object of a subclass of
L<Math::RiceMath::Sampling::Error>: C<InvalidInput>, C<NoValue>, C<NoConvergence>,
C<NullPointer>, C<Panic> or C<UnknownError>. It holds C<status>, C<kind>, C<kind_name>,
C<field>, C<reason>, C<position> and the number fields that the C detail marks.
A missing library throws C<Math::RiceMath::Sampling::Error::LibraryNotFound>.
A die in a random source code reference is thrown again after the call.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
