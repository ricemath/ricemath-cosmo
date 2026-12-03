package Math::RiceMath::Cosmo;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Exporter 'import';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Cosmo - Perl binding of the ricemath cosmology C library

=head1 SYNOPSIS

    use Math::RiceMath::Cosmo ();
    print "version $Math::RiceMath::Cosmo::VERSION\n";

=head1 DESCRIPTION

This dist binds the C library built by the C<capi/> crate with
L<FFI::Platypus>. Later releases add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
