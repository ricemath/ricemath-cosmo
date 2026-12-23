export declare const STATUS: {
  readonly OK: 0; readonly INVALID_INPUT: 1; readonly NO_VALUE: 2;
  readonly NO_CONVERGENCE: 3; readonly NULL_POINTER: 4; readonly PANIC: 5;
  readonly UNKNOWN_ERROR: 6; readonly BAD_CALL: 100;
};

export declare class CosmoError extends Error {
  name: "CosmoError";
  status: number;
  code: string;
  input: string;
  reason: string;
  constructor(status: number, code: string, input?: string, reason?: string);
}

/** Missing numeric fields default to zero; flat defaults to true. */
export interface Params {
  flat?: boolean;
  h0?: number;
  om0?: number;
  ode0?: number;
  tCmb0?: number;
  nEff?: number;
  darkEnergy?: "lambda" | "w" | "w0wa";
  w?: number;
  w0?: number;
  wa?: number;
}

export interface ModelValues {
  h0: number;
  om0: number;
  ode0: number;
  ogamma0: number;
  onu0: number;
  or0: number;
  ok0: number;
  flat: boolean;
}

export interface Functions {
  particleHorizon(params: Params, z: number): number;
  soundHorizon(params: Params, ob0: number, z: number): number;
  comovingVolumeBetween(params: Params, z1: number, z2: number): number;
  growthFactor(params: Params, z: number): number;
  growthRate(params: Params, z: number): number;
  /** Transfer function T(k); k in h/Mpc. Needs no model. */
  transferEh98(k: number, omegaM: number, omegaB: number, h: number, tCmb: number): number;
  transferEh98Nowiggle(k: number, omegaM: number, omegaB: number, h: number, tCmb: number): number;
  /** Redshift of recombination from omega_b h^2 and omega_m h^2. */
  recombinationRedshiftHs96(baryonH2: number, matterH2: number): number;
  /** Redshift of the drag epoch from omega_b h^2 and omega_m h^2. */
  dragRedshiftEh98(baryonH2: number, matterH2: number): number;
  /** Power spectrum in (Mpc/h)^3; k in h/Mpc. The model must be Lambda without radiation. */
  powerSpectrumEh98(params: Params, k: number, z: number, nS: number, amplitude: number, omegaB: number, tCmb: number): number;
  sigma8FromAmplitude(params: Params, nS: number, amplitude: number, omegaB: number, tCmb: number): number;
  amplitudeFromSigma8(params: Params, nS: number, sigma8: number, omegaB: number, tCmb: number): number;
  call(name: string, params: Params, args: number[]): Float64Array;
  model(params: Params): ModelValues;
  age(params: Params, z: number): number;
  angularDiameterDistance(params: Params, z: number): number;
  angularDiameterDistanceBetween(params: Params, z1: number, z2: number): number;
  comovingDistance(params: Params, z: number): number;
  comovingDistanceBetween(params: Params, z1: number, z2: number): number;
  comovingKpcPerArcmin(params: Params, z: number): number;
  comovingVolume(params: Params, z: number): number;
  criticalDensity(params: Params, z: number): number;
  darkEnergyDensityScale(params: Params, z: number): number;
  darkEnergyW(params: Params, z: number): number;
  differentialComovingVolume(params: Params, z: number): number;
  distanceModulus(params: Params, z: number): number;
  eFunction(params: Params, z: number): number;
  hubbleDistance(params: Params): number;
  hubbleParameter(params: Params, z: number): number;
  hubbleTime(params: Params): number;
  invEFunction(params: Params, z: number): number;
  lookbackTime(params: Params, z: number): number;
  luminosityDistance(params: Params, z: number): number;
  omegaCurvature(params: Params, z: number): number;
  omegaDarkEnergy(params: Params, z: number): number;
  omegaMatter(params: Params, z: number): number;
  omegaNeutrino(params: Params, z: number): number;
  omegaPhoton(params: Params, z: number): number;
  properKpcPerArcmin(params: Params, z: number): number;
  transverseComovingDistance(params: Params, z: number): number;
  redshiftAtAge(params: Params, value: number): number;
  redshiftAtComovingDistance(params: Params, value: number): number;
  redshiftAtDistanceModulus(params: Params, value: number): number;
  redshiftAtLookbackTime(params: Params, value: number): number;
  redshiftAtLuminosityDistance(params: Params, value: number): number;
}

export interface Cosmo {
  version: string;
  exports: WebAssembly.Exports & { memory: WebAssembly.Memory };
  functionNames: ReadonlyArray<string>;
  f64: Functions;
  f32: Functions;
}

/** With no argument, loads the cosmo.wasm file packaged next to cosmo.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Cosmo>;
