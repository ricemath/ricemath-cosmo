import { CosmoError, STATUS } from "../../wasm/js/cosmo.js";
import type { Params } from "../../wasm/js/cosmo.js";
import { call, engine } from "./engine.ts";

/** Range cells: h0, om0, ode0, tCmb0, nEff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved). */
export function cosmology(c: number[][]): Params {
  const [h0, om0, ode0, tCmb0, nEff, dark = 0, w0, wa, kind = 1] = c.flat();
  const darkEnergy = (["lambda", "w", "w0wa"] as const)[dark];
  if (!Number.isInteger(dark) || darkEnergy === undefined || (kind !== 0 && kind !== 1)) {
    throw new CosmoError(STATUS.INVALID_INPUT, "INVALID_INPUT", "c", "invalid model enum");
  }
  return { flat: kind === 0, h0, om0, ode0, tCmb0, nEff, darkEnergy, w: w0, w0, wa };
}
/**
 * Matter fraction of the critical density at redshift z.
 * @customfunction OMEGA_MATTER
 * @param c Cosmology range of one row: H0 (km/s/Mpc), Om0, Ode0, Tcmb0 (K, optional), Neff (optional).
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Matter density fraction (dimensionless).
 */
export function omega_matter(c: number[][], z: number): number {
  return call(() => engine().f64.omegaMatter(cosmology(c), z));
}
/**
 * Dark energy fraction of the critical density at redshift z.
 * @customfunction OMEGA_DARK_ENERGY
 * @param c Cosmology range of one row: H0 (km/s/Mpc), Om0, Ode0, Tcmb0 (K, optional), Neff (optional).
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Dark energy density fraction (dimensionless).
 */
export function omega_dark_energy(c: number[][], z: number): number {
  return call(() => engine().f64.omegaDarkEnergy(cosmology(c), z));
}
/**
 * Photon fraction of the critical density at redshift z.
 * @customfunction OMEGA_PHOTON
 * @param c Cosmology range of one row: H0 (km/s/Mpc), Om0, Ode0, Tcmb0 (K, optional), Neff (optional).
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Photon density fraction (dimensionless).
 */
export function omega_photon(c: number[][], z: number): number {
  return call(() => engine().f64.omegaPhoton(cosmology(c), z));
}
/**
 * Massless-neutrino fraction of the critical density at redshift z.
 * @customfunction OMEGA_NEUTRINO
 * @param c Cosmology range of one row: H0 (km/s/Mpc), Om0, Ode0, Tcmb0 (K, optional), Neff (optional).
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Neutrino density fraction (dimensionless).
 */
export function omega_neutrino(c: number[][], z: number): number {
  return call(() => engine().f64.omegaNeutrino(cosmology(c), z));
}
/** Curvature fraction of the critical density.
 * @customfunction OMEGA_CURVATURE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Dimensionless.
 */
export function omega_curvature(c: number[][], z: number): number {
  return call(() => engine().f64.omegaCurvature(cosmology(c), z));
}
/** Critical density at redshift z.
 * @customfunction CRITICAL_DENSITY
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns kg/m^3.
 */
export function critical_density(c: number[][], z: number): number {
  return call(() => engine().f64.criticalDensity(cosmology(c), z));
}
/** Dark energy density relative to today.
 * @customfunction DARK_ENERGY_DENSITY_SCALE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Dimensionless.
 */
export function dark_energy_density_scale(c: number[][], z: number): number {
  return call(() => engine().f64.darkEnergyDensityScale(cosmology(c), z));
}
/** Dark energy equation of state at redshift z.
 * @customfunction DARK_ENERGY_W
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Dimensionless.
 */
export function dark_energy_w(c: number[][], z: number): number {
  return call(() => engine().f64.darkEnergyW(cosmology(c), z));
}
/** Linear growing mode normalized to today; requires Lambda, no radiation and positive matter.
 * @customfunction GROWTH_FACTOR
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Dimensionless.
 */
export function growth_factor(c: number[][], z: number): number {
  return call(() => engine().f64.growthFactor(cosmology(c), z));
}
/** Logarithmic growth rate; requires Lambda, no radiation and positive matter.
 * @customfunction GROWTH_RATE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Dimensionless.
 */
export function growth_rate(c: number[][], z: number): number {
  return call(() => engine().f64.growthRate(cosmology(c), z));
}
/** Radial comoving distance from the observer.
 * @customfunction COMOVING_DISTANCE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Mpc.
 */
export function comoving_distance(c: number[][], z: number): number {
  return call(() => engine().f64.comovingDistance(cosmology(c), z));
}
/** Luminosity distance from the observer.
 * @customfunction LUMINOSITY_DISTANCE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Mpc.
 */
export function luminosity_distance(c: number[][], z: number): number {
  return call(() => engine().f64.luminosityDistance(cosmology(c), z));
}
/** Angular diameter distance from the observer.
 * @customfunction ANGULAR_DIAMETER_DISTANCE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Mpc.
 */
export function angular_diameter_distance(c: number[][], z: number): number {
  return call(() => engine().f64.angularDiameterDistance(cosmology(c), z));
}
/** Expansion relative to today, E(z) = H(z)/H0.
 * @customfunction E_FUNCTION
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Dimensionless.
 */
export function e_function(c: number[][], z: number): number {
  return call(() => engine().f64.eFunction(cosmology(c), z));
}
/** Reciprocal expansion, 1/E(z).
 * @customfunction INV_E_FUNCTION
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Dimensionless.
 */
export function inv_e_function(c: number[][], z: number): number {
  return call(() => engine().f64.invEFunction(cosmology(c), z));
}
/** Expansion rate at redshift z.
 * @customfunction HUBBLE_PARAMETER
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns km/s/Mpc.
 */
export function hubble_parameter(c: number[][], z: number): number {
  return call(() => engine().f64.hubbleParameter(cosmology(c), z));
}
/** Redshift at a radial comoving distance.
 * @customfunction REDSHIFT_AT_COMOVING_DISTANCE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param value Distance (Mpc, finite and at least 0).
 * @returns Dimensionless.
 */
export function redshift_at_comoving_distance(c: number[][], value: number): number {
  return call(() => engine().f64.redshiftAtComovingDistance(cosmology(c), value));
}
/** Redshift at a luminosity distance on its rising branch.
 * @customfunction REDSHIFT_AT_LUMINOSITY_DISTANCE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param value Distance (Mpc, finite and at least 0).
 * @returns Dimensionless.
 */
export function redshift_at_luminosity_distance(c: number[][], value: number): number {
  return call(() => engine().f64.redshiftAtLuminosityDistance(cosmology(c), value));
}
/** Redshift at a distance modulus on its rising branch.
 * @customfunction REDSHIFT_AT_DISTANCE_MODULUS
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param value Distance modulus (magnitudes, finite).
 * @returns Dimensionless.
 */
export function redshift_at_distance_modulus(c: number[][], value: number): number {
  return call(() => engine().f64.redshiftAtDistanceModulus(cosmology(c), value));
}
/** Apparent minus absolute magnitude; no finite value at z = 0.
 * @customfunction DISTANCE_MODULUS
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns magnitudes.
 */
export function distance_modulus(c: number[][], z: number): number {
  return call(() => engine().f64.distanceModulus(cosmology(c), z));
}
/** Proper length spanned by one arcminute.
 * @customfunction PROPER_KPC_PER_ARCMIN
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns kpc per arcminute.
 */
export function proper_kpc_per_arcmin(c: number[][], z: number): number {
  return call(() => engine().f64.properKpcPerArcmin(cosmology(c), z));
}
/** Comoving length spanned by one arcminute.
 * @customfunction COMOVING_KPC_PER_ARCMIN
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns kpc per arcminute.
 */
export function comoving_kpc_per_arcmin(c: number[][], z: number): number {
  return call(() => engine().f64.comovingKpcPerArcmin(cosmology(c), z));
}
/** Expansion time scale, 1/H0.
 * @customfunction HUBBLE_TIME
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @returns Gyr.
 */
export function hubble_time(c: number[][]): number {
  return call(() => engine().f64.hubbleTime(cosmology(c)));
}
/** Elapsed time since emission.
 * @customfunction LOOKBACK_TIME
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Gyr.
 */
export function lookback_time(c: number[][], z: number): number {
  return call(() => engine().f64.lookbackTime(cosmology(c), z));
}
/** Age of the universe at emission.
 * @customfunction AGE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Gyr.
 */
export function age(c: number[][], z: number): number {
  return call(() => engine().f64.age(cosmology(c), z));
}
/** Redshift at an elapsed time, searched through z = 1e12.
 * @customfunction REDSHIFT_AT_LOOKBACK_TIME
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param value Lookback time (Gyr, finite, at least 0 and below the age today).
 * @returns Dimensionless.
 */
export function redshift_at_lookback_time(c: number[][], value: number): number {
  return call(() => engine().f64.redshiftAtLookbackTime(cosmology(c), value));
}
/** Redshift at an age, searched through z = 1e12.
 * @customfunction REDSHIFT_AT_AGE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param value Age (Gyr, finite, positive and at most the age today).
 * @returns Dimensionless.
 */
export function redshift_at_age(c: number[][], value: number): number {
  return call(() => engine().f64.redshiftAtAge(cosmology(c), value));
}
/** Expansion distance scale, c/H0.
 * @customfunction HUBBLE_DISTANCE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @returns Mpc.
 */
export function hubble_distance(c: number[][]): number {
  return call(() => engine().f64.hubbleDistance(cosmology(c)));
}
/** Transverse comoving distance from the observer.
 * @customfunction TRANSVERSE_COMOVING_DISTANCE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Mpc.
 */
export function transverse_comoving_distance(c: number[][], z: number): number {
  return call(() => engine().f64.transverseComovingDistance(cosmology(c), z));
}
/** Line-of-sight comoving separation between epochs.
 * @customfunction COMOVING_DISTANCE_BETWEEN
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z1 Near redshift (dimensionless, finite and at least 0).
 * @param z2 Far redshift (dimensionless, finite and at least z1).
 * @returns Mpc.
 */
export function comoving_distance_between(c: number[][], z1: number, z2: number): number {
  return call(() => engine().f64.comovingDistanceBetween(cosmology(c), z1, z2));
}
/** Angular diameter distance seen from the nearer epoch.
 * @customfunction ANGULAR_DIAMETER_DISTANCE_BETWEEN
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z1 Near redshift (dimensionless, finite and at least 0).
 * @param z2 Far redshift (dimensionless, finite and at least z1).
 * @returns Mpc.
 */
export function angular_diameter_distance_between(c: number[][], z1: number, z2: number): number {
  return call(() => engine().f64.angularDiameterDistanceBetween(cosmology(c), z1, z2));
}
/** Comoving distance light travels from the big bang.
 * @customfunction PARTICLE_HORIZON
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Mpc.
 */
export function particle_horizon(c: number[][], z: number): number {
  return call(() => engine().f64.particleHorizon(cosmology(c), z));
}
/** Comoving photon-baryon sound horizon; requires photons.
 * @customfunction SOUND_HORIZON
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param ob0 Baryon density fraction (dimensionless, finite, 0 through om0).
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Mpc.
 */
export function sound_horizon(c: number[][], ob0: number, z: number): number {
  return call(() => engine().f64.soundHorizon(cosmology(c), ob0, z));
}
/** Whole-sky enclosed comoving volume.
 * @customfunction COMOVING_VOLUME
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Mpc^3.
 */
export function comoving_volume(c: number[][], z: number): number {
  return call(() => engine().f64.comovingVolume(cosmology(c), z));
}
/** Whole-sky comoving shell volume.
 * @customfunction COMOVING_VOLUME_BETWEEN
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z1 Near redshift (dimensionless, finite and at least 0).
 * @param z2 Far redshift (dimensionless, finite and at least z1).
 * @returns Mpc^3.
 */
export function comoving_volume_between(c: number[][], z1: number, z2: number): number {
  return call(() => engine().f64.comovingVolumeBetween(cosmology(c), z1, z2));
}
/** Comoving volume per unit redshift and solid angle.
 * @customfunction DIFFERENTIAL_COMOVING_VOLUME
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Mpc^3 per unit redshift per steradian.
 */
export function differential_comoving_volume(c: number[][], z: number): number {
  return call(() => engine().f64.differentialComovingVolume(cosmology(c), z));
}
/** Eisenstein-Hu 1998 transfer function with baryon wiggles.
 * @customfunction TRANSFER_EH98
 * @param k Wavenumber in h/Mpc (finite, positive).
 * @param omega_m Matter density fraction (finite, positive).
 * @param omega_b Baryon density fraction (finite, positive, below omega_m).
 * @param h Dimensionless Hubble constant (finite, positive).
 * @param t_cmb CMB temperature in K (finite, positive).
 * @returns Transfer function (dimensionless).
 */
export function transfer_eh98(
  k: number,
  omega_m: number,
  omega_b: number,
  h: number,
  t_cmb: number,
): number {
  return call(() => engine().f64.transferEh98(k, omega_m, omega_b, h, t_cmb));
}
/** Eisenstein-Hu 1998 transfer function without wiggles.
 * @customfunction TRANSFER_EH98_NOWIGGLE
 * @param k Wavenumber in h/Mpc (finite, positive).
 * @param omega_m Matter density fraction (finite, positive).
 * @param omega_b Baryon density fraction (finite, positive, below omega_m).
 * @param h Dimensionless Hubble constant (finite, positive).
 * @param t_cmb CMB temperature in K (finite, positive).
 * @returns Transfer function (dimensionless).
 */
export function transfer_eh98_nowiggle(
  k: number,
  omega_m: number,
  omega_b: number,
  h: number,
  t_cmb: number,
): number {
  return call(() => engine().f64.transferEh98Nowiggle(k, omega_m, omega_b, h, t_cmb));
}
/** Redshift of recombination (Hu and Sugiyama 1996 fit).
 * @customfunction RECOMBINATION_REDSHIFT_HS96
 * @param baryon_h2 Physical baryon density omega_b h^2 (finite, positive).
 * @param matter_h2 Physical matter density omega_m h^2 (finite, positive).
 * @returns Redshift (dimensionless).
 */
export function recombination_redshift_hs96(baryon_h2: number, matter_h2: number): number {
  return call(() => engine().f64.recombinationRedshiftHs96(baryon_h2, matter_h2));
}
/** Redshift of the baryon drag epoch (Eisenstein and Hu 1998 fit).
 * @customfunction DRAG_REDSHIFT_EH98
 * @param baryon_h2 Physical baryon density omega_b h^2 (finite, positive).
 * @param matter_h2 Physical matter density omega_m h^2 (finite, positive).
 * @returns Redshift (dimensionless).
 */
export function drag_redshift_eh98(baryon_h2: number, matter_h2: number): number {
  return call(() => engine().f64.dragRedshiftEh98(baryon_h2, matter_h2));
}
/** Linear matter power spectrum P(k) at redshift z.
 * @customfunction POWER_SPECTRUM_EH98
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0. Lambda without radiation.
 * @param k Wavenumber in h/Mpc (finite, positive).
 * @param z Redshift (finite, at least 0).
 * @param n_s Spectral index (finite).
 * @param amplitude Amplitude in (Mpc/h)^(3+n_s) (finite, positive).
 * @param omega_b Baryon density fraction.
 * @param t_cmb CMB temperature in K.
 * @returns Mpc^3 per h^3.
 */
export function power_spectrum_eh98(
  c: number[][],
  k: number,
  z: number,
  n_s: number,
  amplitude: number,
  omega_b: number,
  t_cmb: number,
): number {
  return call(() =>
    engine().f64.powerSpectrumEh98(cosmology(c), k, z, n_s, amplitude, omega_b, t_cmb),
  );
}
/** The sigma8 that follows from a spectrum amplitude.
 * @customfunction SIGMA8_FROM_AMPLITUDE
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0. Lambda without radiation.
 * @param n_s Spectral index (finite).
 * @param amplitude Amplitude in (Mpc/h)^(3+n_s) (finite, positive).
 * @param omega_b Baryon density fraction.
 * @param t_cmb CMB temperature in K.
 * @returns sigma8 (dimensionless).
 */
export function sigma8_from_amplitude(
  c: number[][],
  n_s: number,
  amplitude: number,
  omega_b: number,
  t_cmb: number,
): number {
  return call(() => engine().f64.sigma8FromAmplitude(cosmology(c), n_s, amplitude, omega_b, t_cmb));
}
/** The spectrum amplitude that follows from sigma8.
 * @customfunction AMPLITUDE_FROM_SIGMA8
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0. Lambda without radiation.
 * @param n_s Spectral index (finite).
 * @param sigma8 sigma8 (finite, positive).
 * @param omega_b Baryon density fraction.
 * @param t_cmb CMB temperature in K.
 * @returns Amplitude in (Mpc/h)^(3+n_s).
 */
export function amplitude_from_sigma8(
  c: number[][],
  n_s: number,
  sigma8: number,
  omega_b: number,
  t_cmb: number,
): number {
  return call(() => engine().f64.amplitudeFromSigma8(cosmology(c), n_s, sigma8, omega_b, t_cmb));
}
/** Checked model values in field order.
 * @customfunction MODEL
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @returns One row: h0 (km/s/Mpc), om0, ode0, ogamma0, onu0, or0, ok0 (dimensionless), flat (TRUE/FALSE).
 */
export function model(c: number[][]): (number | boolean)[][] {
  return call(() => {
    const m = engine().f64.model(cosmology(c));
    return [[m.h0, m.om0, m.ode0, m.ogamma0, m.onu0, m.or0, m.ok0, m.flat]];
  });
}
