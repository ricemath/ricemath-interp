package Math::RiceMath::Interp;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Interp - Perl binding of the ricemath-interp C library

=head1 SYNOPSIS

    use Math::RiceMath::Interp ();
    print "$Math::RiceMath::Interp::VERSION\n";

=head1 DESCRIPTION

This module binds the C library built by the C<capi/> crate with L<FFI::Platypus>.
Later parts add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
