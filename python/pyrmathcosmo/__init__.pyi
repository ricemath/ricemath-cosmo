import os
from collections.abc import Mapping
from dataclasses import dataclass
from typing import Protocol, TypeVar, overload

class UncertainNumber(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_U = TypeVar("_U", bound=UncertainNumber)

__version__: str

class ConfigError(ValueError):
    status: int
    key: str
    reason: str
    line: int
    start: int
    end: int

class Settings:
    def __init__(self) -> None: ...
    def __getattr__(self, name: str) -> float | str: ...
    def __setattr__(self, name: str, value: float | str) -> None: ...
    def apply_yaml(self, text: str, source: str = ...) -> int: ...
    def apply_env_text(self, text: str, source: str = ...) -> int: ...
    def apply_env_var(self, name: str, value: str, source: str = ...) -> bool: ...
    def set(self, key: str, value: float, std_dev: float | None = ...) -> None: ...
    def set_named(self, key: str, name: str) -> None: ...
    def copy(self) -> Settings: ...
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> Settings: ...
    @classmethod
    def from_env(cls, environ: Mapping[str, str] | None = ...) -> Settings: ...
    def yaml(self) -> str: ...
    def fingerprint(self) -> int: ...
    def validate(self) -> None: ...
    def describe(self) -> dict[str, dict[str, object]]: ...

settings: Settings

def load_env_file(path: str | os.PathLike[str]) -> dict[str, str]: ...
def proper_kpc_per_arcsec(z: float, settings: Settings | None = ...) -> float: ...
def luminosity_erg_s(z: float, flux_erg_s_cm2: float, settings: Settings | None = ...) -> float: ...
def halo_radius_kpc(z: float, mass_msun: float, settings: Settings | None = ...) -> float: ...
def halo_mass_msun(z: float, radius_kpc: float, settings: Settings | None = ...) -> float: ...
def halo_concentration(mass_msun: float, z: float, settings: Settings | None = ...) -> float: ...
def halo_multiplicity(sigma: float, z: float, settings: Settings | None = ...) -> float: ...

class LibraryNotFoundError(OSError): ...

class CosmoError(Exception):
    status: int
    status_name: str
    name: str
    reason: str
    def __init__(self, status: int, name: str = "", reason: str = "") -> None: ...

class InvalidInputError(CosmoError): ...
class NoValueError(CosmoError): ...
class NoConvergenceError(CosmoError): ...
class UnavailableError(CosmoError): ...
class NearLimitWarning(UserWarning): ...

@dataclass(frozen=True)
class Lambda: ...

@dataclass(frozen=True)
class ConstantW:
    w: float

@dataclass(frozen=True)
class W0Wa:
    w0: float
    wa: float

@dataclass(frozen=True)
class ModelValues:
    h0: float
    om0: float
    ode0: float
    ogamma0: float
    onu0: float
    or0: float
    ok0: float
    flat: bool

@dataclass(frozen=True)
class Cosmology:
    parameters: tuple[float, ...]
    @classmethod
    def flat(
        cls,
        h0: float,
        om0: float,
        dark_energy: Lambda | ConstantW | W0Wa = ...,
        t_cmb0: float = 0.0,
        n_eff: float = 0.0,
    ) -> Cosmology: ...
    @classmethod
    def curved(
        cls,
        h0: float,
        om0: float,
        ode0: float,
        dark_energy: Lambda | ConstantW | W0Wa = ...,
        t_cmb0: float = 0.0,
        n_eff: float = 0.0,
    ) -> Cosmology: ...

def model_values(model: Cosmology) -> ModelValues: ...
def model_values_f32(model: Cosmology) -> ModelValues: ...
@overload
def e_function(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def e_function(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def e_function_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def e_function_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def inv_e_function(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def inv_e_function(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def inv_e_function_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def inv_e_function_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def hubble_parameter(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def hubble_parameter(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def hubble_parameter_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def hubble_parameter_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def luminosity_distance(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def luminosity_distance(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def luminosity_distance_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def luminosity_distance_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_matter(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_matter(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_matter_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_matter_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_dark_energy(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_dark_energy(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_dark_energy_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_dark_energy_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_photon(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_photon(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_photon_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_photon_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_neutrino(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_neutrino(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_neutrino_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_neutrino_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_curvature(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_curvature(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_curvature_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def omega_curvature_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_density_scale(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_density_scale(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_density_scale_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_density_scale_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_w(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_w(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_w_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dark_energy_w_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def critical_density(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def critical_density(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def critical_density_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def critical_density_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lookback_time(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lookback_time(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lookback_time_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lookback_time_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def age(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def age(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def age_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def age_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transverse_comoving_distance(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transverse_comoving_distance(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transverse_comoving_distance_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transverse_comoving_distance_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def differential_comoving_volume(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def differential_comoving_volume(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def differential_comoving_volume_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def differential_comoving_volume_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def distance_modulus(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def distance_modulus(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def distance_modulus_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def distance_modulus_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def proper_kpc_per_arcmin(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def proper_kpc_per_arcmin(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def proper_kpc_per_arcmin_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def proper_kpc_per_arcmin_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_kpc_per_arcmin(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_kpc_per_arcmin(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_kpc_per_arcmin_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_kpc_per_arcmin_f32(model: Cosmology, z: _U | float) -> _U: ...
def hubble_time(model: Cosmology) -> float: ...
def hubble_time_f32(model: Cosmology) -> float: ...
def hubble_distance(model: Cosmology) -> float: ...
def hubble_distance_f32(model: Cosmology) -> float: ...
@overload
def comoving_distance_between(model: Cosmology, z1: float, z2: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance_between(model: Cosmology, z1: _U | float, z2: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance_between_f32(model: Cosmology, z1: float, z2: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_distance_between_f32(model: Cosmology, z1: _U | float, z2: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_between(  # pyright: ignore[reportOverlappingOverload]
    model: Cosmology, z1: float, z2: float
) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_between(  # pyright: ignore[reportOverlappingOverload]
    model: Cosmology, z1: _U | float, z2: _U | float
) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_between_f32(  # pyright: ignore[reportOverlappingOverload]
    model: Cosmology, z1: float, z2: float
) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_diameter_distance_between_f32(  # pyright: ignore[reportOverlappingOverload]
    model: Cosmology, z1: _U | float, z2: _U | float
) -> _U: ...
@overload
def redshift_at_comoving_distance(model: Cosmology, value: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_comoving_distance(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_comoving_distance_f32(model: Cosmology, value: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_comoving_distance_f32(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_luminosity_distance(model: Cosmology, value: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_luminosity_distance(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_luminosity_distance_f32(model: Cosmology, value: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_luminosity_distance_f32(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_distance_modulus(model: Cosmology, value: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_distance_modulus(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_distance_modulus_f32(model: Cosmology, value: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_distance_modulus_f32(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_lookback_time(model: Cosmology, value: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_lookback_time(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_lookback_time_f32(model: Cosmology, value: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_lookback_time_f32(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_age(model: Cosmology, value: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_age(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_age_f32(model: Cosmology, value: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def redshift_at_age_f32(model: Cosmology, value: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_factor(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_factor(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_factor_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_factor_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_rate(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_rate(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_rate_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def growth_rate_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def particle_horizon(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def particle_horizon(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def particle_horizon_f32(model: Cosmology, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def particle_horizon_f32(model: Cosmology, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sound_horizon(model: Cosmology, ob0: float, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sound_horizon(model: Cosmology, ob0: _U | float, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sound_horizon_f32(model: Cosmology, ob0: float, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sound_horizon_f32(model: Cosmology, ob0: _U | float, z: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_between(model: Cosmology, z1: float, z2: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_between(model: Cosmology, z1: _U | float, z2: _U | float) -> _U: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_between_f32(model: Cosmology, z1: float, z2: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def comoving_volume_between_f32(model: Cosmology, z1: _U | float, z2: _U | float) -> _U: ...
def power_spectrum_eh98(
    model: Cosmology,
    k: float,
    z: float,
    n_s: float,
    amplitude: float,
    omega_b: float,
    t_cmb: float,
) -> float: ...
def power_spectrum_eh98_f32(
    model: Cosmology,
    k: float,
    z: float,
    n_s: float,
    amplitude: float,
    omega_b: float,
    t_cmb: float,
) -> float: ...
def sigma8_from_amplitude(
    model: Cosmology, n_s: float, amplitude: float, omega_b: float, t_cmb: float
) -> float: ...
def sigma8_from_amplitude_f32(
    model: Cosmology, n_s: float, amplitude: float, omega_b: float, t_cmb: float
) -> float: ...
def amplitude_from_sigma8(
    model: Cosmology, n_s: float, sigma8: float, omega_b: float, t_cmb: float
) -> float: ...
def amplitude_from_sigma8_f32(
    model: Cosmology, n_s: float, sigma8: float, omega_b: float, t_cmb: float
) -> float: ...
def transfer_eh98(k: float, omega_m: float, omega_b: float, h: float, t_cmb: float) -> float: ...
def transfer_eh98_f32(
    k: float, omega_m: float, omega_b: float, h: float, t_cmb: float
) -> float: ...
def transfer_eh98_nowiggle(
    k: float, omega_m: float, omega_b: float, h: float, t_cmb: float
) -> float: ...
def transfer_eh98_nowiggle_f32(
    k: float, omega_m: float, omega_b: float, h: float, t_cmb: float
) -> float: ...
def recombination_redshift_hs96(baryon_h2: float, matter_h2: float) -> float: ...
def recombination_redshift_hs96_f32(baryon_h2: float, matter_h2: float) -> float: ...
def drag_redshift_eh98(baryon_h2: float, matter_h2: float) -> float: ...
def drag_redshift_eh98_f32(baryon_h2: float, matter_h2: float) -> float: ...
def proper_kpc_per_arcsec(model: Cosmology, z: float) -> float: ...
def proper_kpc_per_arcsec_f32(model: Cosmology, z: float) -> float: ...
def lookback_time_between(model: Cosmology, z1: float, z2: float) -> float: ...
def lookback_time_between_f32(model: Cosmology, z1: float, z2: float) -> float: ...
def survey_comoving_volume(model: Cosmology, z1: float, z2: float, area_deg2: float) -> float: ...
def survey_comoving_volume_f32(
    model: Cosmology, z1: float, z2: float, area_deg2: float
) -> float: ...
def virial_overdensity_bn98(model: Cosmology, z: float) -> float: ...
def virial_overdensity_bn98_f32(model: Cosmology, z: float) -> float: ...
def halo_radius_kpc(model: Cosmology, z: float, mass_msun: float, overdensity: float) -> float: ...
def halo_radius_kpc_f32(
    model: Cosmology, z: float, mass_msun: float, overdensity: float
) -> float: ...
def halo_mass_msun(model: Cosmology, z: float, radius_kpc: float, overdensity: float) -> float: ...
def halo_mass_msun_f32(
    model: Cosmology, z: float, radius_kpc: float, overdensity: float
) -> float: ...
def nfw_density_msun_kpc3(
    mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float
) -> float: ...
def nfw_density_msun_kpc3_f32(
    mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float
) -> float: ...
def nfw_enclosed_mass_msun(
    mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float
) -> float: ...
def nfw_enclosed_mass_msun_f32(
    mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float
) -> float: ...
def nfw_circular_velocity_km_s(
    mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float
) -> float: ...
def nfw_circular_velocity_km_s_f32(
    mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float
) -> float: ...
def nfw_potential_km2_s2(
    mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float
) -> float: ...
def nfw_potential_km2_s2_f32(
    mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float
) -> float: ...
def nfw_convert_concentration(
    concentration: float, overdensity_from: float, overdensity_to: float
) -> float: ...
def nfw_convert_concentration_f32(
    concentration: float, overdensity_from: float, overdensity_to: float
) -> float: ...
def halo_concentration(key: str, mass_msun_per_h: float, z: float) -> float: ...
def halo_concentration_f32(key: str, mass_msun_per_h: float, z: float) -> float: ...
def halo_multiplicity(key: str, sigma: float, z: float) -> float: ...
def halo_multiplicity_f32(key: str, sigma: float, z: float) -> float: ...
def luminosity_erg_s(model: Cosmology, z: float, flux_erg_s_cm2: float) -> float: ...
def flux_erg_s_cm2(model: Cosmology, z: float, luminosity_erg_s: float) -> float: ...
def band_luminosity_erg_s(
    model: Cosmology, z: float, flux_erg_s_cm2: float, photon_index: float
) -> float: ...
def cosmology_set_keys() -> list[str]: ...
def cosmology_set(
    key: str,
) -> dict[str, str | tuple[float, float, float] | float | None]: ...
def cosmology_from_set(key: str, *, use_radiation: bool = True) -> Cosmology: ...
