package Math::RiceMath::Sampling::Error;

use 5.020;
use strict;
use warnings;

use overload
    q{""}    => \&message,
    fallback => 1;

our $VERSION = '0.1.0';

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
    return __PACKAGE__ . q{::} . ( $KIND_CLASS{ $kind // 0 } // 'UnknownError' );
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

=head1 DESCRIPTION

A function of the binding throws an object of a subclass of this class when the C
library returns a non-zero code. The object stringifies to its message. Subclasses:
C<InvalidInput>, C<NoValue>, C<NoConvergence>, C<NullPointer>, C<Panic>,
C<UnknownError> and C<LibraryNotFound>, in the namespace of this class.

=head1 METHODS

=over 4

=item throw

Class method: C<< Class->throw(%fields) >> dies with a new object.

=item status, kind, kind_name, field, reason, position

The C code, its kind (1 to 6), the kind name, the core input name, the core text and
the zero-based argument position (or undef).

=item expected, found, index, expected_value, found_value

The number fields that the C detail marks in its C<set> bits. Others are undef.

=back

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
