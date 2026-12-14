use strict;
use warnings;
use Math::RiceMath::Cosmo qw(comoving_distance);

my $ok = eval { comoving_distance( { h0 => -70, om0 => 0.3 }, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: field %s: %s\n", $error->kind_name, $error->field, $error->reason;
}
