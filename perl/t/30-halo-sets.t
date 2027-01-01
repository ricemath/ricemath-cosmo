package main;

use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec     ();
use Test2::V0;
use Math::RiceMath::Cosmo           ();
use Math::RiceMath::Cosmo::FFI      ();
use Math::RiceMath::Cosmo::Settings ();

plan( skip_all => 'no native library found' )
    if !eval { Math::RiceMath::Cosmo::FFI::library_path() };

my $data = File::Spec->catfile( dirname(__FILE__), ( File::Spec->updir ) x 2, 'tests', 'data',
    'halo.tsv' );
plan( skip_all => 'tests/data/halo.tsv is not in this tree' ) if !-f $data;

my %eps   = ( f64 => 2**-52, f32 => 2**-23 );
my %model = map { $_ => 1 } qw(virial_overdensity_bn98 halo_radius_kpc halo_mass_msun);
my %keyed = map { $_ => 1 } qw(halo_concentration halo_multiplicity);

# Given the reference file, when each row is computed, then it is within k eps |oracle|.
open my $fh, '<', $data or croak "cannot read $data: $!";
my @lines = <$fh>;
close $fh or croak "cannot close $data: $!";
my ( %seen, $bad );
for my $line (@lines) {
    chomp $line;
    next if $line =~ /^\#/x || $line =~ /^function\t/x || !length $line;
    my @f = split /\t/x, $line;
    my ( $name, $kind, $key ) = @f[ 0 .. 2 ];
    next if $name eq 'tinker_alpha';
    my @a        = grep { $_ ne q{-} && $_ ne q{} } @f[ 3 .. 7 ];
    my $function = Math::RiceMath::Cosmo->can( $name . ( $kind eq 'f32' ? '_f32' : q{} ) )
        or croak "missing $name";
    my $got
        = $model{$name} ? $function->( { h0 => $a[0], om0 => $a[1] }, @a[ 2 .. $#a ] )
        : $keyed{$name} ? $function->( $key, @a )
        :                 $function->(@a);
    my $oracle = $f[8] + 0;
    my $bound  = $f[9] * $eps{$kind} * abs $oracle;
    $bad .= "$line got $got\n" if abs( $got - $oracle ) > $bound;
    $seen{$name}++;

    # Given the same oracle row, when called through settings, then its bound holds.
    if (   $kind eq 'f64'
        && $name =~ /\Ahalo_(?:radius_kpc|mass_msun|concentration|multiplicity)\z/x )
    {
        my $via_settings = settings_value( $name, $key, \@a );
        ok( abs( $via_settings - $oracle ) <= $bound, "$name settings oracle $key" );
    }
}
is( $bad, undef, 'every row agrees with the reference' );
is( [ sort keys %seen ],
    [   sort qw(virial_overdensity_bn98 halo_radius_kpc halo_mass_msun nfw_density_msun_kpc3
            nfw_enclosed_mass_msun nfw_circular_velocity_km_s nfw_potential_km2_s2
            nfw_convert_concentration halo_concentration halo_multiplicity)
    ],
    'every function has rows'
);

# Given a model, when the scale, interval and observer functions run, then the identities hold.
my $c = { h0 => 70, om0 => 0.3 };
is( Math::RiceMath::Cosmo::lookback_time_between( $c, 0.5, 0.5 ), 0, 'zero interval' );
my $parts = Math::RiceMath::Cosmo::lookback_time_between( $c, 0, 1 )
    + Math::RiceMath::Cosmo::lookback_time_between( $c, 1, 2 );
ok( abs( $parts / Math::RiceMath::Cosmo::lookback_time_between( $c, 0, 2 ) - 1 ) < 1e-12,
    'additive' );
ok( abs(60 * Math::RiceMath::Cosmo::proper_kpc_per_arcsec( $c, 1 )
            / Math::RiceMath::Cosmo::proper_kpc_per_arcmin( $c, 1 ) - 1
    ) < 1e-12,
    'arcsec is a sixtieth of arcmin'
);
my $sky = 4 * atan2( 1, 1 ) * 4 * ( 180 / ( 4 * atan2( 1, 1 ) ) )**2 * ( 1 - 1e-12 );
ok( abs(      Math::RiceMath::Cosmo::survey_comoving_volume( $c, 0, 1, $sky )
            / Math::RiceMath::Cosmo::comoving_volume( $c, 1 ) - 1
    ) < 1e-9,
    'whole sky'
);
my $lum = Math::RiceMath::Cosmo::luminosity_erg_s( $c, 0.5, 1e-13 );
ok( abs( Math::RiceMath::Cosmo::flux_erg_s_cm2( $c, 0.5, $lum ) / 1e-13 - 1 ) < 1e-12,
    'round trip' );
ok( Math::RiceMath::Cosmo::band_luminosity_erg_s( $c, 0.5, 1e-13, 2 ) > 0, 'band luminosity' );

# Given the named sets, when they are read, then the model of a set has its h0 and om0.
my @keys = Math::RiceMath::Cosmo::cosmology_set_keys();
is( scalar @keys, 4, 'four sets' );
for my $key (@keys) {
    my $named = Math::RiceMath::Cosmo::cosmology_set($key);
    my $model = Math::RiceMath::Cosmo::cosmology_from_set($key);
    is( $model->{h0},  $named->{h0}[0],  "$key h0" );
    is( $model->{om0}, $named->{om0}[0], "$key om0" );
}
is( Math::RiceMath::Cosmo::cosmology_set('planck2018_ttteee_lowe_lensing')->{h0}[0],
    67.36, 'Planck h0' );
is( Math::RiceMath::Cosmo::cosmology_set('wmap9_ecmb_bao_h0')->{t_cmb0},
    undef, 'absent value is undef' );
is( Math::RiceMath::Cosmo::cosmology_from_set( $keys[0], 0 )->{t_cmb0}, 0, 'no radiation' );
ok( Math::RiceMath::Cosmo::omega_photon( Math::RiceMath::Cosmo::cosmology_from_set( $keys[0] ), 0 )
        > 0,
    'the set model works in a function'
);

# Given one invalid input for each function, when it is called, then an InvalidInput error is thrown.
my @bad = (
    sub { Math::RiceMath::Cosmo::proper_kpc_per_arcsec( $c, -2 ) },
    sub { Math::RiceMath::Cosmo::lookback_time_between( $c, -2, 1 ) },
    sub { Math::RiceMath::Cosmo::survey_comoving_volume( $c, 0, 1, -1 ) },
    sub { Math::RiceMath::Cosmo::virial_overdensity_bn98( $c, -2 ) },
    sub { Math::RiceMath::Cosmo::halo_radius_kpc( $c, 0, -1, 200 ) },
    sub { Math::RiceMath::Cosmo::halo_mass_msun( $c, 0, -1, 200 ) },
    sub { Math::RiceMath::Cosmo::nfw_density_msun_kpc3( 1e12, -1, 5, 10 ) },
    sub { Math::RiceMath::Cosmo::nfw_enclosed_mass_msun( 1e12, -1, 5, 10 ) },
    sub { Math::RiceMath::Cosmo::nfw_circular_velocity_km_s( 1e12, -1, 5, 10 ) },
    sub { Math::RiceMath::Cosmo::nfw_potential_km2_s2( 1e12, -1, 5, 10 ) },
    sub { Math::RiceMath::Cosmo::nfw_convert_concentration( -1, 200, 500 ) },
    sub { Math::RiceMath::Cosmo::halo_concentration( 'no such key', 1e12, 0 ) },
    sub { Math::RiceMath::Cosmo::halo_multiplicity( 'no such key', 1, 0 ) },
    sub { Math::RiceMath::Cosmo::luminosity_erg_s( $c, -2, 1e-13 ) },
    sub { Math::RiceMath::Cosmo::flux_erg_s_cm2( $c, -2, 1e40 ) },
    sub { Math::RiceMath::Cosmo::band_luminosity_erg_s( $c, -2, 1e-13, 2 ) },
    sub { Math::RiceMath::Cosmo::cosmology_set('no such key') },
    sub { Math::RiceMath::Cosmo::cosmology_from_set('no such key') },
);
my $index = 0;
for my $call (@bad) {
    isa_ok(
        dies { $call->() },
        ['Math::RiceMath::Cosmo::Error::InvalidInput'],
        'invalid input ' . $index++
    );
}

# Replay a halo oracle row through its settings form.
sub settings_value {
    my ( $name, $key, $a ) = @_;
    my $settings = Math::RiceMath::Cosmo::Settings->new;
    my @numbers;
    if ( $model{$name} ) {
        $settings->set( 'parameters.h0',     $a->[0] );
        $settings->set( 'parameters.om0',    $a->[1] );
        $settings->set( 'include_radiation', 0 );
        $settings->set( 'halo_overdensity',  $a->[4] );
        @numbers = @{$a}[ 2, 3 ];
    }
    elsif ( $name eq 'halo_concentration' ) {
        $settings->set_named( 'concentration_relation', $key );
        $settings->set_named( 'halo_reference',         'virial_bn98' ) if $key =~ /_vir\z/x;

        # The oracle mass uses solar masses / h; settings take solar masses.
        $settings->set( 'parameters.h0', 100 );
        @numbers = @{$a};
    }
    else {
        $settings->set_named( 'multiplicity_function', $key );
        @numbers = @{$a};
    }
    return $settings->call( $name, @numbers );
}

done_testing;

1;
