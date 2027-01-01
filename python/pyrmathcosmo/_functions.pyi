from typing import Protocol, TypeVar, overload

from . import Number
from ._model import Cosmology

class UncertainNumber(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_U = TypeVar("_U", bound=UncertainNumber)

@overload
def e_function(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def e_function(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def e_function_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def e_function_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def inv_e_function(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def inv_e_function(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def inv_e_function_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def inv_e_function_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def hubble_parameter(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def hubble_parameter(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def hubble_parameter_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def hubble_parameter_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def luminosity_distance(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def luminosity_distance(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def luminosity_distance_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def luminosity_distance_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_matter(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_matter(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_matter_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_matter_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_dark_energy(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_dark_energy(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_dark_energy_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_dark_energy_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_photon(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_photon(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_photon_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_photon_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_neutrino(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_neutrino(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_neutrino_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_neutrino_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_curvature(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_curvature(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_curvature_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_curvature_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_density_scale(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_density_scale(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_density_scale_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_density_scale_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_w(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_w(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_w_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_w_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def critical_density(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def critical_density(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def critical_density_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def critical_density_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lookback_time(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lookback_time(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lookback_time_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lookback_time_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def age(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def age(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def age_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def age_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transverse_comoving_distance(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transverse_comoving_distance(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transverse_comoving_distance_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transverse_comoving_distance_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def differential_comoving_volume(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def differential_comoving_volume(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def differential_comoving_volume_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def differential_comoving_volume_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def distance_modulus(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def distance_modulus(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def distance_modulus_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def distance_modulus_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def proper_kpc_per_arcmin(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def proper_kpc_per_arcmin(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def proper_kpc_per_arcmin_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def proper_kpc_per_arcmin_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_kpc_per_arcmin(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_kpc_per_arcmin(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_kpc_per_arcmin_f32(model: Cosmology, z: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_kpc_per_arcmin_f32(model: Cosmology, z: _U | float) -> _U: ...
def hubble_time(model: Cosmology) -> float: ...
def hubble_time_f32(model: Cosmology) -> float: ...
def hubble_distance(model: Cosmology) -> float: ...
def hubble_distance_f32(model: Cosmology) -> float: ...
@overload
def comoving_distance_between(model: Cosmology, z1: Number, z2: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance_between(model: Cosmology, z1: _U | float, z2: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance_between_f32(model: Cosmology, z1: Number, z2: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance_between_f32(model: Cosmology, z1: _U | float, z2: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_between(  # pyright: ignore[reportOverlappingOverload]
    model: Cosmology, z1: Number, z2: float
) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_between(  # pyright: ignore[reportOverlappingOverload]
    model: Cosmology, z1: _U | float, z2: _U | float
) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_between_f32(  # pyright: ignore[reportOverlappingOverload]
    model: Cosmology, z1: Number, z2: float
) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_between_f32(  # pyright: ignore[reportOverlappingOverload]
    model: Cosmology, z1: _U | float, z2: _U | float
) -> _U: ...
@overload
def redshift_at_comoving_distance(model: Cosmology, value: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_comoving_distance(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_comoving_distance_f32(model: Cosmology, value: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_comoving_distance_f32(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_luminosity_distance(model: Cosmology, value: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_luminosity_distance(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_luminosity_distance_f32(model: Cosmology, value: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_luminosity_distance_f32(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_distance_modulus(model: Cosmology, value: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_distance_modulus(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_distance_modulus_f32(model: Cosmology, value: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_distance_modulus_f32(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_lookback_time(model: Cosmology, value: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_lookback_time(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_lookback_time_f32(model: Cosmology, value: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_lookback_time_f32(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_age(model: Cosmology, value: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_age(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_age_f32(model: Cosmology, value: Number) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_age_f32(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_factor(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_factor(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_factor_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_factor_f32(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_rate(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_rate(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_rate_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_rate_f32(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def particle_horizon(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def particle_horizon(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def particle_horizon_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def particle_horizon_f32(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sound_horizon(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sound_horizon(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sound_horizon_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sound_horizon_f32(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_between(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_between(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_between_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_between_f32(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def power_spectrum_eh98(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def power_spectrum_eh98(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def power_spectrum_eh98_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def power_spectrum_eh98_f32(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sigma8_from_amplitude(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sigma8_from_amplitude(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sigma8_from_amplitude_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sigma8_from_amplitude_f32(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def amplitude_from_sigma8(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def amplitude_from_sigma8(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def amplitude_from_sigma8_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def amplitude_from_sigma8_f32(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transfer_eh98(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transfer_eh98(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transfer_eh98_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transfer_eh98_f32(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transfer_eh98_nowiggle(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transfer_eh98_nowiggle(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transfer_eh98_nowiggle_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transfer_eh98_nowiggle_f32(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def recombination_redshift_hs96(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def recombination_redshift_hs96(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def recombination_redshift_hs96_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def recombination_redshift_hs96_f32(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def drag_redshift_eh98(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def drag_redshift_eh98(*args: _U | float | Cosmology) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def drag_redshift_eh98_f32(*args: float | Cosmology) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def drag_redshift_eh98_f32(*args: _U | float | Cosmology) -> _U: ...
def proper_kpc_per_arcsec(model: Cosmology, z: Number) -> float: ...
def proper_kpc_per_arcsec_f32(model: Cosmology, z: Number) -> float: ...
def lookback_time_between(model: Cosmology, z1: Number, z2: Number) -> float: ...
def lookback_time_between_f32(model: Cosmology, z1: Number, z2: Number) -> float: ...
def survey_comoving_volume(
    model: Cosmology, z1: Number, z2: Number, area_deg2: Number
) -> float: ...
def survey_comoving_volume_f32(
    model: Cosmology, z1: Number, z2: Number, area_deg2: float
) -> float: ...
def virial_overdensity_bn98(model: Cosmology, z: Number) -> float: ...
def virial_overdensity_bn98_f32(model: Cosmology, z: Number) -> float: ...
def halo_radius_kpc(
    model: Cosmology, z: Number, mass_msun: Number, overdensity: Number
) -> float: ...
def halo_radius_kpc_f32(
    model: Cosmology, z: Number, mass_msun: Number, overdensity: float
) -> float: ...
def halo_mass_msun(
    model: Cosmology, z: Number, radius_kpc: Number, overdensity: Number
) -> float: ...
def halo_mass_msun_f32(
    model: Cosmology, z: Number, radius_kpc: Number, overdensity: float
) -> float: ...
def nfw_density_msun_kpc3(
    mass_msun: Number, radius_kpc: Number, concentration: Number, r_kpc: float
) -> float: ...
def nfw_density_msun_kpc3_f32(
    mass_msun: Number, radius_kpc: Number, concentration: Number, r_kpc: float
) -> float: ...
def nfw_enclosed_mass_msun(
    mass_msun: Number, radius_kpc: Number, concentration: Number, r_kpc: float
) -> float: ...
def nfw_enclosed_mass_msun_f32(
    mass_msun: Number, radius_kpc: Number, concentration: Number, r_kpc: float
) -> float: ...
def nfw_circular_velocity_km_s(
    mass_msun: Number, radius_kpc: Number, concentration: Number, r_kpc: float
) -> float: ...
def nfw_circular_velocity_km_s_f32(
    mass_msun: Number, radius_kpc: Number, concentration: Number, r_kpc: float
) -> float: ...
def nfw_potential_km2_s2(
    mass_msun: Number, radius_kpc: Number, concentration: Number, r_kpc: float
) -> float: ...
def nfw_potential_km2_s2_f32(
    mass_msun: Number, radius_kpc: Number, concentration: Number, r_kpc: float
) -> float: ...
def nfw_convert_concentration(
    concentration: Number, overdensity_from: Number, overdensity_to: float
) -> float: ...
def nfw_convert_concentration_f32(
    concentration: Number, overdensity_from: Number, overdensity_to: float
) -> float: ...
