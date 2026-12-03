package Math::RiceMath::Extreme;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Extreme - extreme value statistics over the ricemath-extreme C library

=head1 SYNOPSIS

    use Math::RiceMath::Extreme ();
    print "version $Math::RiceMath::Extreme::VERSION\n";

=head1 DESCRIPTION

Binding of the C library built by C<capi/>, using L<FFI::Platypus>.
Later parts add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
