import { load } from "../../wasm/js/cosmo.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  OMEGA_MATTER: functions.omega_matter,
  OMEGA_DARK_ENERGY: functions.omega_dark_energy,
  OMEGA_PHOTON: functions.omega_photon,
  OMEGA_NEUTRINO: functions.omega_neutrino,
  OMEGA_CURVATURE: functions.omega_curvature,
  CRITICAL_DENSITY: functions.critical_density,
  DARK_ENERGY_DENSITY_SCALE: functions.dark_energy_density_scale,
  DARK_ENERGY_W: functions.dark_energy_w,
  GROWTH_FACTOR: functions.growth_factor,
  GROWTH_RATE: functions.growth_rate,
  COMOVING_DISTANCE: functions.comoving_distance,
  LUMINOSITY_DISTANCE: functions.luminosity_distance,
  ANGULAR_DIAMETER_DISTANCE: functions.angular_diameter_distance,
  E_FUNCTION: functions.e_function,
  INV_E_FUNCTION: functions.inv_e_function,
  HUBBLE_PARAMETER: functions.hubble_parameter,
  REDSHIFT_AT_COMOVING_DISTANCE: functions.redshift_at_comoving_distance,
  REDSHIFT_AT_LUMINOSITY_DISTANCE: functions.redshift_at_luminosity_distance,
  REDSHIFT_AT_DISTANCE_MODULUS: functions.redshift_at_distance_modulus,
  DISTANCE_MODULUS: functions.distance_modulus,
  PROPER_KPC_PER_ARCMIN: functions.proper_kpc_per_arcmin,
  COMOVING_KPC_PER_ARCMIN: functions.comoving_kpc_per_arcmin,
  HUBBLE_TIME: functions.hubble_time,
  LOOKBACK_TIME: functions.lookback_time,
  AGE: functions.age,
  REDSHIFT_AT_LOOKBACK_TIME: functions.redshift_at_lookback_time,
  REDSHIFT_AT_AGE: functions.redshift_at_age,
  HUBBLE_DISTANCE: functions.hubble_distance,
  TRANSVERSE_COMOVING_DISTANCE: functions.transverse_comoving_distance,
  COMOVING_DISTANCE_BETWEEN: functions.comoving_distance_between,
  ANGULAR_DIAMETER_DISTANCE_BETWEEN: functions.angular_diameter_distance_between,
  PARTICLE_HORIZON: functions.particle_horizon,
  SOUND_HORIZON: functions.sound_horizon,
  COMOVING_VOLUME: functions.comoving_volume,
  COMOVING_VOLUME_BETWEEN: functions.comoving_volume_between,
  DIFFERENTIAL_COMOVING_VOLUME: functions.differential_comoving_volume,
  TRANSFER_EH98: functions.transfer_eh98,
  TRANSFER_EH98_NOWIGGLE: functions.transfer_eh98_nowiggle,
  RECOMBINATION_REDSHIFT_HS96: functions.recombination_redshift_hs96,
  DRAG_REDSHIFT_EH98: functions.drag_redshift_eh98,
  POWER_SPECTRUM_EH98: functions.power_spectrum_eh98,
  SIGMA8_FROM_AMPLITUDE: functions.sigma8_from_amplitude,
  AMPLITUDE_FROM_SIGMA8: functions.amplitude_from_sigma8,
  MODEL: functions.model,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_cosmo_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
