package Math::RiceMath::Sampling;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);
use Math::RiceMath::Sampling::Error ();

our $VERSION = '0.1.0';

# Loaded when this module runs, not when it compiles (a syntax check needs no FFI::Platypus).
require Math::RiceMath::Sampling::FFI;

# Tokens in C order (a buffer is followed by its length, the detail is last):
#   T float  u uint64  s size_t  r random source  <x read only  =x in place  >x result (x: T u i z)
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
my %C_TYPE        = ( u => 'uint64', s => 'size_t', i => 'uint32', z => 'size_t' );
my %PACK          = ( u => 'Q', i => 'L', z => 'J' );
my @DETAIL_BITS   = ( [ 1, 'expected' ], [ 2, 'found' ], [ 4, 'index' ], [ 8, 'expected_value' ], [ 16, 'found_value' ] );

our @EXPORT_OK;

sub _token { my ($token) = @_; return length $token == 1 ? ( q{}, $token ) : split //msx, $token }

sub _types_for {
    my ( $tokens, $float ) = @_;
    my %type = ( %C_TYPE, T => $float );
    my @types;
    for my $token ( @{$tokens} ) {
        my ( $mode, $kind ) = _token($token);
        push @types, $kind eq 'r' ? ( 'next_u64', 'opaque' ) : $mode eq q{} ? $type{$kind} : $mode eq '>' ? 'opaque' : ( 'opaque', 'size_t' );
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

# Pack the buffers; return the C arguments, the packed buffers, the in-place ones and the result.
sub _arguments {
    my ( $tokens, $values, $pack, $source ) = @_;
    my ( @c_args, @keep, @changed, $result );
    my @values = @{$values};
    for my $token ( @{$tokens} ) {
        my ( $mode, $kind ) = _token($token);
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
    for my $bit (@DETAIL_BITS) { $fields{ $bit->[1] } = $detail->${ \$bit->[1] } if $detail->set & $bit->[0] }
    Math::RiceMath::Sampling::Error->class_for_kind( $fields{kind} )->throw(%fields);
    return;
}

sub _make {
    my ( $c_name, $names, $spec, $suffix, $native_suffix ) = @_;
    my @tokens = split q{ }, $spec;
    my $pack   = { %PACK, T => $suffix ? 'f' : 'd' };
    my $types  = _types_for( \@tokens, $suffix ? 'float' : 'double' );
    my $call   = Math::RiceMath::Sampling::FFI::function( "rm_sampling_$c_name$native_suffix", $types );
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
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- one table builds every public sub
        *{ __PACKAGE__ . "::$name$suffix" } = _make( $c_name, $names, $spec, $suffix, $NO_NATIVE_F32{$name} ? q{} : $suffix );
        push @EXPORT_OK, "$name$suffix";
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Sampling - Sampling through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Sampling qw(uniform_below normal);
    my $index = uniform_below( 10, [ 1, 2, 3 ] );
    my $value = normal( 0, 1, sub { next_word() } );

=head1 DESCRIPTION

The Perl binding for the RiceMath sampling C library, through FFI::Platypus 2.x. Each
function also has a C<_f32> twin (C<uniform_open_f32>) that uses C float. The integer
functions C<uniform_below>, C<shuffle>, C<alias_build> and C<alias_sample> call the same C
function for both names. A C<$rng> is a code reference that returns one 64-bit word per
call, or an array reference of words that the call consumes in order. An array reference
that the C function fills is changed in place. The scalar result is the return value.

=head1 FUNCTIONS

=over 4

=item uniform_open( $bits ), uniform_open_f32, uniform_fine( $rng ), uniform_fine_f32

An open-grid value in (0, 1) from 64 bits; a fine value from the smallest positive number to 1.

=item uniform_below( $n, $rng ), uniform_below_f32, shuffle( $items, $rng ), shuffle_f32

An integer from 0 up to but not including C<$n>; a shuffle of an integer array in place.

=item alias_build( $weights, $threshold, $alias, $work ), alias_build_f32, alias_sample( $threshold, $alias, $total, $rng ), alias_sample_f32

Builds an alias table in place and returns the total; draws an index from a built table.

=item alias_weights_from_float( $weights, $scaled ), alias_weights_from_float_f32, alias_build_float( $weights, $scaled, $threshold, $alias, $work ), alias_build_float_f32

Scales float weights to integers (returns the positive weights lost); scales and builds.

=item exponential( $rate, $rng ), exponential_f32, weibull( $shape, $scale, $rng ), weibull_f32, gumbel( $location, $scale, $rng ), gumbel_f32, logistic( $location, $scale, $rng ), logistic_f32, cauchy( $location, $scale, $rng ), cauchy_f32, pareto( $shape, $scale, $rng ), pareto_f32

One value of the named distribution, by inversion.

=item standard_normal( $rng ), standard_normal_f32, normal( $mean, $standard_deviation, $rng ), normal_f32, normal_tail( $a, $rng ), normal_tail_f32, normal_truncated( $lower, $upper, $rng ), normal_truncated_f32, normal_between( $mean, $std_dev, $lower, $upper, $rng ), normal_between_f32

A normal value: standard, scaled, from the tail at C<$a>, truncated, or scaled and truncated.

=item cholesky_lower( $covariance, $n, $lower ), cholesky_lower_f32, multivariate_normal( $mean, $lower, $out, $rng ), multivariate_normal_f32, unit_sphere( $out, $rng ), unit_sphere_f32, unit_ball( $out, $rng ), unit_ball_f32

Fills C<$lower> with the Cholesky factor; fills C<$out> with a multivariate normal vector, a
point on the unit sphere or a point in the unit ball.

=back

=head1 ERRORS

A non-zero C code throws an object of a subclass of L<Math::RiceMath::Sampling::Error>
(C<InvalidInput>, C<NoValue>, C<NoConvergence>, C<NullPointer>, C<Panic>, C<UnknownError>)
with C<status>, C<kind>, C<kind_name>, C<field>, C<reason>, C<position> and the number
fields that the C detail marks. A missing library throws C<LibraryNotFound>. A die in a
random source is thrown again after the call.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
