package Math::RiceMath::Cosmo;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Exporter 'import';
use Math::RiceMath::Cosmo::FFI ();
our @EXPORT_OK;
my @table = (
    [ model => 'rm_cosmo_model', [] ],
    [ omega_matter => 'rm_cosmo_omega_matter', ['z'] ],
    [ omega_dark_energy => 'rm_cosmo_omega_dark_energy', ['z'] ],
    [ omega_photon => 'rm_cosmo_omega_photon', ['z'] ],
    [ omega_neutrino => 'rm_cosmo_omega_neutrino', ['z'] ],
    [ omega_curvature => 'rm_cosmo_omega_curvature', ['z'] ],
    [ critical_density => 'rm_cosmo_critical_density', ['z'] ],
    [ dark_energy_density_scale => 'rm_cosmo_dark_energy_density_scale', ['z'] ],
    [ dark_energy_w => 'rm_cosmo_dark_energy_w', ['z'] ],
    [ growth_factor => 'rm_cosmo_growth_factor', ['z'] ],
    [ growth_rate => 'rm_cosmo_growth_rate', ['z'] ],
    [ comoving_distance => 'rm_cosmo_comoving_distance', ['z'] ],
    [ luminosity_distance => 'rm_cosmo_luminosity_distance', ['z'] ],
    [ angular_diameter_distance => 'rm_cosmo_angular_diameter_distance', ['z'] ],
    [ e_function => 'rm_cosmo_e_function', ['z'] ],
    [ inv_e_function => 'rm_cosmo_inv_e_function', ['z'] ],
    [ hubble_parameter => 'rm_cosmo_hubble_parameter', ['z'] ],
    [ redshift_at_comoving_distance => 'rm_cosmo_redshift_at_comoving_distance', ['value'] ],
    [ redshift_at_luminosity_distance => 'rm_cosmo_redshift_at_luminosity_distance', ['value'] ],
    [ redshift_at_distance_modulus => 'rm_cosmo_redshift_at_distance_modulus', ['value'] ],
);
for my $row (@table) {
    my ( $name, $c_name, $args ) = @{$row};
    for my $single ( 0, 1 ) {
        my $suffix = $single ? '_f32' : q{};
        my $public = $name . $suffix;
        my $call;
        no strict 'refs'; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public table.
        *{$public} = sub {
            $call //= Math::RiceMath::Cosmo::FFI::binding( $c_name . $suffix, $args, $single );
            return $call->(@_);
        };
        push @EXPORT_OK, $public;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Cosmo - Perl binding of the ricemath cosmology C library

=head1 SYNOPSIS

    use Math::RiceMath::Cosmo ();
    print "version $Math::RiceMath::Cosmo::VERSION\n";

=head1 DESCRIPTION

This dist binds the C library built by the C<capi/> crate with
L<FFI::Platypus>. Pass C<c> as a hash reference using the C parameter fields:
C<h0>, C<om0>, C<ode0>, C<t_cmb0>, C<n_eff>, C<w0>, C<wa>, C<kind>, C<dark_energy>.
Omitted fields are zero (flat Lambda, no radiation). The C library validates inputs.
Each C<_f32> twin rounds inputs and results to single precision.

=head1 FUNCTIONS

=head2 model($c), model_f32($c)

Returns a hash reference of C model values.

=head2 omega_matter($c, $z), omega_matter_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 omega_dark_energy($c, $z), omega_dark_energy_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 omega_photon($c, $z), omega_photon_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 omega_neutrino($c, $z), omega_neutrino_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 omega_curvature($c, $z), omega_curvature_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 critical_density($c, $z), critical_density_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 dark_energy_density_scale($c, $z), dark_energy_density_scale_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 dark_energy_w($c, $z), dark_energy_w_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 growth_factor($c, $z), growth_factor_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 growth_rate($c, $z), growth_rate_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 comoving_distance($c, $z), comoving_distance_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 luminosity_distance($c, $z), luminosity_distance_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 angular_diameter_distance($c, $z), angular_diameter_distance_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 e_function($c, $z), e_function_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 inv_e_function($c, $z), inv_e_function_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 hubble_parameter($c, $z), hubble_parameter_f32($c, $z)

Returns the corresponding Rust quantity. Distances are Mpc, Hubble parameter is km/s/Mpc,
critical density is kg/m^3; other results are dimensionless. Growth requires Lambda,
no radiation and positive matter; growth factor is normalized to one today.

=head2 redshift_at_comoving_distance($c, $value), redshift_at_comoving_distance_f32($c, $value)

Returns dimensionless redshift; C<value> is in Mpc, or magnitudes for distance modulus.

=head2 redshift_at_luminosity_distance($c, $value), redshift_at_luminosity_distance_f32($c, $value)

Returns dimensionless redshift; C<value> is in Mpc, or magnitudes for distance modulus.

=head2 redshift_at_distance_modulus($c, $value), redshift_at_distance_modulus_f32($c, $value)

Returns dimensionless redshift; C<value> is in Mpc, or magnitudes for distance modulus.

=head1 ERRORS

Nonzero C codes throw L<Math::RiceMath::Cosmo::Error> subclasses with per-call
C detail fields. Missing libraries throw C<Math::RiceMath::Cosmo::Error::LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
