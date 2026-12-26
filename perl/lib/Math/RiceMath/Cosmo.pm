package Math::RiceMath::Cosmo;

use strict;
use warnings;

our $VERSION = 'v0.1.2';

use Exporter 'import';
use Math::RiceMath::Cosmo::FFI      ();
use Math::RiceMath::Cosmo::Measured ();
use Math::RiceMath::Cosmo::Sets     ();
use Math::RiceMath::Cosmo::Settings ();
our @EXPORT_OK;
my %with_settings = map { $_ => 1 } Math::RiceMath::Cosmo::Settings->with_names;
my @table         = (
    [ model                           => 'rm_cosmo_model',                           [] ],
    [ omega_matter                    => 'rm_cosmo_omega_matter',                    ['z'] ],
    [ omega_dark_energy               => 'rm_cosmo_omega_dark_energy',               ['z'] ],
    [ omega_photon                    => 'rm_cosmo_omega_photon',                    ['z'] ],
    [ omega_neutrino                  => 'rm_cosmo_omega_neutrino',                  ['z'] ],
    [ omega_curvature                 => 'rm_cosmo_omega_curvature',                 ['z'] ],
    [ critical_density                => 'rm_cosmo_critical_density',                ['z'] ],
    [ dark_energy_density_scale       => 'rm_cosmo_dark_energy_density_scale',       ['z'] ],
    [ dark_energy_w                   => 'rm_cosmo_dark_energy_w',                   ['z'] ],
    [ growth_factor                   => 'rm_cosmo_growth_factor',                   ['z'] ],
    [ growth_rate                     => 'rm_cosmo_growth_rate',                     ['z'] ],
    [ comoving_distance               => 'rm_cosmo_comoving_distance',               ['z'] ],
    [ luminosity_distance             => 'rm_cosmo_luminosity_distance',             ['z'] ],
    [ angular_diameter_distance       => 'rm_cosmo_angular_diameter_distance',       ['z'] ],
    [ e_function                      => 'rm_cosmo_e_function',                      ['z'] ],
    [ inv_e_function                  => 'rm_cosmo_inv_e_function',                  ['z'] ],
    [ hubble_parameter                => 'rm_cosmo_hubble_parameter',                ['z'] ],
    [ redshift_at_comoving_distance   => 'rm_cosmo_redshift_at_comoving_distance',   ['value'] ],
    [ redshift_at_luminosity_distance => 'rm_cosmo_redshift_at_luminosity_distance', ['value'] ],
    [ redshift_at_distance_modulus    => 'rm_cosmo_redshift_at_distance_modulus',    ['value'] ],
    [ distance_modulus                => 'rm_cosmo_distance_modulus',                ['z'] ],
    [ proper_kpc_per_arcmin           => 'rm_cosmo_proper_kpc_per_arcmin',           ['z'] ],
    [ comoving_kpc_per_arcmin         => 'rm_cosmo_comoving_kpc_per_arcmin',         ['z'] ],
    [ hubble_time                     => 'rm_cosmo_hubble_time',                     [] ],
    [ lookback_time                   => 'rm_cosmo_lookback_time',                   ['z'] ],
    [ age                             => 'rm_cosmo_age',                             ['z'] ],
    [ redshift_at_lookback_time       => 'rm_cosmo_redshift_at_lookback_time',       ['value'] ],
    [ redshift_at_age                 => 'rm_cosmo_redshift_at_age',                 ['value'] ],
    [ hubble_distance                 => 'rm_cosmo_hubble_distance',                 [] ],
    [ transverse_comoving_distance    => 'rm_cosmo_transverse_comoving_distance',    ['z'] ],
    [ comoving_distance_between       => 'rm_cosmo_comoving_distance_between', [ 'z1', 'z2' ] ],
    [   angular_diameter_distance_between => 'rm_cosmo_angular_diameter_distance_between',
        [ 'z1', 'z2' ]
    ],
    [ particle_horizon             => 'rm_cosmo_particle_horizon',             ['z'] ],
    [ sound_horizon                => 'rm_cosmo_sound_horizon',                [ 'ob0', 'z' ] ],
    [ comoving_volume              => 'rm_cosmo_comoving_volume',              ['z'] ],
    [ comoving_volume_between      => 'rm_cosmo_comoving_volume_between',      [ 'z1', 'z2' ] ],
    [ differential_comoving_volume => 'rm_cosmo_differential_comoving_volume', ['z'] ],
    [   power_spectrum_eh98 => 'rm_cosmo_power_spectrum_eh98',
        [ 'k', 'z', 'n_s', 'amplitude', 'omega_b', 't_cmb' ]
    ],
    [   sigma8_from_amplitude => 'rm_cosmo_sigma8_from_amplitude',
        [ 'n_s', 'amplitude', 'omega_b', 't_cmb' ]
    ],
    [   amplitude_from_sigma8 => 'rm_cosmo_amplitude_from_sigma8',
        [ 'n_s', 'sigma8', 'omega_b', 't_cmb' ]
    ],
    [ transfer_eh98 => 'rm_cosmo_transfer_eh98', [ 'k', 'omega_m', 'omega_b', 'h', 't_cmb' ], 1 ],
    [   transfer_eh98_nowiggle => 'rm_cosmo_transfer_eh98_nowiggle',
        [ 'k', 'omega_m', 'omega_b', 'h', 't_cmb' ], 1
    ],
    [   recombination_redshift_hs96 => 'rm_cosmo_recombination_redshift_hs96',
        [ 'baryon_h2', 'matter_h2' ], 1
    ],
    [ drag_redshift_eh98      => 'rm_cosmo_drag_redshift_eh98', [ 'baryon_h2', 'matter_h2' ], 1 ],
    [ proper_kpc_per_arcsec   => 'rm_cosmo_proper_kpc_per_arcsec',   ['z'] ],
    [ lookback_time_between   => 'rm_cosmo_lookback_time_between',   [ 'z1', 'z2' ] ],
    [ survey_comoving_volume  => 'rm_cosmo_survey_comoving_volume',  [ 'z1', 'z2', 'area_deg2' ] ],
    [ virial_overdensity_bn98 => 'rm_cosmo_virial_overdensity_bn98', ['z'] ],
    [ halo_radius_kpc         => 'rm_cosmo_halo_radius_kpc', [ 'z', 'mass_msun',  'overdensity' ] ],
    [ halo_mass_msun          => 'rm_cosmo_halo_mass_msun',  [ 'z', 'radius_kpc', 'overdensity' ] ],
    [   nfw_density_msun_kpc3 => 'rm_cosmo_nfw_density_msun_kpc3',
        [ 'mass_msun', 'radius_kpc', 'concentration', 'r_kpc' ], 1
    ],
    [   nfw_enclosed_mass_msun => 'rm_cosmo_nfw_enclosed_mass_msun',
        [ 'mass_msun', 'radius_kpc', 'concentration', 'r_kpc' ], 1
    ],
    [   nfw_circular_velocity_km_s => 'rm_cosmo_nfw_circular_velocity_km_s',
        [ 'mass_msun', 'radius_kpc', 'concentration', 'r_kpc' ], 1
    ],
    [   nfw_potential_km2_s2 => 'rm_cosmo_nfw_potential_km2_s2',
        [ 'mass_msun', 'radius_kpc', 'concentration', 'r_kpc' ], 1
    ],
    [   nfw_convert_concentration => 'rm_cosmo_nfw_convert_concentration',
        [ 'concentration', 'overdensity_from', 'overdensity_to' ], 1
    ],
);

for my $row (@table) {
    my ( $name, $c_name, $args, $plain ) = @{$row};
    for my $single ( 0, 1 ) {
        my $suffix = $single ? '_f32' : q{};
        my $public = $name . $suffix;
        my $call;
        my $first = $plain ? 0 : 1;
        my $info  = {
            name   => $public,
            c_name => $c_name,
            args   => $args,
            single => $single,
            plain  => $plain
        };
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public table.
        my $uses_settings = $with_settings{$name} && !$single;
        *{$public} = sub {

            # With settings => $s the model is in the settings: give the numbers only.
            if (   $uses_settings
                && @_ >= 2
                && !ref $_[-2]
                && defined $_[-2]
                && $_[-2] eq 'settings' )
            {
                my $settings = $_[-1];
                return $settings->call( $name, @_[ 0 .. $#_ - 2 ] );
            }

            # A reference argument or a reference model field starts the measured path.
            for my $x ( @_[ $first .. $#_ ] ) {
                return Math::RiceMath::Cosmo::Measured::call( $info, @_ ) if ref $x;
            }
            if ( !$plain && ref $_[0] eq 'HASH' ) {
                for my $x ( values %{ $_[0] } ) {
                    return Math::RiceMath::Cosmo::Measured::call( $info, @_ ) if ref $x;
                }
            }
            $call //= Math::RiceMath::Cosmo::FFI::binding( $c_name . $suffix, $args, $single,
                $plain );
            return $call->(@_);
        };
        push @EXPORT_OK, $public;
    }
}

push @EXPORT_OK, Math::RiceMath::Cosmo::Sets::install(__PACKAGE__);

1;

__END__
=head1 NAME

Math::RiceMath::Cosmo - Distances, times, volumes and densities of an expanding universe, from a verified Rust core

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Cosmo qw(luminosity_distance age);

    my $c = { h0 => 70, om0 => 0.3 };
    printf "luminosity distance at z 1: %.6f Mpc\n", luminosity_distance( $c, 1 );
    printf "age at z 1: %.6f Gyr\n",                 age( $c, 1 );

This prints:

    luminosity distance at z 1: 6607.657612 Mpc
    age at z 1: 5.751647 Gyr

=head1 DESCRIPTION

This module does the maths of the expanding universe.
You give it a model of the universe and the redshift of a far object.
It tells you how far away the object is, how old its light is and how big it looks.
The module has no formulas of its own.
It calls the verified Rust core through the C<ricemath-cosmo-capi> C shared library.
The call uses L<FFI::Platypus>.
Prebuilt binaries are at L<https://github.com/ricemath/ricemath-cosmo/releases>.
You can also set C<RICEMATH_COSMO_LIB> to the path of the library file.

Every function takes a model C<$c> as its first argument.
C<$c> is a hash reference.
Omitted fields are zero.
The C library checks the model on each call.

C<h0>:

Hubble constant in km/s/Mpc. It must be finite and positive.

C<om0>:

Matter density fraction today. It must be finite and not negative.

C<ode0>:

Dark energy density fraction today for a curved model.
It must be finite and not negative.
Flat models derive it as C<1 - om0 - or0>.
For a flat model, C<om0 + or0> must be at most 1.

C<t_cmb0>:

CMB temperature in K. It must be finite and not negative.
Zero means no photons.

C<n_eff>:

Effective massless neutrino count. It must be finite and not negative.

C<kind>:

0 for flat, 1 for curved.

C<dark_energy>:

0 for Lambda, 1 for constant w, 2 for w0wa.

C<w0>:

Constant w for code 1, or w0 for code 2.
It must be finite when the selected model uses it.

C<wa>:

Change in equation of state for code 2.
It must be finite when the selected model uses it.

For example, C<< { h0 => 70, om0 => 0.3 } >> is a flat Lambda model without radiation.

Units: distances are in Mpc.
The Hubble parameter is in km/s/Mpc.
Densities are in kg/m^3.
Times are in Gyr.
Volumes are in Mpc^3.
Angular scales are in kpc/arcmin.
The distance modulus is in magnitudes.
Other results have no unit.
Each function has a C<_f32> twin for single precision.

=head1 INSTALLATION

Install the prebuilt C<ricemath-cosmo-capi> shared library first.
Download it from L<https://github.com/ricemath/ricemath-cosmo/releases>.
Or set C<RICEMATH_COSMO_LIB> to the absolute path of the library file.
Then install the module:

    cpanm Math::RiceMath::Cosmo

The module needs Perl 5.20 or newer and C<FFI::Platypus> 2.00 or newer.

=head1 EXPORTS

The module exports nothing by default.
Import the functions that you need.
Every public function and its C<_f32> twin is in C<@EXPORT_OK>.

    use Math::RiceMath::Cosmo qw(age luminosity_distance);

=head1 FUNCTIONS

All functions can throw L<Math::RiceMath::Cosmo::Error::LibraryNotFound|/ERRORS>
when the native library is missing.
Invalid model fields throw C<Math::RiceMath::Cosmo::Error::InvalidInput>.
The per-function errors below describe additional failures.
Inverse functions search only through redshift C<1e12>.
A valid target must also be in the range reached by the selected model.

The examples in this section use C<< my $c = { h0 => 70, om0 => 0.3 }; >>.

=head2 age

Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

Call form: C<< age($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The age in Gyr.

C<< age_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", age( $c, 1 );

Output:

    5.751647

Method: It integrates the time step of the expansion from redshift C<< z >> to the earliest time.

=head2 age_f32

Single-precision twin of L</age>. It takes the same arguments as C<< age >>. It rounds inputs and result to single precision.

Call form: C<< age_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</age>.

Inputs, limits and return units: see L</age>.

Example:

    printf "%.6f\n", age_f32( $c, 1 );

=head2 angular_diameter_distance

Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

Call form: C<< angular_diameter_distance($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The angular diameter distance in Mpc.

C<< angular_diameter_distance_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", angular_diameter_distance( $c, 1 );

Output:

    1651.914403

Method: It divides the transverse comoving distance by one plus C<< z >>.

=head2 angular_diameter_distance_f32

Single-precision twin of L</angular_diameter_distance>. It takes the same arguments as C<< angular_diameter_distance >>. It rounds inputs and result to single precision.

Call form: C<< angular_diameter_distance_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</angular_diameter_distance>.

Inputs, limits and return units: see L</angular_diameter_distance>.

Example:

    printf "%.6f\n", angular_diameter_distance_f32( $c, 1 );

=head2 angular_diameter_distance_between

Tells you the distance that links size and angle for an object at C<< z2 >> seen from an observer at C<< z1 >>. Use it for gravitational lenses.

Call form: C<< angular_diameter_distance_between($c, $z1, $z2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z1 >>. Type: number. Unit: none. Meaning: the first redshift. Limits: finite, at least 0.

C<< $z2 >>. Type: number. Unit: none. Meaning: the second redshift. Limits: finite, at least C<< $z1 >>.

Returns: The angular diameter distance in Mpc.

C<< angular_diameter_distance_between_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z1 >> or C<< z2 >> is not finite or is below 0, or C<< z2 >> is below C<< z1 >>. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", angular_diameter_distance_between( $c, 1, 2 );

Output:

    625.344423

Method: It bends the comoving distance between the two redshifts by the curvature and divides by one plus C<< z2 >>.

=head2 angular_diameter_distance_between_f32

Single-precision twin of L</angular_diameter_distance_between>. It takes the same arguments as C<< angular_diameter_distance_between >>. It rounds inputs and result to single precision.

Call form: C<< angular_diameter_distance_between_f32($c, $z1, $z2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</angular_diameter_distance_between>.

Inputs, limits and return units: see L</angular_diameter_distance_between>.

Example:

    printf "%.6f\n", angular_diameter_distance_between_f32( $c, 1, 2 );

=head2 comoving_distance

Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

Call form: C<< comoving_distance($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The comoving distance in Mpc.

C<< comoving_distance_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", comoving_distance( $c, 1 );

Output:

    3303.828806

Method: It integrates the inverse expansion ratio from redshift 0 to C<< z >> with a fixed Gauss rule.

=head2 comoving_distance_f32

Single-precision twin of L</comoving_distance>. It takes the same arguments as C<< comoving_distance >>. It rounds inputs and result to single precision.

Call form: C<< comoving_distance_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</comoving_distance>.

Inputs, limits and return units: see L</comoving_distance>.

Example:

    printf "%.6f\n", comoving_distance_f32( $c, 1 );

=head2 comoving_distance_between

Tells you how far apart two objects are along the line of sight, when you know both redshifts.

Call form: C<< comoving_distance_between($c, $z1, $z2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z1 >>. Type: number. Unit: none. Meaning: the first redshift. Limits: finite, at least 0.

C<< $z2 >>. Type: number. Unit: none. Meaning: the second redshift. Limits: finite, at least C<< $z1 >>.

Returns: The comoving distance between the two redshifts in Mpc.

C<< comoving_distance_between_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z1 >> or C<< z2 >> is not finite or is below 0, or C<< z2 >> is below C<< z1 >>. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", comoving_distance_between( $c, 1, 2 );

Output:

    1876.033269

Method: It integrates the inverse expansion ratio from C<< z1 >> to C<< z2 >>.

=head2 comoving_distance_between_f32

Single-precision twin of L</comoving_distance_between>. It takes the same arguments as C<< comoving_distance_between >>. It rounds inputs and result to single precision.

Call form: C<< comoving_distance_between_f32($c, $z1, $z2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</comoving_distance_between>.

Inputs, limits and return units: see L</comoving_distance_between>.

Example:

    printf "%.6f\n", comoving_distance_between_f32( $c, 1, 2 );

=head2 comoving_kpc_per_arcmin

Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

Call form: C<< comoving_kpc_per_arcmin($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: A length in comoving kpc for each arcminute.

C<< comoving_kpc_per_arcmin_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", comoving_kpc_per_arcmin( $c, 1 );

Output:

    961.044843

Method: It multiplies the transverse comoving distance by the angle of one arcminute.

=head2 comoving_kpc_per_arcmin_f32

Single-precision twin of L</comoving_kpc_per_arcmin>. It takes the same arguments as C<< comoving_kpc_per_arcmin >>. It rounds inputs and result to single precision.

Call form: C<< comoving_kpc_per_arcmin_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</comoving_kpc_per_arcmin>.

Inputs, limits and return units: see L</comoving_kpc_per_arcmin>.

Example:

    printf "%.6f\n", comoving_kpc_per_arcmin_f32( $c, 1 );

=head2 comoving_volume

Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

Call form: C<< comoving_volume($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The comoving volume in Mpc^3.

C<< comoving_volume_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", comoving_volume( $c, 1 );

Output:

    151057125320.619354

Method: It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

=head2 comoving_volume_f32

Single-precision twin of L</comoving_volume>. It takes the same arguments as C<< comoving_volume >>. It rounds inputs and result to single precision.

Call form: C<< comoving_volume_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</comoving_volume>.

Inputs, limits and return units: see L</comoving_volume>.

Example:

    printf "%.6f\n", comoving_volume_f32( $c, 1 );

=head2 comoving_volume_between

Tells you the volume of the shell of space between two redshifts, over the whole sky. Use it to count how many objects a survey can find.

Call form: C<< comoving_volume_between($c, $z1, $z2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z1 >>. Type: number. Unit: none. Meaning: the first redshift. Limits: finite, at least 0.

C<< $z2 >>. Type: number. Unit: none. Meaning: the second redshift. Limits: finite, at least C<< $z1 >>.

Returns: The comoving volume of the shell in Mpc^3.

C<< comoving_volume_between_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is not finite or is below 0. Give finite values in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the model has no finite value here. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", comoving_volume_between( $c, 1, 2 );

Output:

    431103993782.548645

Method: It takes the difference of the two whole-sky comoving volumes.

=head2 comoving_volume_between_f32

Single-precision twin of L</comoving_volume_between>. It takes the same arguments as C<< comoving_volume_between >>. It rounds inputs and result to single precision.

Call form: C<< comoving_volume_between_f32($c, $z1, $z2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</comoving_volume_between>.

Inputs, limits and return units: see L</comoving_volume_between>.

Example:

    printf "%.6f\n", comoving_volume_between_f32( $c, 1, 2 );

=head2 critical_density

Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

Call form: C<< critical_density($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The critical density in kg/m^3.

C<< critical_density_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

Example:

    printf "%.6f\n", critical_density( $c, 1 );

Output:

    0.000000

Method: It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

=head2 critical_density_f32

Single-precision twin of L</critical_density>. It takes the same arguments as C<< critical_density >>. It rounds inputs and result to single precision.

Call form: C<< critical_density_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</critical_density>.

Inputs, limits and return units: see L</critical_density>.

Example:

    printf "%.6f\n", critical_density_f32( $c, 1 );

=head2 dark_energy_density_scale

Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

Call form: C<< dark_energy_density_scale($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.

C<< dark_energy_density_scale_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the result does not fit in the number type. Change the redshift or the model.

Example:

    printf "%.6f\n", dark_energy_density_scale( $c, 1 );

Output:

    1.000000

Method: It uses the closed formula of the dark energy model of C<< c >>.

=head2 dark_energy_density_scale_f32

Single-precision twin of L</dark_energy_density_scale>. It takes the same arguments as C<< dark_energy_density_scale >>. It rounds inputs and result to single precision.

Call form: C<< dark_energy_density_scale_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</dark_energy_density_scale>.

Inputs, limits and return units: see L</dark_energy_density_scale>.

Example:

    printf "%.6f\n", dark_energy_density_scale_f32( $c, 1 );

=head2 dark_energy_w

Tells you the pressure ratio of dark energy at a redshift. This ratio is called C<< w >>. Use it to see how a dark energy model changes with time.

Call form: C<< dark_energy_w($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The value of C<< w >>, with no unit. It is -1 for a cosmological constant.

C<< dark_energy_w_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

Example:

    printf "%.6f\n", dark_energy_w( $c, 1 );

Output:

    -1.000000

Method: It evaluates the C<< w >> rule of the dark energy model of C<< c >>.

=head2 dark_energy_w_f32

Single-precision twin of L</dark_energy_w>. It takes the same arguments as C<< dark_energy_w >>. It rounds inputs and result to single precision.

Call form: C<< dark_energy_w_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</dark_energy_w>.

Inputs, limits and return units: see L</dark_energy_w>.

Example:

    printf "%.6f\n", dark_energy_w_f32( $c, 1 );

=head2 differential_comoving_volume

Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

Call form: C<< differential_comoving_volume($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).

C<< differential_comoving_volume_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", differential_comoving_volume( $c, 1 );

Output:

    26550755712.253189

Method: It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

=head2 differential_comoving_volume_f32

Single-precision twin of L</differential_comoving_volume>. It takes the same arguments as C<< differential_comoving_volume >>. It rounds inputs and result to single precision.

Call form: C<< differential_comoving_volume_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</differential_comoving_volume>.

Inputs, limits and return units: see L</differential_comoving_volume>.

Example:

    printf "%.6f\n", differential_comoving_volume_f32( $c, 1 );

=head2 distance_modulus

Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

Call form: C<< distance_modulus($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite and above 0 for a defined modulus.

Returns: The distance modulus in magnitudes.

C<< distance_modulus_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the luminosity distance is 0, which happens at C<< z >> = 0. Or C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", distance_modulus( $c, 1 );

Output:

    44.100238

Method: It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

=head2 distance_modulus_f32

Single-precision twin of L</distance_modulus>. It takes the same arguments as C<< distance_modulus >>. It rounds inputs and result to single precision.

Call form: C<< distance_modulus_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</distance_modulus>.

Inputs, limits and return units: see L</distance_modulus>.

Example:

    printf "%.6f\n", distance_modulus_f32( $c, 1 );

=head2 e_function

Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

Call form: C<< e_function($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: A number with no unit. It is 1 at redshift 0.

C<< e_function_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

Example:

    printf "%.6f\n", e_function( $c, 1 );

Output:

    1.760682

Method: It adds the matter, radiation, curvature and dark energy terms and takes the square root.

=head2 e_function_f32

Single-precision twin of L</e_function>. It takes the same arguments as C<< e_function >>. It rounds inputs and result to single precision.

Call form: C<< e_function_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</e_function>.

Inputs, limits and return units: see L</e_function>.

Example:

    printf "%.6f\n", e_function_f32( $c, 1 );

=head2 growth_factor

Tells you how much matter clumps at a redshift, compared with now. Use it to follow the growth of galaxies and clusters.

Call form: C<< growth_factor($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

The model must use Lambda, have no radiation and have positive matter density.

Returns: A number with no unit. It is 1 at redshift 0.

C<< growth_factor_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is not finite or is below 0, or the model does not meet the growth limits. Give finite values in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the model has no finite value here. Change the redshift or the model.

C<Math::RiceMath::Cosmo::Error::NoConvergence>: the integral does not reach its stop rule.

Example:

    printf "%.6f\n", growth_factor( $c, 1 );

Output:

    0.611806

Method: It solves the growth equation of matter for a Lambda model.

=head2 growth_factor_f32

Single-precision twin of L</growth_factor>. It takes the same arguments as C<< growth_factor >>. It rounds inputs and result to single precision.

Call form: C<< growth_factor_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</growth_factor>.

Inputs, limits and return units: see L</growth_factor>.

Example:

    printf "%.6f\n", growth_factor_f32( $c, 1 );

=head2 growth_rate

Tells you how fast matter clumps at a redshift. Use it to compare a model with the motion of galaxies.

Call form: C<< growth_rate($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

The model must use Lambda, have no radiation and have positive matter density.

Returns: A number with no unit: the logarithmic growth rate.

C<< growth_rate_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is not finite or is below 0, or the model does not meet the growth limits. Give finite values in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the model has no finite value here. Change the redshift or the model.

C<Math::RiceMath::Cosmo::Error::NoConvergence>: the integral does not reach its stop rule.

Example:

    printf "%.6f\n", growth_rate( $c, 1 );

Output:

    0.869285

Method: It takes the logarithmic slope of the growth factor.

=head2 growth_rate_f32

Single-precision twin of L</growth_rate>. It takes the same arguments as C<< growth_rate >>. It rounds inputs and result to single precision.

Call form: C<< growth_rate_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</growth_rate>.

Inputs, limits and return units: see L</growth_rate>.

Example:

    printf "%.6f\n", growth_rate_f32( $c, 1 );

=head2 hubble_distance

Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

Call form: C<< hubble_distance($c) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

Returns: The Hubble distance in Mpc.

C<< hubble_distance_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors: None. This function does not fail.

Example:

    printf "%.6f\n", hubble_distance( $c );

Output:

    4282.749400

Method: It divides the speed of light by the Hubble constant.

=head2 hubble_distance_f32

Single-precision twin of L</hubble_distance>. It takes the same arguments as C<< hubble_distance >>. It rounds inputs and result to single precision.

Call form: C<< hubble_distance_f32($c) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</hubble_distance>.

Inputs, limits and return units: see L</hubble_distance>.

Example:

    printf "%.6f\n", hubble_distance_f32( $c );

=head2 hubble_parameter

Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

Call form: C<< hubble_parameter($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The Hubble parameter in km/s/Mpc.

C<< hubble_parameter_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

Example:

    printf "%.6f\n", hubble_parameter( $c, 1 );

Output:

    123.247718

Method: It multiplies the Hubble constant of the model by C<< e_function >>.

=head2 hubble_parameter_f32

Single-precision twin of L</hubble_parameter>. It takes the same arguments as C<< hubble_parameter >>. It rounds inputs and result to single precision.

Call form: C<< hubble_parameter_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</hubble_parameter>.

Inputs, limits and return units: see L</hubble_parameter>.

Example:

    printf "%.6f\n", hubble_parameter_f32( $c, 1 );

=head2 hubble_time

Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

Call form: C<< hubble_time($c) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

Returns: The Hubble time in Gyr (one Gyr is one billion years).

C<< hubble_time_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors: None. This function does not fail.

Example:

    printf "%.6f\n", hubble_time( $c );

Output:

    13.968460

Method: It divides a fixed constant by the Hubble constant.

=head2 hubble_time_f32

Single-precision twin of L</hubble_time>. It takes the same arguments as C<< hubble_time >>. It rounds inputs and result to single precision.

Call form: C<< hubble_time_f32($c) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</hubble_time>.

Inputs, limits and return units: see L</hubble_time>.

Example:

    printf "%.6f\n", hubble_time_f32( $c );

=head2 inv_e_function

Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

Call form: C<< inv_e_function($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: A number with no unit. It is 1 at redshift 0 and falls with C<< z >>.

C<< inv_e_function_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

Example:

    printf "%.6f\n", inv_e_function( $c, 1 );

Output:

    0.567962

Method: It computes one divided by C<< e_function >>.

=head2 inv_e_function_f32

Single-precision twin of L</inv_e_function>. It takes the same arguments as C<< inv_e_function >>. It rounds inputs and result to single precision.

Call form: C<< inv_e_function_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</inv_e_function>.

Inputs, limits and return units: see L</inv_e_function>.

Example:

    printf "%.6f\n", inv_e_function_f32( $c, 1 );

=head2 lookback_time

Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

Call form: C<< lookback_time($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The lookback time in Gyr.

C<< lookback_time_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", lookback_time( $c, 1 );

Output:

    7.715337

Method: It integrates the time step of the expansion from redshift 0 to C<< z >>.

=head2 lookback_time_f32

Single-precision twin of L</lookback_time>. It takes the same arguments as C<< lookback_time >>. It rounds inputs and result to single precision.

Call form: C<< lookback_time_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</lookback_time>.

Inputs, limits and return units: see L</lookback_time>.

Example:

    printf "%.6f\n", lookback_time_f32( $c, 1 );

=head2 luminosity_distance

Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

Call form: C<< luminosity_distance($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The luminosity distance in Mpc.

C<< luminosity_distance_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", luminosity_distance( $c, 1 );

Output:

    6607.657612

Method: It multiplies the transverse comoving distance by one plus C<< z >>.

=head2 luminosity_distance_f32

Single-precision twin of L</luminosity_distance>. It takes the same arguments as C<< luminosity_distance >>. It rounds inputs and result to single precision.

Call form: C<< luminosity_distance_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</luminosity_distance>.

Inputs, limits and return units: see L</luminosity_distance>.

Example:

    printf "%.6f\n", luminosity_distance_f32( $c, 1 );

=head2 model

Gives you the checked numbers of a model: the shares of matter, dark energy, light, neutrinos and curvature today. Use it to see what the library made from your settings.

Call form: C<< model($c) >>, from C<< Math::RiceMath::Cosmo >>. It returns a hash reference.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

Returns: A hash reference with the keys C<< h0 >>, C<< om0 >>, C<< ode0 >>, C<< ogamma0 >>, C<< onu0 >>, C<< or0 >>, C<< ok0 >> and C<< flat >>. C<< h0 >> is in km/s/Mpc. The other shares have no unit. C<< flat >> is 1 for a flat model and 0 for a curved model.

C<< model_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: a field of C<< $c >> is outside its range. Read C<< field >> and correct that field.

Example:

    my $m = model($c);
    printf "%.1f %.1f %.1f %d\n", $m->{h0}, $m->{om0}, $m->{ode0}, $m->{flat};

Output:

    70.0 0.3 0.7 1

Method: It asks the C library to check the model and to give back its numbers.

=head2 model_f32

Single-precision twin of L</model>. It takes the same arguments as C<< model >>. It rounds inputs and result to single precision.

Call form: C<< model_f32($c) >>, from C<< Math::RiceMath::Cosmo >>. It returns a hash reference.

Errors: The same as for L</model>.

Inputs, limits and return units: see L</model>.

Example:

    my $m = model_f32($c);
    printf "%.1f %.1f %.1f %d\n", $m->{h0}, $m->{om0}, $m->{ode0}, $m->{flat};

=head2 omega_curvature

Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

Call form: C<< omega_curvature($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.

C<< omega_curvature_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the total density is not above 0 at this C<< z >>. Change the redshift or the model.

Example:

    printf "%.6f\n", omega_curvature( $c, 1 );

Output:

    0.000000

Method: It scales the curvature term to this redshift and divides by the total.

=head2 omega_curvature_f32

Single-precision twin of L</omega_curvature>. It takes the same arguments as C<< omega_curvature >>. It rounds inputs and result to single precision.

Call form: C<< omega_curvature_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</omega_curvature>.

Inputs, limits and return units: see L</omega_curvature>.

Example:

    printf "%.6f\n", omega_curvature_f32( $c, 1 );

=head2 omega_dark_energy

Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

Call form: C<< omega_dark_energy($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: A fraction with no unit.

C<< omega_dark_energy_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the total density is not above 0 at this C<< z >>. Change the redshift or the model.

Example:

    printf "%.6f\n", omega_dark_energy( $c, 1 );

Output:

    0.225806

Method: It scales the dark energy density to this redshift and divides by the total.

=head2 omega_dark_energy_f32

Single-precision twin of L</omega_dark_energy>. It takes the same arguments as C<< omega_dark_energy >>. It rounds inputs and result to single precision.

Call form: C<< omega_dark_energy_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</omega_dark_energy>.

Inputs, limits and return units: see L</omega_dark_energy>.

Example:

    printf "%.6f\n", omega_dark_energy_f32( $c, 1 );

=head2 omega_matter

Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

Call form: C<< omega_matter($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: A fraction with no unit.

C<< omega_matter_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the total density is not above 0 at this C<< z >>. Change the redshift or the model.

Example:

    printf "%.6f\n", omega_matter( $c, 1 );

Output:

    0.774194

Method: It scales the matter density of today to this redshift and divides by the total.

=head2 omega_matter_f32

Single-precision twin of L</omega_matter>. It takes the same arguments as C<< omega_matter >>. It rounds inputs and result to single precision.

Call form: C<< omega_matter_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</omega_matter>.

Inputs, limits and return units: see L</omega_matter>.

Example:

    printf "%.6f\n", omega_matter_f32( $c, 1 );

=head2 omega_neutrino

Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

Call form: C<< omega_neutrino($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: A fraction with no unit. It is 0 for a model with no radiation.

C<< omega_neutrino_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the total density is not above 0 at this C<< z >>. Change the redshift or the model.

Example:

    printf "%.6f\n", omega_neutrino( $c, 1 );

Output:

    0.000000

Method: It scales the neutrino density to this redshift and divides by the total.

=head2 omega_neutrino_f32

Single-precision twin of L</omega_neutrino>. It takes the same arguments as C<< omega_neutrino >>. It rounds inputs and result to single precision.

Call form: C<< omega_neutrino_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</omega_neutrino>.

Inputs, limits and return units: see L</omega_neutrino>.

Example:

    printf "%.6f\n", omega_neutrino_f32( $c, 1 );

=head2 omega_photon

Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

Call form: C<< omega_photon($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: A fraction with no unit. It is 0 for a model with no radiation.

C<< omega_photon_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the total density is not above 0 at this C<< z >>. Change the redshift or the model.

Example:

    printf "%.6f\n", omega_photon( $c, 1 );

Output:

    0.000000

Method: It scales the photon density to this redshift and divides by the total.

=head2 omega_photon_f32

Single-precision twin of L</omega_photon>. It takes the same arguments as C<< omega_photon >>. It rounds inputs and result to single precision.

Call form: C<< omega_photon_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</omega_photon>.

Inputs, limits and return units: see L</omega_photon>.

Example:

    printf "%.6f\n", omega_photon_f32( $c, 1 );

=head2 particle_horizon

Tells you the farthest distance from which light could have reached us by a redshift. Use it to learn how large the visible universe was.

Call form: C<< particle_horizon($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The comoving particle horizon in Mpc.

C<< particle_horizon_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is not finite or is below 0. Give finite values in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the model has no finite value here. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", particle_horizon( $c, 1 );

Output:

    10850.982715

Method: It integrates the speed of light over the expansion history up to this redshift.

=head2 particle_horizon_f32

Single-precision twin of L</particle_horizon>. It takes the same arguments as C<< particle_horizon >>. It rounds inputs and result to single precision.

Call form: C<< particle_horizon_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</particle_horizon>.

Inputs, limits and return units: see L</particle_horizon>.

Example:

    printf "%.6f\n", particle_horizon_f32( $c, 1 );

=head2 proper_kpc_per_arcmin

Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

Call form: C<< proper_kpc_per_arcmin($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: A length in kpc for each arcminute, at the time of emission.

C<< proper_kpc_per_arcmin_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", proper_kpc_per_arcmin( $c, 1 );

Output:

    480.522422

Method: It multiplies the angular diameter distance by the angle of one arcminute.

=head2 proper_kpc_per_arcmin_f32

Single-precision twin of L</proper_kpc_per_arcmin>. It takes the same arguments as C<< proper_kpc_per_arcmin >>. It rounds inputs and result to single precision.

Call form: C<< proper_kpc_per_arcmin_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</proper_kpc_per_arcmin>.

Inputs, limits and return units: see L</proper_kpc_per_arcmin>.

Example:

    printf "%.6f\n", proper_kpc_per_arcmin_f32( $c, 1 );

=head2 redshift_at_age

Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

Call form: C<< redshift_at_age($c, $value) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $value >>. Type: number. Unit: Gyr. Meaning: the age of the universe to find. Limits: finite and above 0.

Returns: The redshift, no unit.

C<< redshift_at_age_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< value >> is not finite or is not above 0. Give a value in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the target is above the age at redshift 0, or below the age at the search limit. Choose a target inside the range of the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the search does not finish in 200 steps. Choose another target or another model.

Example:

    printf "%.6f\n", redshift_at_age( $c, 5 );

Output:

    1.211454

Method: It searches for the redshift with a bracket and bisection on C<< age >>.

=head2 redshift_at_age_f32

Single-precision twin of L</redshift_at_age>. It takes the same arguments as C<< redshift_at_age >>. It rounds inputs and result to single precision.

Call form: C<< redshift_at_age_f32($c, $value) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</redshift_at_age>.

Inputs, limits and return units: see L</redshift_at_age>.

Example:

    printf "%.6f\n", redshift_at_age_f32( $c, 5 );

=head2 redshift_at_comoving_distance

Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

Call form: C<< redshift_at_comoving_distance($c, $value) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $value >>. Type: number. Unit: Mpc. Meaning: the comoving distance to find. Limits: finite, at least 0.

Returns: The redshift, no unit.

C<< redshift_at_comoving_distance_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< value >> is not finite or is below 0. Give a value in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the search does not finish in 200 steps. Choose another target or another model.

Example:

    printf "%.6f\n", redshift_at_comoving_distance( $c, 3000 );

Output:

    0.879440

Method: It searches for the redshift with a bracket and bisection on C<< comoving_distance >>.

=head2 redshift_at_comoving_distance_f32

Single-precision twin of L</redshift_at_comoving_distance>. It takes the same arguments as C<< redshift_at_comoving_distance >>. It rounds inputs and result to single precision.

Call form: C<< redshift_at_comoving_distance_f32($c, $value) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</redshift_at_comoving_distance>.

Inputs, limits and return units: see L</redshift_at_comoving_distance>.

Example:

    printf "%.6f\n", redshift_at_comoving_distance_f32( $c, 3000 );

=head2 redshift_at_distance_modulus

Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

Call form: C<< redshift_at_distance_modulus($c, $value) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $value >>. Type: number. Unit: magnitudes. Meaning: the distance modulus to find. Limits: finite.

Returns: The redshift, no unit.

C<< redshift_at_distance_modulus_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< value >> is not finite. Give a value in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the search does not finish in 200 steps. Choose another target or another model.

Example:

    printf "%.6f\n", redshift_at_distance_modulus( $c, 44 );

Output:

    0.963339

Method: It turns the modulus into a luminosity distance and searches for the redshift.

=head2 redshift_at_distance_modulus_f32

Single-precision twin of L</redshift_at_distance_modulus>. It takes the same arguments as C<< redshift_at_distance_modulus >>. It rounds inputs and result to single precision.

Call form: C<< redshift_at_distance_modulus_f32($c, $value) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</redshift_at_distance_modulus>.

Inputs, limits and return units: see L</redshift_at_distance_modulus>.

Example:

    printf "%.6f\n", redshift_at_distance_modulus_f32( $c, 44 );

=head2 redshift_at_lookback_time

Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

Call form: C<< redshift_at_lookback_time($c, $value) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $value >>. Type: number. Unit: Gyr. Meaning: the lookback time to find. Limits: finite, at least 0.

Returns: The redshift, no unit.

C<< redshift_at_lookback_time_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< value >> is not finite or is below 0. Give a value in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the search does not finish in 200 steps. Choose another target or another model.

Example:

    printf "%.6f\n", redshift_at_lookback_time( $c, 5 );

Output:

    0.494310

Method: It searches for the redshift with a bracket and bisection on C<< lookback_time >>.

=head2 redshift_at_lookback_time_f32

Single-precision twin of L</redshift_at_lookback_time>. It takes the same arguments as C<< redshift_at_lookback_time >>. It rounds inputs and result to single precision.

Call form: C<< redshift_at_lookback_time_f32($c, $value) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</redshift_at_lookback_time>.

Inputs, limits and return units: see L</redshift_at_lookback_time>.

Example:

    printf "%.6f\n", redshift_at_lookback_time_f32( $c, 5 );

=head2 redshift_at_luminosity_distance

Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

Call form: C<< redshift_at_luminosity_distance($c, $value) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $value >>. Type: number. Unit: Mpc. Meaning: the luminosity distance to find. Limits: finite, at least 0.

Returns: The redshift, no unit.

C<< redshift_at_luminosity_distance_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< value >> is not finite or is below 0. Give a value in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the search does not finish in 200 steps. Choose another target or another model.

Example:

    printf "%.6f\n", redshift_at_luminosity_distance( $c, 6000 );

Output:

    0.924888

Method: It searches for the redshift with a bracket and bisection on C<< luminosity_distance >>.

=head2 redshift_at_luminosity_distance_f32

Single-precision twin of L</redshift_at_luminosity_distance>. It takes the same arguments as C<< redshift_at_luminosity_distance >>. It rounds inputs and result to single precision.

Call form: C<< redshift_at_luminosity_distance_f32($c, $value) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</redshift_at_luminosity_distance>.

Inputs, limits and return units: see L</redshift_at_luminosity_distance>.

Example:

    printf "%.6f\n", redshift_at_luminosity_distance_f32( $c, 6000 );

=head2 sound_horizon

Tells you how far a sound wave in the early universe could travel by a redshift. Use it as a ruler in the pattern of galaxies.

Call form: C<< sound_horizon($c, $ob0, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $ob0 >>. Type: number. Unit: none. Meaning: the baryon share of the density. Limits: finite, above 0 and at most C<< $c->{om0} >>.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The comoving sound horizon in Mpc.

C<< sound_horizon_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is outside its limits.
C<< $ob0 >> must be above 0 and at most C<< $c->{om0} >>.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: the model has no finite value here.
The model must have photons (C<< t_cmb0 >> above 0).

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    my $r = { h0 => 70, om0 => 0.3, t_cmb0 => 2.725, n_eff => 3.046 };
    printf "%.6f Mpc\n", sound_horizon( $r, 0.045, 1100 );

Output:

    142.647190 Mpc

Method: It integrates the speed of sound in the matter and light mix over the expansion history.

=head2 sound_horizon_f32

Single-precision twin of L</sound_horizon>. It takes the same arguments as C<< sound_horizon >>. It rounds inputs and result to single precision.

Call form: C<< sound_horizon_f32($c, $ob0, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</sound_horizon>.

Inputs, limits and return units: see L</sound_horizon>.

Example:

    my $r = { h0 => 70, om0 => 0.3, t_cmb0 => 2.725, n_eff => 3.046 };
    printf "%.6f Mpc\n", sound_horizon_f32( $r, 0.045, 1100 );

=head2 power_spectrum_eh98

Tells you how much matter clumps at one scale and redshift, from the Eisenstein-Hu fit.

Call form: C<< power_spectrum_eh98($c, $k, $z, $n_s, $amplitude, $omega_b, $t_cmb) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $k >>. Type: number. Unit: h/Mpc. Meaning: the wave number. Limits: finite, above 0.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

C<< $n_s >>. Type: number. Unit: none. Meaning: the spectral index. Limits: finite.

C<< $amplitude >>. Type: number. Unit: (Mpc/h)^(3+n_s). Meaning: the power amplitude. Limits: finite, above 0.

C<< $omega_b >>. Type: number. Unit: none. Meaning: the baryon share of the density. Limits: finite, at least 0.

C<< $t_cmb >>. Type: number. Unit: K. Meaning: the temperature of the light background. Limits: finite, above 0.

Returns: The linear matter power in (Mpc/h)^3.

C<< power_spectrum_eh98_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is outside its limits.

Example:

    my $c = { h0 => 70, om0 => 0.3 };
    printf "%.12g\n", power_spectrum_eh98( $c, 0.1, 0, 0.96, 25000, 0.05, 2.725 );

Output:

    45.3764021343

Method: It scales the transfer function and the growth factor by the primordial power law.

=head2 power_spectrum_eh98_f32

Single-precision twin of L</power_spectrum_eh98>. It takes the same arguments as C<< power_spectrum_eh98 >>. It rounds inputs and result to single precision.

Call form: C<< power_spectrum_eh98_f32($c, $k, $z, $n_s, $amplitude, $omega_b, $t_cmb) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</power_spectrum_eh98>.

Inputs, limits and return units: see L</power_spectrum_eh98>.

Example:

    my $c = { h0 => 70, om0 => 0.3 };
    printf "%.12g\n", power_spectrum_eh98_f32( $c, 0.1, 0, 0.96, 25000, 0.05, 2.725 );

=head2 sigma8_from_amplitude

Tells you the size of the matter clumps in 8 Mpc/h spheres for a given power amplitude.

Call form: C<< sigma8_from_amplitude($c, $n_s, $amplitude, $omega_b, $t_cmb) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $n_s >>. Type: number. Unit: none. Meaning: the spectral index. Limits: finite.

C<< $amplitude >>. Type: number. Unit: (Mpc/h)^(3+n_s). Meaning: the power amplitude. Limits: finite, above 0.

C<< $omega_b >>. Type: number. Unit: none. Meaning: the baryon share of the density. Limits: finite, at least 0.

C<< $t_cmb >>. Type: number. Unit: K. Meaning: the temperature of the light background. Limits: finite, above 0.

Returns: The dimensionless rms mass variance at redshift 0.

C<< sigma8_from_amplitude_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is outside its limits.

Example:

    my $c = { h0 => 70, om0 => 0.3 };
    printf "%.12g\n", sigma8_from_amplitude( $c, 0.96, 25000, 0.05, 2.725 );

Output:

    0.0730170605086

Method: It integrates the power spectrum with a spherical top-hat window.

=head2 sigma8_from_amplitude_f32

Single-precision twin of L</sigma8_from_amplitude>. It takes the same arguments as C<< sigma8_from_amplitude >>. It rounds inputs and result to single precision.

Call form: C<< sigma8_from_amplitude_f32($c, $n_s, $amplitude, $omega_b, $t_cmb) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</sigma8_from_amplitude>.

Inputs, limits and return units: see L</sigma8_from_amplitude>.

Example:

    my $c = { h0 => 70, om0 => 0.3 };
    printf "%.12g\n", sigma8_from_amplitude_f32( $c, 0.96, 25000, 0.05, 2.725 );

=head2 amplitude_from_sigma8

Tells you the power amplitude that gives a chosen sigma8.

Call form: C<< amplitude_from_sigma8($c, $n_s, $sigma8, $omega_b, $t_cmb) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $n_s >>. Type: number. Unit: none. Meaning: the spectral index. Limits: finite.

C<< $sigma8 >>. Type: number. Unit: none. Meaning: the wanted rms mass variance. Limits: finite, above 0.

C<< $omega_b >>. Type: number. Unit: none. Meaning: the baryon share of the density. Limits: finite, at least 0.

C<< $t_cmb >>. Type: number. Unit: K. Meaning: the temperature of the light background. Limits: finite, above 0.

Returns: The power amplitude in (Mpc/h)^(3+n_s).

C<< amplitude_from_sigma8_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is outside its limits.

Example:

    my $c = { h0 => 70, om0 => 0.3 };
    printf "%.12g\n", amplitude_from_sigma8( $c, 0.96, 0.8, 0.05, 2.725 );

Output:

    3001036.60007

Method: It scales a unit amplitude by the square of the ratio of the wanted sigma8 to the computed one.

=head2 amplitude_from_sigma8_f32

Single-precision twin of L</amplitude_from_sigma8>. It takes the same arguments as C<< amplitude_from_sigma8 >>. It rounds inputs and result to single precision.

Call form: C<< amplitude_from_sigma8_f32($c, $n_s, $sigma8, $omega_b, $t_cmb) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</amplitude_from_sigma8>.

Inputs, limits and return units: see L</amplitude_from_sigma8>.

Example:

    my $c = { h0 => 70, om0 => 0.3 };
    printf "%.12g\n", amplitude_from_sigma8_f32( $c, 0.96, 0.8, 0.05, 2.725 );

=head2 transfer_eh98

Tells you how the baryon wiggles change the matter power at one scale.

Call form: C<< transfer_eh98($k, $omega_m, $omega_b, $h, $t_cmb) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $k >>. Type: number. Unit: h/Mpc. Meaning: the wave number. Limits: finite, above 0.

C<< $omega_m >>. Type: number. Unit: none. Meaning: the matter share of the density. Limits: finite, above 0.

C<< $omega_b >>. Type: number. Unit: none. Meaning: the baryon share of the density. Limits: finite, at least 0, at most C<< $omega_m >>.

C<< $h >>. Type: number. Unit: none. Meaning: the Hubble constant divided by 100 km/s/Mpc. Limits: finite, above 0.

C<< $t_cmb >>. Type: number. Unit: K. Meaning: the temperature of the light background. Limits: finite, above 0.

Returns: The dimensionless baryonic transfer function.

C<< transfer_eh98_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is outside its limits.

Example:

    printf "%.12g\n", transfer_eh98( 0.1, 0.3, 0.05, 0.7, 2.725 );

Output:

    0.128660437738

Method: It uses the full fit of Eisenstein and Hu (1998).

=head2 transfer_eh98_f32

Single-precision twin of L</transfer_eh98>. It takes the same arguments as C<< transfer_eh98 >>. It rounds inputs and result to single precision.

Call form: C<< transfer_eh98_f32($k, $omega_m, $omega_b, $h, $t_cmb) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</transfer_eh98>.

Inputs, limits and return units: see L</transfer_eh98>.

Example:

    printf "%.12g\n", transfer_eh98_f32( 0.1, 0.3, 0.05, 0.7, 2.725 );

=head2 transfer_eh98_nowiggle

Tells you the smooth matter transfer function, without baryon wiggles.

Call form: C<< transfer_eh98_nowiggle($k, $omega_m, $omega_b, $h, $t_cmb) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $k >>. Type: number. Unit: h/Mpc. Meaning: the wave number. Limits: finite, above 0.

C<< $omega_m >>. Type: number. Unit: none. Meaning: the matter share of the density. Limits: finite, above 0.

C<< $omega_b >>. Type: number. Unit: none. Meaning: the baryon share of the density. Limits: finite, at least 0, at most C<< $omega_m >>.

C<< $h >>. Type: number. Unit: none. Meaning: the Hubble constant divided by 100 km/s/Mpc. Limits: finite, above 0.

C<< $t_cmb >>. Type: number. Unit: K. Meaning: the temperature of the light background. Limits: finite, above 0.

Returns: The dimensionless smooth transfer function.

C<< transfer_eh98_nowiggle_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is outside its limits.

Example:

    printf "%.12g\n", transfer_eh98_nowiggle( 0.1, 0.3, 0.05, 0.7, 2.725 );

Output:

    0.131257063308

Method: It uses the no-wiggle fit of Eisenstein and Hu (1998). Zero baryon density is allowed.

=head2 transfer_eh98_nowiggle_f32

Single-precision twin of L</transfer_eh98_nowiggle>. It takes the same arguments as C<< transfer_eh98_nowiggle >>. It rounds inputs and result to single precision.

Call form: C<< transfer_eh98_nowiggle_f32($k, $omega_m, $omega_b, $h, $t_cmb) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</transfer_eh98_nowiggle>.

Inputs, limits and return units: see L</transfer_eh98_nowiggle>.

Example:

    printf "%.12g\n", transfer_eh98_nowiggle_f32( 0.1, 0.3, 0.05, 0.7, 2.725 );

=head2 recombination_redshift_hs96

Tells you the redshift at which the universe became neutral.

Call form: C<< recombination_redshift_hs96($baryon_h2, $matter_h2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $baryon_h2 >>. Type: number. Unit: none. Meaning: the physical baryon density. Limits: from 0.0025 to 0.25, at most C<< $matter_h2 >>.

C<< $matter_h2 >>. Type: number. Unit: none. Meaning: the physical matter density. Limits: from 0.025 to 0.64.

Returns: The dimensionless recombination redshift.

C<< recombination_redshift_hs96_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is outside its limits.

Example:

    printf "%.12g\n", recombination_redshift_hs96( 0.0224, 0.14 );

Output:

    1091.60457934

Method: It uses the fit of Hu and Sugiyama (1996).

=head2 recombination_redshift_hs96_f32

Single-precision twin of L</recombination_redshift_hs96>. It takes the same arguments as C<< recombination_redshift_hs96 >>. It rounds inputs and result to single precision.

Call form: C<< recombination_redshift_hs96_f32($baryon_h2, $matter_h2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</recombination_redshift_hs96>.

Inputs, limits and return units: see L</recombination_redshift_hs96>.

Example:

    printf "%.12g\n", recombination_redshift_hs96_f32( 0.0224, 0.14 );

=head2 drag_redshift_eh98

Tells you the redshift at which baryons stopped being dragged by light.

Call form: C<< drag_redshift_eh98($baryon_h2, $matter_h2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $baryon_h2 >>. Type: number. Unit: none. Meaning: the physical baryon density. Limits: from 0.0025 to 0.25, at most C<< $matter_h2 >>.

C<< $matter_h2 >>. Type: number. Unit: none. Meaning: the physical matter density. Limits: from 0.025 to 0.25.

Returns: The dimensionless drag redshift.

C<< drag_redshift_eh98_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is outside its limits.

Example:

    printf "%.12g\n", drag_redshift_eh98( 0.0224, 0.14 );

Output:

    1020.52315859

Method: It uses the fit of Eisenstein and Hu (1998).

=head2 drag_redshift_eh98_f32

Single-precision twin of L</drag_redshift_eh98>. It takes the same arguments as C<< drag_redshift_eh98 >>. It rounds inputs and result to single precision.

Call form: C<< drag_redshift_eh98_f32($baryon_h2, $matter_h2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</drag_redshift_eh98>.

Inputs, limits and return units: see L</drag_redshift_eh98>.

Example:

    printf "%.12g\n", drag_redshift_eh98_f32( 0.0224, 0.14 );

=head2 transverse_comoving_distance

Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

Call form: C<< transverse_comoving_distance($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The transverse comoving distance in Mpc.

C<< transverse_comoving_distance_f32 >> takes the same arguments. It rounds inputs and result to single precision.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give finite redshifts in the range.

C<< Math::RiceMath::Cosmo::Error::NoValue >>: C<< E(z) >> squared is not above 0 at this C<< z >>, or the result does not fit in the number type. Change the redshift or the model.

C<< Math::RiceMath::Cosmo::Error::NoConvergence >>: the integral does not reach its stop rule. Change the model or the redshift.

Example:

    printf "%.6f\n", transverse_comoving_distance( $c, 1 );

Output:

    3303.828806

Method: It takes the comoving distance and bends it by the curvature of the model.

=head2 transverse_comoving_distance_f32

Single-precision twin of L</transverse_comoving_distance>. It takes the same arguments as C<< transverse_comoving_distance >>. It rounds inputs and result to single precision.

Call form: C<< transverse_comoving_distance_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</transverse_comoving_distance>.

Inputs, limits and return units: see L</transverse_comoving_distance>.

Example:

    printf "%.6f\n", transverse_comoving_distance_f32( $c, 1 );

=head2 proper_kpc_per_arcsec

The length across the line of sight, in proper kpc, that one arcsecond covers at redshift C<< z >>: C<< proper_kpc_per_arcmin >> divided by 60.

Call form: C<< proper_kpc_per_arcsec($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: A length in kpc for each arcsecond, at the time of emission.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is not finite or is below 0. Give C<< z >> in its limits.

Example:

    printf "%.6f\n", proper_kpc_per_arcsec( $c, 1 );

Output:

    8.008707

Method: It divides `proper_kpc_per_arcmin` by 60.

=head2 proper_kpc_per_arcsec_f32

Single-precision twin of L</proper_kpc_per_arcsec>. It takes the same arguments as C<< proper_kpc_per_arcsec >>. It rounds inputs and result to single precision.

Call form: C<< proper_kpc_per_arcsec_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</proper_kpc_per_arcsec>.

Inputs, limits and return units: see L</proper_kpc_per_arcsec>.

Example:

    printf "%.6f\n", proper_kpc_per_arcsec_f32( $c, 1 );

=head2 lookback_time_between

The time in Gyr from redshift C<< z2 >> to redshift C<< z1 >>, as one integral of dz / ((1+z) H(z)).

Call form: C<< lookback_time_between($c, $z1, $z2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z1 >>. Type: number. Unit: none. Meaning: the lower redshift. Limits: finite, at least 0.

C<< $z2 >>. Type: number. Unit: none. Meaning: the higher redshift. Limits: finite, at least `z1`.

Returns: A time in Gyr.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is not finite, is below 0, or C<< z2 >> is below C<< z1 >>. Give redshifts in their limits.

Example:

    printf "%.6f\n", lookback_time_between( $c, 0.5, 1 );

Output:

    2.674699

Method: It adds up dz / ((1+z) H(z)) from `z1` to `z2` in one integral.

=head2 lookback_time_between_f32

Single-precision twin of L</lookback_time_between>. It takes the same arguments as C<< lookback_time_between >>. It rounds inputs and result to single precision.

Call form: C<< lookback_time_between_f32($c, $z1, $z2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</lookback_time_between>.

Inputs, limits and return units: see L</lookback_time_between>.

Example:

    printf "%.6f\n", lookback_time_between_f32( $c, 0.5, 1 );

=head2 survey_comoving_volume

The comoving volume in Mpc^3 of a survey between C<< z1 >> and C<< z2 >> that covers C<< area_deg2 >> square degrees: C<< comoving_volume_between >> times area over the whole sky (4 pi (180/pi)^2 square degrees).

Call form: C<< survey_comoving_volume($c, $z1, $z2, $area_deg2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z1 >>. Type: number. Unit: none. Meaning: the lower redshift. Limits: finite, at least 0.

C<< $z2 >>. Type: number. Unit: none. Meaning: the higher redshift. Limits: finite, at least `z1`.

C<< $area_deg2 >>. Type: number. Unit: square degrees. Meaning: the sky area of the survey. Limits: above 0, at most the whole sky.

Returns: A comoving volume in Mpc^3.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is outside its limits. Give inputs in their limits.

Example:

    printf "%.6e\n", survey_comoving_volume( $c, 0.5, 1, 100 );

Output:

    2.977705e+08

Method: It multiplies the volume of the shell between the redshifts by the survey area over the whole sky.

=head2 survey_comoving_volume_f32

Single-precision twin of L</survey_comoving_volume>. It takes the same arguments as C<< survey_comoving_volume >>. It rounds inputs and result to single precision.

Call form: C<< survey_comoving_volume_f32($c, $z1, $z2, $area_deg2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</survey_comoving_volume>.

Inputs, limits and return units: see L</survey_comoving_volume>.

Example:

    printf "%.6e\n", survey_comoving_volume_f32( $c, 0.5, 1, 100 );

=head2 luminosity_erg_s

The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. C<< f64 >> only.

Call form: C<< luminosity_erg_s($c, $z, $flux_erg_s_cm2) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, above 0.

C<< $flux_erg_s_cm2 >>. Type: number. Unit: erg/s/cm^2. Meaning: the observed flux. Limits: finite, at least 0.

Returns: A luminosity in erg/s.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: the flux is below 0 or not finite, or C<< z >> is invalid. Give inputs in their limits.

Example:

    printf "%.6e\n", luminosity_erg_s( $c, 0.1, 1e-12 );

Output:

    2.535087e+43

Method: It multiplies the flux by 4 pi times the square of the luminosity distance.

=head2 flux_erg_s_cm2

The inverse of C<< luminosity_erg_s >>. C<< f64 >> only.

Call form: C<< flux_erg_s_cm2($c, $z, $luminosity_erg_s) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, above 0.

C<< $luminosity_erg_s >>. Type: number. Unit: erg/s. Meaning: the luminosity. Limits: finite, at least 0.

Returns: A flux in erg/s/cm^2.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: the luminosity is below 0 or not finite, or C<< z >> is 0 or invalid. Give inputs in their limits.

Example:

    printf "%.6e\n", flux_erg_s_cm2( $c, 0.1, 1e+40 );

Output:

    3.944639e-16

Method: It divides the luminosity by 4 pi times the square of the luminosity distance.

=head2 band_luminosity_erg_s

The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). C<< photon_index >> has no default. C<< f64 >> only.

Call form: C<< band_luminosity_erg_s($c, $z, $flux_erg_s_cm2, $photon_index) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, above 0.

C<< $flux_erg_s_cm2 >>. Type: number. Unit: erg/s/cm^2. Meaning: the observed flux in the band. Limits: finite, at least 0.

C<< $photon_index >>. Type: number. Unit: none. Meaning: the slope of the photon spectrum. Limits: finite; no default.

Returns: A luminosity in erg/s in the same band at the source.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is invalid or not finite. Give inputs in their limits.

Example:

    printf "%.6e\n", band_luminosity_erg_s( $c, 0.5, 1e-13, 1.8 );

Output:

    8.854558e+43

Method: It multiplies the flux by 4 pi times the square of the luminosity distance and by (1+z) to the power photon_index minus 2.

=head2 virial_overdensity_bn98

Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

Call form: C<< virial_overdensity_bn98($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The mean density inside a just-collapsed halo, in multiples of the critical density.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: C<< z >> is invalid, or the model is not flat with a cosmological constant. Use such a model.

Example:

    printf "%.6f\n", virial_overdensity_bn98( $c, 0 );

Output:

    101.142879

Method: It uses the fit of Bryan and Norman (1998).

=head2 virial_overdensity_bn98_f32

Single-precision twin of L</virial_overdensity_bn98>. It takes the same arguments as C<< virial_overdensity_bn98 >>. It rounds inputs and result to single precision.

Call form: C<< virial_overdensity_bn98_f32($c, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</virial_overdensity_bn98>.

Inputs, limits and return units: see L</virial_overdensity_bn98>.

Example:

    printf "%.6f\n", virial_overdensity_bn98_f32( $c, 0 );

=head2 halo_radius_kpc

Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

Call form: C<< halo_radius_kpc($c, $z, $mass_msun, $overdensity) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

C<< $mass_msun >>. Type: number. Unit: solar masses. Meaning: the halo mass. Limits: finite, above 0.

C<< $overdensity >>. Type: number. Unit: none. Meaning: the mean density inside the radius, in critical densities at `z`. Limits: finite, above 0.

Returns: The proper radius in kpc.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is invalid, or the result is not finite. Give inputs in their limits.

Example:

    printf "%.6f\n", halo_radius_kpc( $c, 0, 1e+12, 200 );

Output:

    206.278993

Method: The mean density inside the radius is overdensity times the critical density, which gives the radius.

=head2 halo_radius_kpc_f32

Single-precision twin of L</halo_radius_kpc>. It takes the same arguments as C<< halo_radius_kpc >>. It rounds inputs and result to single precision.

Call form: C<< halo_radius_kpc_f32($c, $z, $mass_msun, $overdensity) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</halo_radius_kpc>.

Inputs, limits and return units: see L</halo_radius_kpc>.

Example:

    printf "%.6f\n", halo_radius_kpc_f32( $c, 0, 1e+12, 200 );

=head2 halo_mass_msun

Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

Call form: C<< halo_mass_msun($c, $z, $radius_kpc, $overdensity) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $c >>. Type: hash reference. Unit: none. Meaning: the model of the universe. Limits: model fields in L</DESCRIPTION>; checked on each call.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

C<< $radius_kpc >>. Type: number. Unit: kpc. Meaning: the proper halo radius. Limits: finite, above 0.

C<< $overdensity >>. Type: number. Unit: none. Meaning: the mean density inside the radius, in critical densities at `z`. Limits: finite, above 0.

Returns: The mass in solar masses.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is invalid, or the result is not finite. Give inputs in their limits.

Example:

    printf "%.6e\n", halo_mass_msun( $c, 0, 200, 200 );

Output:

    9.114335e+11

Method: It is the inverse of `halo_radius_kpc`.

=head2 halo_mass_msun_f32

Single-precision twin of L</halo_mass_msun>. It takes the same arguments as C<< halo_mass_msun >>. It rounds inputs and result to single precision.

Call form: C<< halo_mass_msun_f32($c, $z, $radius_kpc, $overdensity) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</halo_mass_msun>.

Inputs, limits and return units: see L</halo_mass_msun>.

Example:

    printf "%.6e\n", halo_mass_msun_f32( $c, 0, 200, 200 );

=head2 nfw_density_msun_kpc3

Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

Call form: C<< nfw_density_msun_kpc3($mass_msun, $radius_kpc, $concentration, $r_kpc) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $mass_msun >>. Type: number. Unit: solar masses. Meaning: the mass inside `radius_kpc`. Limits: finite, above 0.

C<< $radius_kpc >>. Type: number. Unit: kpc. Meaning: the halo radius. Limits: finite, above 0.

C<< $concentration >>. Type: number. Unit: none. Meaning: the halo radius divided by its scale radius. Limits: finite, above 0.

C<< $r_kpc >>. Type: number. Unit: kpc. Meaning: the distance from the centre. Limits: finite, above 0.

Returns: The density in solar masses per kpc^3.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is invalid, or C<< r_kpc >> is 0. Give inputs in their limits.

Example:

    printf "%.6e\n", nfw_density_msun_kpc3( 1e+12, 200, 10, 20 );

Output:

    1.670331e+06

Method: It uses the profile of Navarro, Frenk and White (1997).

=head2 nfw_density_msun_kpc3_f32

Single-precision twin of L</nfw_density_msun_kpc3>. It takes the same arguments as C<< nfw_density_msun_kpc3 >>. It rounds inputs and result to single precision.

Call form: C<< nfw_density_msun_kpc3_f32($mass_msun, $radius_kpc, $concentration, $r_kpc) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</nfw_density_msun_kpc3>.

Inputs, limits and return units: see L</nfw_density_msun_kpc3>.

Example:

    printf "%.6e\n", nfw_density_msun_kpc3_f32( 1e+12, 200, 10, 20 );

=head2 nfw_enclosed_mass_msun

Tells you how much mass of an NFW halo lies inside a distance from its centre.

Call form: C<< nfw_enclosed_mass_msun($mass_msun, $radius_kpc, $concentration, $r_kpc) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $mass_msun >>. Type: number. Unit: solar masses. Meaning: the mass inside `radius_kpc`. Limits: finite, above 0.

C<< $radius_kpc >>. Type: number. Unit: kpc. Meaning: the halo radius. Limits: finite, above 0.

C<< $concentration >>. Type: number. Unit: none. Meaning: the halo radius divided by its scale radius. Limits: finite, above 0.

C<< $r_kpc >>. Type: number. Unit: kpc. Meaning: the distance from the centre. Limits: finite, at least 0.

Returns: The mass inside `r_kpc` in solar masses; 0 at the centre.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is invalid. Give inputs in their limits.

Example:

    printf "%.6e\n", nfw_enclosed_mass_msun( 1e+12, 200, 10, 20 );

Output:

    1.297331e+11

Method: It uses the profile of Navarro, Frenk and White (1997).

=head2 nfw_enclosed_mass_msun_f32

Single-precision twin of L</nfw_enclosed_mass_msun>. It takes the same arguments as C<< nfw_enclosed_mass_msun >>. It rounds inputs and result to single precision.

Call form: C<< nfw_enclosed_mass_msun_f32($mass_msun, $radius_kpc, $concentration, $r_kpc) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</nfw_enclosed_mass_msun>.

Inputs, limits and return units: see L</nfw_enclosed_mass_msun>.

Example:

    printf "%.6e\n", nfw_enclosed_mass_msun_f32( 1e+12, 200, 10, 20 );

=head2 nfw_circular_velocity_km_s

Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

Call form: C<< nfw_circular_velocity_km_s($mass_msun, $radius_kpc, $concentration, $r_kpc) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $mass_msun >>. Type: number. Unit: solar masses. Meaning: the mass inside `radius_kpc`. Limits: finite, above 0.

C<< $radius_kpc >>. Type: number. Unit: kpc. Meaning: the halo radius. Limits: finite, above 0.

C<< $concentration >>. Type: number. Unit: none. Meaning: the halo radius divided by its scale radius. Limits: finite, above 0.

C<< $r_kpc >>. Type: number. Unit: kpc. Meaning: the distance from the centre. Limits: finite, at least 0.

Returns: The circular speed in km/s; 0 at the centre.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is invalid. Give inputs in their limits.

Example:

    printf "%.6f\n", nfw_circular_velocity_km_s( 1e+12, 200, 10, 20 );

Output:

    167.028629

Method: It takes the square root of G times the enclosed mass over the distance.

=head2 nfw_circular_velocity_km_s_f32

Single-precision twin of L</nfw_circular_velocity_km_s>. It takes the same arguments as C<< nfw_circular_velocity_km_s >>. It rounds inputs and result to single precision.

Call form: C<< nfw_circular_velocity_km_s_f32($mass_msun, $radius_kpc, $concentration, $r_kpc) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</nfw_circular_velocity_km_s>.

Inputs, limits and return units: see L</nfw_circular_velocity_km_s>.

Example:

    printf "%.6f\n", nfw_circular_velocity_km_s_f32( 1e+12, 200, 10, 20 );

=head2 nfw_potential_km2_s2

Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

Call form: C<< nfw_potential_km2_s2($mass_msun, $radius_kpc, $concentration, $r_kpc) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $mass_msun >>. Type: number. Unit: solar masses. Meaning: the mass inside `radius_kpc`. Limits: finite, above 0.

C<< $radius_kpc >>. Type: number. Unit: kpc. Meaning: the halo radius. Limits: finite, above 0.

C<< $concentration >>. Type: number. Unit: none. Meaning: the halo radius divided by its scale radius. Limits: finite, above 0.

C<< $r_kpc >>. Type: number. Unit: kpc. Meaning: the distance from the centre. Limits: finite, at least 0.

Returns: The potential in km^2/s^2; it is negative.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is invalid. Give inputs in their limits.

Example:

    printf "%.6e\n", nfw_potential_km2_s2( 1e+12, 200, 10, 20 );

Output:

    -1.001196e+05

Method: It uses the potential of the profile of Navarro, Frenk and White (1997).

=head2 nfw_potential_km2_s2_f32

Single-precision twin of L</nfw_potential_km2_s2>. It takes the same arguments as C<< nfw_potential_km2_s2 >>. It rounds inputs and result to single precision.

Call form: C<< nfw_potential_km2_s2_f32($mass_msun, $radius_kpc, $concentration, $r_kpc) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</nfw_potential_km2_s2>.

Inputs, limits and return units: see L</nfw_potential_km2_s2>.

Example:

    printf "%.6e\n", nfw_potential_km2_s2_f32( 1e+12, 200, 10, 20 );

=head2 nfw_convert_concentration

Tells you the concentration of a halo when you measure its edge at a different overdensity.

Call form: C<< nfw_convert_concentration($concentration, $overdensity_from, $overdensity_to) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $concentration >>. Type: number. Unit: none. Meaning: the concentration at `overdensity_from`. Limits: finite, above 0.

C<< $overdensity_from >>. Type: number. Unit: none. Meaning: the overdensity that defines the first edge. Limits: finite, above 0.

C<< $overdensity_to >>. Type: number. Unit: none. Meaning: the overdensity that defines the new edge. Limits: finite, above 0.

Returns: The concentration at the new edge.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: an input is invalid, or no solution is found. Give inputs in their limits.

Example:

    printf "%.6f\n", nfw_convert_concentration( 5, 200, 500 );

Output:

    3.305156

Method: It solves for the new concentration with the same profile.

=head2 nfw_convert_concentration_f32

Single-precision twin of L</nfw_convert_concentration>. It takes the same arguments as C<< nfw_convert_concentration >>. It rounds inputs and result to single precision.

Call form: C<< nfw_convert_concentration_f32($concentration, $overdensity_from, $overdensity_to) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</nfw_convert_concentration>.

Inputs, limits and return units: see L</nfw_convert_concentration>.

Example:

    printf "%.6f\n", nfw_convert_concentration_f32( 5, 200, 500 );

=head2 halo_concentration

Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

Call form: C<< halo_concentration($key, $mass_msun_per_h, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $key >>. Type: string. Unit: none. Meaning: the name of the published relation. Limits: one of the relation names.

C<< $mass_msun_per_h >>. Type: number. Unit: solar masses per h. Meaning: the halo mass. Limits: finite, above 0.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The median concentration.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: the key is unknown, or an input is invalid. Use a name of the relation list.

Example:

    printf "%.6f\n", halo_concentration( 'duffy2008_200c_full_z0_2', 2e+12, 0 );

Output:

    5.710000

Method: It evaluates the named published relation.

=head2 halo_concentration_f32

Single-precision twin of L</halo_concentration>. It takes the same arguments as C<< halo_concentration >>. It rounds inputs and result to single precision.

Call form: C<< halo_concentration_f32($key, $mass_msun_per_h, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</halo_concentration>.

Inputs, limits and return units: see L</halo_concentration>.

Example:

    printf "%.6f\n", halo_concentration_f32( 'duffy2008_200c_full_z0_2', 2e+12, 0 );

=head2 halo_multiplicity

Tells you the share of mass in halos of a given size, from a named published mass function fit.

Call form: C<< halo_multiplicity($key, $sigma, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Inputs:

C<< $key >>. Type: string. Unit: none. Meaning: the name of the published multiplicity set. Limits: one of the set names.

C<< $sigma >>. Type: number. Unit: none. Meaning: the rms density fluctuation. Limits: finite, above 0.

C<< $z >>. Type: number. Unit: none. Meaning: the redshift. Limits: finite, at least 0.

Returns: The multiplicity function value.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: the key is unknown, or an input is invalid. Use a name of the set list.

Example:

    printf "%.6e\n", halo_multiplicity( 'tinker2008_table2_delta200', 0.8, 0 );

Output:

    1.900586e-01

Method: It evaluates the named published multiplicity set.

=head2 halo_multiplicity_f32

Single-precision twin of L</halo_multiplicity>. It takes the same arguments as C<< halo_multiplicity >>. It rounds inputs and result to single precision.

Call form: C<< halo_multiplicity_f32($key, $sigma, $z) >>, from C<< Math::RiceMath::Cosmo >>. It returns a number.

Errors: The same as for L</halo_multiplicity>.

Inputs, limits and return units: see L</halo_multiplicity>.

Example:

    printf "%.6e\n", halo_multiplicity_f32( 'tinker2008_table2_delta200', 0.8, 0 );

=head2 cosmology_set_keys

Tells you the names of the published parameter sets. Use a name with C<< cosmology_set >> or C<< cosmology_from_set >>.

Call form: C<< cosmology_set_keys() >>, from C<< Math::RiceMath::Cosmo >>. It returns a list of names.

Inputs:



Returns: A list of names, newest paper first.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: never, for a valid library.

Example:

    print "$_\n" for cosmology_set_keys();

Output:

    planck2018_ttteee_lowe_lensing
    planck2018_ttteee_lowe_lensing_bao
    planck2015_ttteee_lowp_lensing_ext
    wmap9_ecmb_bao_h0

Method: It lists the names in the library.

=head2 cosmology_set

Tells you the numbers of one published parameter set, each with its two errors. Use it to see what a paper measured.

Call form: C<< cosmology_set($key) >>, from C<< Math::RiceMath::Cosmo >>. It returns a hash reference.

Inputs:

C<< $key >>. Type: string. Unit: none. Meaning: the name of the set. Limits: one of the names of `cosmology_set_keys`.

Returns: The numbers of the set: for each number, its value and its upper and lower error. A number that the paper does not give is missing.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: the key is unknown. Use a name of C<< cosmology_set_keys >>.

Example:

    my $set = cosmology_set('planck2018_ttteee_lowe_lensing');
    printf "h0: %s +%s -%s\n", @{ $set->{h0} };

Output:

    h0: 67.36 +0.54 -0.54

Method: It reads the set from the library.

=head2 cosmology_from_set

Tells you the flat model of the universe that a published parameter set describes. Use it as the model for any function.

Call form: C<< cosmology_from_set($key, $use_radiation) >>, from C<< Math::RiceMath::Cosmo >>. It returns a model hash reference.

Inputs:

C<< $key >>. Type: string. Unit: none. Meaning: the name of the set. Limits: one of the names of `cosmology_set_keys`.

C<< $use_radiation >>. Type: true or false. Unit: none. Meaning: whether to add the radiation of the set. Limits: optional; true by default.

Returns: A flat model with a cosmological constant, ready for any function.

Errors:

C<< Math::RiceMath::Cosmo::Error::InvalidInput >>: the key is unknown. Use a name of C<< cosmology_set_keys >>.

Example:

    my $model = cosmology_from_set('planck2018_ttteee_lowe_lensing');
    printf "%.6f\n", luminosity_distance( $model, 1 );

Output:

    6804.729813

Method: It takes `h0` and `om0` of the set, and its radiation when you ask for it and the set has it.

=head1 ERRORS

A failed call throws an object.
Its class is under C<Math::RiceMath::Cosmo::Error>.

C<Math::RiceMath::Cosmo::Error::InvalidInput>:

An input is not a number, or is outside its range.

C<Math::RiceMath::Cosmo::Error::NoValue>:

The inputs are valid, but the result has no finite value there.

C<Math::RiceMath::Cosmo::Error::NoConvergence>:

A repeated calculation did not finish within its limit.

C<Math::RiceMath::Cosmo::Error::NullPointer>:

A fault in the C library or in the call.

C<Math::RiceMath::Cosmo::Error::Panic>:

A fault in the C library or in the call.

C<Math::RiceMath::Cosmo::Error::UnknownError>:

A fault in the C library or in the call.

C<Math::RiceMath::Cosmo::Error::LibraryNotFound>:

The C library file is missing. It has a message and no other field.

An error from the C library has these methods:

C<status>:

The full code. It is C<kind + 256 * (position + 1)> when a position exists.

C<kind>:

The low byte of C<status>.

C<kind_name>:

The name of the kind, for example C<no_value>.

C<field>:

The name of the input that failed.

C<reason>:

The cause.

C<position>:

The zero-based place of the argument, or undef.

C<expected>, C<found>, C<index>, C<expected_value>, C<found_value>:

Undef unless the C library gives them.

Stringifying the object gives the message.
Each call has its own detail.
A later call cannot change an error that you already caught.
Catch an error with C<eval>.
Save C<$@> at once.
Use C<isa> to find the class:

    my $ok = eval { distance_modulus( { h0 => 70, om0 => 0.3 }, 0 ); 1 };
    my $error = $@;
    print $error->isa('Math::RiceMath::Cosmo::Error::NoValue') ? "no value\n" : "other\n";

See L<Math::RiceMath::Cosmo::Error>.

=head1 NUMBER TYPES AND ACCURACY

Perl numbers are double precision.
The names without a suffix compute in double precision.
The names with the suffix C<_f32> round inputs and results to single precision.
FFI converts numeric inputs to C C<double> or C<float>.
Integer inputs and numeric strings use this same conversion.
The module does not provide arbitrary-precision arithmetic.
The model codes C<kind> and C<dark_energy> use signed 32-bit integers.

The tests replay a table of reference values through the module.
The reference values come from a computer algebra program that works with 60 digits.
Every result must have the same bits as the Rust core, in both precisions.
Every error row must give the same error and details.
The module adds no error of its own, because it uses the same C library.
The largest measured Rust core error in the validation report is 51.04
in units of C<eps * scale>.
C<eps> is the rounding step of the number type.
C<scale> is the size of the terms in the sum.
This measured bound is not a guarantee for every input.
See the L<validation report|https://github.com/ricemath/ricemath-cosmo/blob/main/docs/validation-report.json>.

=head1 SEE ALSO

L<Math::RiceMath::Cosmo::Error>, L<Math::RiceMath::Cosmo::FFI>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-cosmo/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report problems at L<https://github.com/ricemath/ricemath-cosmo/issues>.
Read the documentation at L<https://metacpan.org/pod/Math::RiceMath::Cosmo>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. See L<https://justanyone.com>.

This library is licensed under MIT OR Apache-2.0.

=cut
