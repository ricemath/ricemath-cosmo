export declare const STATUS: {
  readonly OK: 0; readonly INVALID_INPUT: 1; readonly NO_VALUE: 2;
  readonly NO_CONVERGENCE: 3; readonly NULL_POINTER: 4; readonly PANIC: 5;
  readonly UNKNOWN_ERROR: 6; readonly BAD_CALL: 100;
  readonly BAD_STD_DEV: 101; readonly BAD_CORRELATION: 102; readonly UNAVAILABLE: 103; readonly CONFIG: 104;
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

/** A measured input: a nominal value and a standard deviation in the same unit. */
export interface Measured {
  value: number;
  stdDev: number;
}

/** A plain number (exact) or a { value, stdDev } record. */
export type Input = number | Measured;

/** Model inputs where each numeric field can be a record. A temperature deviation is a difference. */
export interface ParamsU {
  flat?: boolean;
  h0?: Input;
  om0?: Input;
  ode0?: Input;
  tCmb0?: Input;
  nEff?: Input;
  darkEnergy?: "lambda" | "w" | "w0wa";
  w?: Input;
  w0?: Input;
  wa?: Input;
}

/** The third argument of a measured call; independent inputs when it is absent. */
export interface UncertainOptions {
  /** Row-major correlation matrix over the coordinates: the seven model values, then the arguments. */
  correlation: number[][];
}

export interface UncertainWarning {
  kind: "near_limit";
  input: string;
}

/** Result of a measured call. The gradient follows the coordinates of the correlation matrix. */
export interface Uncertain {
  value: number;
  stdDev: number;
  gradient: number[];
  warnings: UncertainWarning[];
}

export interface CosmologySetValues {
  h0: number; om0: number; ode0: number; obH2: number; ocH2: number; nS: number; sigma8: number;
  tCmb0: number; nEff: number; sumMNuEv: number; ob0: number;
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
  particleHorizon(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  soundHorizon(params: Params, ob0: number, z: number): number;
  soundHorizon(params: ParamsU, ob0: Input, z: Input, options?: UncertainOptions): Uncertain;
  comovingVolumeBetween(params: Params, z1: number, z2: number): number;
  comovingVolumeBetween(params: ParamsU, z1: Input, z2: Input, options?: UncertainOptions): Uncertain;
  growthFactor(params: Params, z: number): number;
  growthFactor(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  growthRate(params: Params, z: number): number;
  growthRate(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  /** Transfer function T(k); k in h/Mpc. Needs no model. */
  transferEh98(k: number, omegaM: number, omegaB: number, h: number, tCmb: number): number;
  transferEh98(k: Input, omegaM: Input, omegaB: Input, h: Input, tCmb: Input, options?: UncertainOptions): Uncertain;
  transferEh98Nowiggle(k: number, omegaM: number, omegaB: number, h: number, tCmb: number): number;
  transferEh98Nowiggle(k: Input, omegaM: Input, omegaB: Input, h: Input, tCmb: Input, options?: UncertainOptions): Uncertain;
  /** Redshift of recombination from omega_b h^2 and omega_m h^2. */
  recombinationRedshiftHs96(baryonH2: number, matterH2: number): number;
  recombinationRedshiftHs96(baryonH2: Input, matterH2: Input, options?: UncertainOptions): Uncertain;
  /** Redshift of the drag epoch from omega_b h^2 and omega_m h^2. */
  dragRedshiftEh98(baryonH2: number, matterH2: number): number;
  dragRedshiftEh98(baryonH2: Input, matterH2: Input, options?: UncertainOptions): Uncertain;
  /** Power spectrum in (Mpc/h)^3; k in h/Mpc. The model must be Lambda without radiation. */
  powerSpectrumEh98(params: Params, k: number, z: number, nS: number, amplitude: number, omegaB: number, tCmb: number): number;
  powerSpectrumEh98(params: ParamsU, k: Input, z: Input, nS: Input, amplitude: Input, omegaB: Input, tCmb: Input, options?: UncertainOptions): Uncertain;
  sigma8FromAmplitude(params: Params, nS: number, amplitude: number, omegaB: number, tCmb: number): number;
  sigma8FromAmplitude(params: ParamsU, nS: Input, amplitude: Input, omegaB: Input, tCmb: Input, options?: UncertainOptions): Uncertain;
  amplitudeFromSigma8(params: Params, nS: number, sigma8: number, omegaB: number, tCmb: number): number;
  amplitudeFromSigma8(params: ParamsU, nS: Input, sigma8: Input, omegaB: Input, tCmb: Input, options?: UncertainOptions): Uncertain;
  virialOverdensityBn98(params: Params, z: number): number;
  haloRadiusKpc(params: Params, z: number, massMsun: number, overdensity: number): number;
  haloMassMsun(params: Params, z: number, radiusKpc: number, overdensity: number): number;
  nfwDensityMsunKpc3(massMsun: number, radiusKpc: number, concentration: number, rKpc: number): number;
  nfwEnclosedMassMsun(massMsun: number, radiusKpc: number, concentration: number, rKpc: number): number;
  nfwCircularVelocityKmS(massMsun: number, radiusKpc: number, concentration: number, rKpc: number): number;
  nfwPotentialKm2S2(massMsun: number, radiusKpc: number, concentration: number, rKpc: number): number;
  nfwConvertConcentration(concentration: number, fromOverdensity: number, toOverdensity: number): number;
  haloConcentration(key: string, massMsunPerH: number, z: number): number;
  haloMultiplicity(key: string, sigma: number, z: number): number;
  properKpcPerArcsec(params: Params, z: number): number;
  lookbackTimeBetween(params: Params, z1: number, z2: number): number;
  surveyComovingVolume(params: Params, zLow: number, zHigh: number, areaDeg2: number): number;
  luminosityErgS(params: Params, z: number, fluxErgSCm2: number): number;
  fluxErgSCm2(params: Params, z: number, luminosityErgS: number): number;
  bandLuminosityErgS(params: Params, z: number, fluxErgSCm2: number, photonIndex: number): number;
  cosmologySet(key: string): CosmologySetValues;
  call(name: string, params: Params, args: number[]): Float64Array;
  model(params: Params): ModelValues;
  age(params: Params, z: number): number;
  age(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  angularDiameterDistance(params: Params, z: number): number;
  angularDiameterDistance(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  angularDiameterDistanceBetween(params: Params, z1: number, z2: number): number;
  angularDiameterDistanceBetween(params: ParamsU, z1: Input, z2: Input, options?: UncertainOptions): Uncertain;
  comovingDistance(params: Params, z: number): number;
  comovingDistance(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  comovingDistanceBetween(params: Params, z1: number, z2: number): number;
  comovingDistanceBetween(params: ParamsU, z1: Input, z2: Input, options?: UncertainOptions): Uncertain;
  comovingKpcPerArcmin(params: Params, z: number): number;
  comovingKpcPerArcmin(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  comovingVolume(params: Params, z: number): number;
  comovingVolume(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  criticalDensity(params: Params, z: number): number;
  criticalDensity(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  darkEnergyDensityScale(params: Params, z: number): number;
  darkEnergyDensityScale(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  darkEnergyW(params: Params, z: number): number;
  darkEnergyW(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  differentialComovingVolume(params: Params, z: number): number;
  differentialComovingVolume(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  distanceModulus(params: Params, z: number): number;
  distanceModulus(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  eFunction(params: Params, z: number): number;
  eFunction(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  hubbleDistance(params: Params): number;
  hubbleDistance(params: ParamsU, options?: UncertainOptions): Uncertain;
  hubbleParameter(params: Params, z: number): number;
  hubbleParameter(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  hubbleTime(params: Params): number;
  hubbleTime(params: ParamsU, options?: UncertainOptions): Uncertain;
  invEFunction(params: Params, z: number): number;
  invEFunction(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  lookbackTime(params: Params, z: number): number;
  lookbackTime(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  luminosityDistance(params: Params, z: number): number;
  luminosityDistance(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  omegaCurvature(params: Params, z: number): number;
  omegaCurvature(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  omegaDarkEnergy(params: Params, z: number): number;
  omegaDarkEnergy(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  omegaMatter(params: Params, z: number): number;
  omegaMatter(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  omegaNeutrino(params: Params, z: number): number;
  omegaNeutrino(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  omegaPhoton(params: Params, z: number): number;
  omegaPhoton(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  properKpcPerArcmin(params: Params, z: number): number;
  properKpcPerArcmin(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  transverseComovingDistance(params: Params, z: number): number;
  transverseComovingDistance(params: ParamsU, z: Input, options?: UncertainOptions): Uncertain;
  redshiftAtAge(params: Params, value: number): number;
  redshiftAtAge(params: ParamsU, value: Input, options?: UncertainOptions): Uncertain;
  redshiftAtComovingDistance(params: Params, value: number): number;
  redshiftAtComovingDistance(params: ParamsU, value: Input, options?: UncertainOptions): Uncertain;
  redshiftAtDistanceModulus(params: Params, value: number): number;
  redshiftAtDistanceModulus(params: ParamsU, value: Input, options?: UncertainOptions): Uncertain;
  redshiftAtLookbackTime(params: Params, value: number): number;
  redshiftAtLookbackTime(params: ParamsU, value: Input, options?: UncertainOptions): Uncertain;
  redshiftAtLuminosityDistance(params: Params, value: number): number;
  redshiftAtLuminosityDistance(params: ParamsU, value: Input, options?: UncertainOptions): Uncertain;
}

export declare class ConfigError extends Error {
  kind: string;
  /** First line is 1; 0 for a call of set. */
  line: number;
  start: number;
  end: number;
  constructor(kind: string, line: number, start: number, end: number);
}

/** Settings with cited defaults. The wrapper reads no file; give it config text. */
declare class Settings {
  constructor();
  static fromYaml(text: string): Settings;
  static fromEnvText(text: string): Settings;
  get(key: string): number;
  set(key: string, value: number): this;
  setNamed(key: string, name: string): this;
  yaml(): string;
  fingerprint(): bigint;
  /** A function with the model of the settings: age, angularDiameterDistance, comovingDistance, distanceModulus, lookbackTime or luminosityDistance. */
  call(member: string, z: number): number;
  free(): void;
}

export interface Cosmo {
  Settings: typeof Settings;
  version: string;
  exports: WebAssembly.Exports & { memory: WebAssembly.Memory };
  functionNames: ReadonlyArray<string>;
  f64: Functions;
  f32: Functions;
}

/** With no argument, loads the cosmo.wasm file packaged next to cosmo.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Cosmo>;
