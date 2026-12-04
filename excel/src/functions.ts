import type { Params } from "../../wasm/js/cosmo.js";
import { call, engine } from "./engine.ts";

/** Read a cosmology range: h0, om0, ode0, tCmb0, nEff (the last two optional), row by row. */
function cosmology(c: number[][]): Params {
  const [h0, om0, ode0, tCmb0, nEff] = c.flat();
  return { flat: false, h0, om0, ode0, tCmb0, nEff };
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
