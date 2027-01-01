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
 * @param c Cosmology range: h0 (k
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 22426 bytes)
