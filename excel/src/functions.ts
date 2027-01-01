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
/** Virial overdensity of a halo in the Bryan and Norman 1998 fit.
 * @customfunction VIRIAL_OVERDENSITY_BN98
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Overdensity relative to the critical density (dimensionless).
 */
export function virial_overdensity_bn98(c: number[][], z: number): number {
  return call(() => engine().f64.virialOverdensityBn98(cosmology(c), z));
}
/** Halo radius for a mass and an overdensity.
 * @customfunction HALO_RADIUS_KPC
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @param mass_msun Halo mass in solar masses (positive).
 * @param overdensity Overdensity relative to the critical density (positive).
 * @returns Radius in kpc.
 */
export function halo_radius_kpc(
  c: number[][],
  z: number,
  mass_msun: number,
  overdensity: number,
): number {
  return call(() => engine().f64.haloRadiusKpc(cosmology(c), z, mass_msun, overdensity));
}
/** Halo mass for a radius and an overdensity.
 * @customfunction HALO_MASS_MSUN
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @param radius_kpc Halo radius in kpc (positive).
 * @param overdensity Overdensity relative to the critical density (positive).
 * @returns Mass in solar masses.
 */
export function halo_mass_msun(
  c: number[][],
  z: number,
  radius_kpc: number,
  overdensity: number,
): number {
  return call(() => engine().f64.haloMassMsun(cosmology(c), z, radius_kpc, overdensity));
}
/** NFW density at a radius.
 * @customfunction NFW_DENSITY_MSUN_KPC3
 * @param mass_msun Halo mass in solar masses (positive).
 * @param radius_kpc Halo radius in kpc (positive).
 * @param concentration NFW concentration (positive).
 * @param r_kpc Radius of the point in kpc (positive).
 * @returns Density in solar masses per kpc cubed.
 */
export function nfw_density_msun_kpc3(
  mass_msun: number,
  radius_kpc: number,
  concentration: number,
  r_kpc: number,
): number {
  return call(() => engine().f64.nfwDensityMsunKpc3(mass_msun, radius_kpc, concentration, r_kpc));
}
/** NFW mass inside a radius.
 * @customfunction NFW_ENCLOSED_MASS_MSUN
 * @param mass_msun Halo mass in solar masses (positive).
 * @param radius_kpc Halo radius in kpc (positive).
 * @param concentration NFW concentration (positive).
 * @param r_kpc Radius of the point in kpc (nonnegative).
 * @returns Mass in solar masses.
 */
export function nfw_enclosed_mass_msun(
  mass_msun: number,
  radius_kpc: number,
  concentration: number,
  r_kpc: number,
): number {
  return call(() => engine().f64.nfwEnclosedMassMsun(mass_msun, radius_kpc, concentration, r_kpc));
}
/** NFW circular velocity at a radius.
 * @customfunction NFW_CIRCULAR_VELOCITY_KM_S
 * @param mass_msun Halo mass in solar masses (positive).
 * @param radius_kpc Halo radius in kpc (positive).
 * @param concentration NFW concentration (positive).
 * @param r_kpc Radius of the point in kpc (positive).
 * @returns Speed in km/s.
 */
export function nfw_circular_velocity_km_s(
  mass_msun: number,
  radius_kpc: number,
  concentration: number,
  r_kpc: number,
): number {
  return call(() =>
    engine().f64.nfwCircularVelocityKmS(mass_msun, radius_kpc, concentration, r_kpc),
  );
}
/** NFW potential at a radius.
 * @customfunction NFW_POTENTIAL_KM2_S2
 * @param mass_msun Halo mass in solar masses (positive).
 * @param radius_kpc Halo radius in kpc (positive).
 * @param concentration NFW concentration (positive).
 * @param r_kpc Radius of the point in kpc (positive).
 * @returns Potential in km^2/s^2.
 */
export function nfw_potential_km2_s2(
  mass_msun: number,
  radius_kpc: number,
  concentration: number,
  r_kpc: number,
): number {
  return call(() => engine().f64.nfwPotentialKm2S2(mass_msun, radius_kpc, concentration, r_kpc));
}
/** NFW concentration for another overdensity.
 * @customfunction NFW_CONVERT_CONCENTRATION
 * @param concentration NFW concentration at the first overdensity (positive).
 * @param overdensity_from First overdensity relative to the critical density (positive).
 * @param overdensity_to Second overdensity relative to the critical density (positive).
 * @returns Concentration at the second overdensity (dimensionless).
 */
export function nfw_convert_concentration(
  concentration: number,
  overdensity_from: number,
  overdensity_to: number,
): number {
  return call(() =>
    engine().f64.nfwConvertConcentration(concentration, overdensity_from, overdensity_to),
  );
}
/** Halo concentration from a named relation.
 * @customfunction HALO_CONCENTRATION
 * @param key Relation name: duffy2008_200c_full_z0_2, duttonmaccio2014_nfw_200c or duttonmaccio2014_nfw_vir.
 * @param mass_msun_per_h Halo mass in solar masses per h (positive).
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Concentration (dimensionless).
 */
export function halo_concentration(key: string, mass_msun_per_h: number, z: number): number {
  return call(() => engine().f64.haloConcentration(key, mass_msun_per_h, z));
}
/** Halo multiplicity function f(sigma) from a named set.
 * @customfunction HALO_MULTIPLICITY
 * @param key Set name: tinker2008_table2_delta200.
 * @param sigma Mass variance sigma (positive).
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Multiplicity (dimensionless).
 */
export function halo_multiplicity(key: string, sigma: number, z: number): number {
  return call(() => engine().f64.haloMultiplicity(key, sigma, z));
}
/** Values of a named cosmological parameter set.
 * @customfunction COSMOLOGY_SET
 * @param key Set name: planck2018_ttteee_lowe_lensing, planck2018_ttteee_lowe_lensing_bao, planck2015_ttteee_lowp_lensing_ext or wmap9_ecmb_bao_h0.
 * @returns One row: h0 (km/s/Mpc), om0, ode0, obH2, ocH2, nS, sigma8, Tcmb0 (K), Neff, sum of neutrino masses (eV), ob0; a value that the set does not give is #NUM!.
 */
export function cosmology_set(key: string): number[][] {
  return call(() => {
    const s = engine().f64.cosmologySet(key);
    return [
      [s.h0, s.om0, s.ode0, s.obH2, s.ocH2, s.nS, s.sigma8, s.tCmb0, s.nEff, s.sumMNuEv, s.ob0],
    ];
  });
}
/** Proper size in kpc of one arcsecond at redshift z.
 * @customfunction PROPER_KPC_PER_ARCSEC
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and at least 0).
 * @returns Proper kpc per arcsecond.
 */
export function proper_kpc_per_arcsec(c: number[][], z: number): number {
  return call(() => engine().f64.properKpcPerArcsec(cosmology(c), z));
}
/** Time between two redshifts.
 * @customfunction LOOKBACK_TIME_BETWEEN
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z1 First redshift (dimensionless, finite and at least 0).
 * @param z2 Second redshift (dimensionless, finite and at least 0).
 * @returns Time in Gyr.
 */
export function lookback_time_between(c: number[][], z1: number, z2: number): number {
  return call(() => engine().f64.lookbackTimeBetween(cosmology(c), z1, z2));
}
/** Comoving volume of a survey between two redshifts.
 * @customfunction SURVEY_COMOVING_VOLUME
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z_low Lower redshift (dimensionless, finite and at least 0).
 * @param z_high Upper redshift (dimensionless, finite and at least z_low).
 * @param area_deg2 Sky area in square degrees (positive).
 * @returns Volume in Mpc^3.
 */
export function survey_comoving_volume(
  c: number[][],
  z_low: number,
  z_high: number,
  area_deg2: number,
): number {
  return call(() => engine().f64.surveyComovingVolume(cosmology(c), z_low, z_high, area_deg2));
}
/** Luminosity from a flux at redshift z.
 * @customfunction LUMINOSITY_ERG_S
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and greater than 0).
 * @param flux_erg_s_cm2 Flux in erg/s/cm^2 (nonnegative).
 * @returns Luminosity in erg/s.
 */
export function luminosity_erg_s(c: number[][], z: number, flux_erg_s_cm2: number): number {
  return call(() => engine().f64.luminosityErgS(cosmology(c), z, flux_erg_s_cm2));
}
/** Flux from a luminosity at redshift z.
 * @customfunction FLUX_ERG_S_CM2
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and greater than 0).
 * @param luminosity_erg_s Luminosity in erg/s (nonnegative).
 * @returns Flux in erg/s/cm^2.
 */
export function flux_erg_s_cm2(c: number[][], z: number, luminosity_erg_s: number): number {
  return call(() => engine().f64.fluxErgSCm2(cosmology(c), z, luminosity_erg_s));
}
/** Luminosity in the rest-frame band from a flux, with a K correction for a power law.
 * @customfunction BAND_LUMINOSITY_ERG_S
 * @param c Cosmology range: h0 (km/s/Mpc, positive), om0, ode0 (nonnegative), Tcmb0 (K), Neff, dark (0 Lambda, 1 w, 2 w0wa), w0, wa, kind (0 flat, 1 curved); optional after ode0.
 * @param z Redshift (dimensionless, finite and greater than 0).
 * @param flux_erg_s_cm2 Flux in erg/s/cm^2 (nonnegative).
 * @param photon_index Photon index of the power law (finite).
 * @returns Luminosity in erg/s.
 */
export function band_luminosity_erg_s(
  c: number[][],
  z: number,
  flux_erg_s_cm2: number,
  photon_index: number,
): number {
  return call(() => engine().f64.bandLuminosityErgS(cosmology(c), z, flux_erg_s_cm2, photon_index));
}

/** Flat Lambda cosmology range from a named parameter set.
 * @customfunction SET_PARAMS
 * @param key Named cosmological parameter set, as for COSMO.COSMOLOGY_SET.
 * @param use_radiation Zero omits radiation; a nonzero integer includes the set's temperature and neutrino count when both are available.
 * @returns One row accepted by cosmology functions: h0, om0, derived ode0, Tcmb0, Neff, dark=0, w0=-1, wa=0, kind=0 (flat).
 */
export function set_params(key: string, use_radiation: number): number[][] {
  return call(() => {
    if (!Number.isInteger(use_radiation)) {
      throw new CosmoError(
        STATUS.INVALID_INPUT,
        "INVALID_INPUT",
        "use_radiation",
        "expected an integer",
      );
    }
    const s = engine().f64.cosmologySet(key);
    const radiation = use_radiation !== 0 && Number.isFinite(s.tCmb0) && Number.isFinite(s.nEff);
    const t = radiation ? s.tCmb0 : 0;
    const n = radiation ? s.nEff : 0;
    const m = engine().f64.model({ flat: true, h0: s.h0, om0: s.om0, tCmb0: t, nEff: n });
    return [[m.h0, m.om0, m.ode0, t, n, 0, -1, 0, 0]];
  });
}
