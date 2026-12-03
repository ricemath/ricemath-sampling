package Math::RiceMath::Sampling::FFI::Detail;

use 5.020;
use strict;
use warnings;

# The record of rm_sampling_error_detail, 208 bytes. FFI::Platypus::Record is a separate
# distribution, so the record is a zeroed buffer with the C field order and types:
# int32 code, uint32 set, uint64 expected, found, index, double expected_value,
# found_value, char field[32], char reason[128].
my $LAYOUT = 'l L Q Q Q d d Z32 Z128';
my @FIELDS = qw(code set expected found index expected_value found_value field reason);

sub new {
    my ($class) = @_;
    my $bytes = "\0" x 208;
    return bless \$bytes, $class;
}

sub pointer { my ($self) = @_; return Math::RiceMath::Sampling::FFI::buffer_pointer( ${$self} ) }

for my $position ( 0 .. $#FIELDS ) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- builds the accessors from one list
    *{ __PACKAGE__ . "::$FIELDS[$position]" } = sub { my ($self) = @_; return ( unpack $LAYOUT, ${$self} )[$position] };
}

package Math::RiceMath::Sampling::FFI;

use File::Basename qw(dirname);
use File::Spec     ();
use Math::RiceMath::Sampling::Error ();

our $VERSION = '0.1.0';

# FFI::Platypus loads when this module runs, not when it compiles, so that a syntax check
# works on a machine without it.
require FFI::Platypus;
require FFI::Platypus::Buffer;
FFI::Platypus->VERSION(2.00);

sub buffer_pointer { return ( FFI::Platypus::Buffer::scalar_to_buffer( $_[0] ) )[0] }

sub library_path {
    my $explicit = $ENV{RICEMATH_SAMPLING_LIB};
    my $extension = $^O eq 'darwin' ? 'dylib' : 'so';
    my $root = File::Spec->catdir( dirname(__FILE__), ( File::Spec->updir ) x 5 );
    my $built = File::Spec->catfile( $root, 'target', 'release', "libricemath_sampling_capi.$extension" );
    for my $path ( grep { defined && length } $explicit, $built ) {
        return $path if -f $path;
    }
    Math::RiceMath::Sampling::Error::LibraryNotFound->throw(
        reason => 'library not found: RICEMATH_SAMPLING_LIB=' . ( $explicit // '(unset)' ) . " or $built" );
    return;
}

my $ffi = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
$ffi->type( '(opaque)->uint64' => 'next_u64' );

my $kind_of      = $ffi->function( rm_sampling_error_kind      => ['int32'] => 'int32' );
my $kind_name_of = $ffi->function( rm_sampling_error_kind_name => ['int32'] => 'string' );

sub function {
    my ( $c_name, $types ) = @_;
    return $ffi->function( $c_name => [ @{$types}, 'opaque' ] => 'int32' );
}

sub callback {
    my ($code) = @_;
    return $ffi->closure($code);
}

sub kind      { return $kind_of->call( $_[0] ) }
sub kind_name { return $kind_name_of->call( $_[0] ) }

1;

__END__

=head1 NAME

Math::RiceMath::Sampling::FFI - Internal FFI::Platypus plumbing

=head1 DESCRIPTION

Internal. This module finds the C library (the path in the environment variable
C<RICEMATH_SAMPLING_LIB>, else C<target/release/libricemath_sampling_capi.so> under
the repository root) and declares the error detail record. A missing library
throws C<Math::RiceMath::Sampling::Error::LibraryNotFound>, naming both places.

=head1 FUNCTIONS

=over 4

=item library_path

The path of the C library.

=item function

Binds a C function by name and argument types, with the detail record last.

=item callback

Wraps a code reference as the C random source type.

=item kind, kind_name

The kind and the static kind name of a C status code.

=back

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
