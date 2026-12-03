package Math::RiceMath::Interp::Error;
use strict;
use warnings;
use Carp qw(croak);
use overload q{""} => sub { return $_[0]->{message} }, fallback => 1;
our @KINDS = qw(Ok TooFewPoints NotIncreasing NotFinite LengthMismatch BufferTooShort
    InvalidInput OutsideGrid OutOfRange NullPointer Panic UnknownError LibraryNotFound);
for my $kind (@KINDS) {
    my $class = __PACKAGE__ . "::$kind";
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the fixed error hierarchy.
    @{"${class}::ISA"} = (__PACKAGE__);
}
for my $field (
    qw(status kind kind_name field reason position expected found index
    expected_value found_value message)
    )
{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install read-only accessors.
    *{$field} = sub { return $_[0]->{$field} };
}

sub throw {
    my ( $class, %fields ) = @_;
    $fields{message} //= join q{: }, map { $fields{$_} // q{} } qw(kind_name field reason);
    croak bless \%fields, $class;
}
1;
__END__
=head1 NAME

Math::RiceMath::Interp::Error - Structured interpolation exceptions

=head1 DESCRIPTION

Exceptions stringify to their message. Accessors expose status (the complete C
code), kind, kind_name, field, reason and position (-1 if absent). Numeric
accessors expected, found, index, expected_value and found_value return undef
unless the corresponding C detail bit is set. Each C kind has a subclass with
its CamelCase name; LibraryNotFound reports both library search locations.
The throw class method accepts named fields and throws an exception object.

=head1 LICENSE

MIT OR Apache-2.0

=cut
