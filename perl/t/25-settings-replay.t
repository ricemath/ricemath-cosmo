package main;

use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec     ();
use lib File::Spec->catdir( dirname(__FILE__), 'lib' );
use Test2::V0;
use Replay                          ();
use Math::RiceMath::Cosmo::Settings ();

plan( skip_all => 'settings replay requires RICEMATH_COSMO_RESULTS' )
    if !length( $ENV{RICEMATH_COSMO_RESULTS} // q{} );

# Given generated forward rows, when settings call them, then their bits agree.
my $data   = Replay::read_results( Replay::results_path() );
my %wanted = map { $_ => 1 } qw(age angular_diameter_distance comoving_distance
    distance_modulus lookback_time luminosity_distance);
my %seen;
for my $row ( @{ $data->{rows} } ) {
    next if $row->{precision} ne 'f64' || $row->{status} != 0 || !$wanted{ $row->{name} };
    my @a = map { Replay::from_bits($_) } split /,/x, $row->{args};
    next if $a[0] != 0;
    my $case = join q{:}, $row->{name}, $a[1], $a[5] > 0 ? 'radiation' : 'none';
    next if $seen{$case}++;
    my $settings = settings_of( \@a );
    is( Replay::bits( $settings->call( $row->{name}, $a[9] ) ),
        $row->{results}, "settings replay $case" );
}
for my $name ( sort keys %wanted ) {
    ok( scalar( grep {/\A\Q$name\E:/x} keys %seen ), "$name has a settings replay row" );
}

# Convert the flat model inputs of a generated row to settings.
sub settings_of {
    my ($a)      = @_;
    my $settings = Math::RiceMath::Cosmo::Settings->new;
    my @keys     = qw(parameters.h0 parameters.om0 parameters.t_cmb0 parameters.n_eff w0 wa);
    my @values   = @{$a}[ 2, 3, 5, 6, 7, 8 ];
    $values[4] = -1 if $a->[1] == 0;
    $values[5] =  0 if $a->[1] != 2;
    for my $i ( 0 .. $#keys ) {
        $settings->set( $keys[$i], $values[$i] );
    }
    return $settings;
}

done_testing;

1;
