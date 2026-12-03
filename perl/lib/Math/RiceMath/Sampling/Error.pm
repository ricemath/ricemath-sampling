package Math::RiceMath::Sampling::Error;

use 5.020;
use strict;
use warnings;

use overload
    q{""}    => \&message,
    fallback => 1;

our $VERSION = '0.1.0';

# One subclass per C kind (code 1 to 6) and one for a missing library.
my %KIND_CLASS = (
    1 => 'InvalidInput',
    2 => 'NoValue',
    3 => 'NoConvergence',
    4 => 'NullPointer',
    5 => 'Panic',
    6 => 'UnknownError',
);
for my $suffix ( values %KIND_CLASS, 'LibraryNotFound' ) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- builds the class tree from one list
    @{ __PACKAGE__ . "::${suffix}::ISA" } = (__PACKAGE__);
}

sub class_for_kind {
    my ( $class, $kind ) = @_;
    my $suffix = $KIND_CLASS{ $kind // 0 } // 'UnknownError';
    return __PACKAGE__ . "::$suffix";
}

sub throw {
    my ( $class, %fields ) = @_;
    die bless {%fields}, $class;
}

sub message {
    my ($self) = @_;
    my @parts = grep { defined && length } $self->kind_name, $self->field, $self->reason;
    return join( ': ', @parts ) || ref $self;
}

for my $name (qw(status kind kind_name field reason position expected found index expected_value found_value)) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- builds the accessors from one list
    *{ __PACKAGE__ . "::$name" } = sub { return $_[0]{$name} };
}

1;

__END__

=head1 NAME

Math::RiceMath::Sampling::Error - Errors of the RiceMath sampling binding

=head1 SYNOPSIS

    use Math::RiceMath::Sampling qw(uniform_below);
    my $word = eval { uniform_below( 0, sub { 1 } ) };
    if ( my $e = $@ ) {
        print $e->kind_name, ' ', $e->field, ' ', $e->position, "\n";
    }

=head1 DESCRIPTION

Every function of the binding throws an object of a subclass of this class when
the C library returns a non-zero code. The object stringifies to its message.

=head1 SUBCLASSES

C<InvalidInput>, C<NoValue>, C<NoConvergence>, C<NullPointer>, C<Panic> and
C<UnknownError> (one for each C kind) and C<LibraryNotFound>, all in the
namespace C<Math::RiceMath::Sampling::Error>.

=head1 METHODS

=over 4

=item throw

Class method: C<< Class->throw(%fields) >> dies with a new object.

=item status

The C return code, C<kind + 256 * (position + 1)> or the kind alone.

=item kind

The C kind, 1 to 6.

=item kind_name

The name of the kind, such as C<invalid_input>.

=item field

The name of the core input, empty when the error has none.

=item reason

The text of the core error.

=item position

The zero-based C argument position, or undef.

=item expected, found, index, expected_value, found_value

The number fields that the C detail marks in its C<set> bits. Others are undef.

=item message

The text that the object stringifies to.

=back

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
