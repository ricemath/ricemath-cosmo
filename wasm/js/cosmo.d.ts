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

/** An exact input: a bigint, or a ratio with bigint parts, each in the range of a 64-bit integer. */
export type Ratio = bigint | { num: bigint; den: bigint };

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
/* number-forms:begin */
// @generated by tools/gen_wasm_number_forms.py; do not edit.
  omegaMatterF32: (params: Params, z: number) => number;
  omegaMatterRatio: (params: Params, z: Ratio) => number;
  omegaMatterInteger: (params: Params, z: bigint) => number;
  omegaDarkEnergyF32: (params: Params, z: number) => number;
  omegaDarkEnergyRatio: (params: Params, z: Ratio) => number;
  omegaDarkEnergyInteger: (params: Params, z: bigint) => number;
  omegaPhotonF32: (params: Params, z: number) => number;
  omegaPhotonRatio: (params: Params, z: Ratio) => number;
  omegaPhotonInteger: (params: Params, z: bigint) => number;
  omegaNeutrinoF32: (params: Params, z: number) => number;
  omegaNeutrinoRatio: (params: Params, z: Ratio) => number;
  omegaNeutrinoInteger: (params: Params, z: bigint) => number;
  omegaCurvatureF32: (params: Params, z: number) => number;
  omegaCurvatureRatio: (params: Params, z: Ratio) => number;
  omegaCurvatureInteger: (params: Params, z: bigint) => number;
  criticalDensityF32: (params: Params, z: number) => number;
  criticalDensityRatio: (params: Params, z: Ratio) => number;
  criticalDensityInteger: (params: Params, z: bigint) => number;
  darkEnergyDensityScaleF32: (params: Params, z: number) => number;
  darkEnergyDensityScaleRatio: (params: Params, z: Ratio) => number;
  darkEnergyDensityScaleInteger: (params: Params, z: bigint) => number;
  darkEnergyWF32: (params: Params, z: number) => number;
  darkEnergyWRatio: (params: Params, z: Ratio) => number;
  darkEnergyWInteger: (params: Params, z: bigint) => number;
  growthFactorF32: (params: Params, z: number) => number;
  growthFactorRatio: (params: Params, z: Ratio) => number;
  growthFactorInteger: (params: Params, z: bigint) => number;
  growthRateF32: (params: Params, z: number) => number;
  growthRateRatio: (params: Params, z: Ratio) => number;
  growthRateInteger: (params: Params, z: bigint) => number;
  comovingDistanceF32: (params: Params, z: number) => number;
  comovingDistanceRatio: (params: Params, z: Ratio) => number;
  comovingDistanceInteger: (params: Params, z: bigint) => number;
  luminosityDistanceF32: (params: Params, z: number) => number;
  luminosityDistanceRatio: (params: Params, z: Ratio) => number;
  luminosityDistanceInteger: (params: Params, z: bigint) => number;
  angularDiameterDistanceF32: (params: Params, z: number) => number;
  angularDiameterDistanceRatio: (params: Params, z: Ratio) => number;
  angularDiameterDistanceInteger: (params: Params, z: bigint) => number;
  luminosityErgSF32: (params: Params, z: number, fluxErgSCm2: number) => number;
  luminosityErgSRatio: (params: Params, z: Ratio, fluxErgSCm2: Ratio) => number;
  luminosityErgSInteger: (params: Params, z: bigint, fluxErgSCm2: bigint) => number;
  fluxErgSCm2F32: (params: Params, z: number, luminosityErgS: number) => number;
  fluxErgSCm2Ratio: (params: Params, z: Ratio, luminosityErgS: Ratio) => number;
  fluxErgSCm2Integer: (params: Params, z: bigint, luminosityErgS: bigint) => number;
  bandLuminosityErgSF32: (params: Params, z: number, fluxErgSCm2: number, photonIndex: number) => number;
  bandLuminosityErgSRatio: (params: Params, z: Ratio, fluxErgSCm2: Ratio, photonIndex: Ratio) => number;
  bandLuminosityErgSInteger: (params: Params, z: bigint, fluxErgSCm2: bigint, photonIndex: bigint) => number;
  virialOverdensityBn98F32: (params: Params, z: number) => number;
  virialOverdensityBn98Ratio: (params: Params, z: Ratio) => number;
  virialOverdensityBn98Integer: (params: Params, z: bigint) => number;
  haloRadiusKpcF32: (params: Params, z: number, massMsun: number, overdensity: number) => number;
  haloRadiusKpcRatio: (params: Params, z: Ratio, massMsun: Ratio, overdensity: Ratio) => number;
  haloRadiusKpcInteger: (params: Params, z: bigint, massMsun: bigint, overdensity: bigint) => number;
  haloMassMsunF32: (params: Params, z: number, radiusKpc: number, overdensity: number) => number;
  haloMassMsunRatio: (params: Params, z: Ratio, radiusKpc: Ratio, overdensity: Ratio) => number;
  haloMassMsunInteger: (params: Params, z: bigint, radiusKpc: bigint, overdensity: bigint) => number;
  nfwDensityMsunKpc3F32: (massMsun: number, radiusKpc: number, concentration: number, rKpc: number) => number;
  nfwDensityMsunKpc3Ratio: (massMsun: Ratio, radiusKpc: Ratio, concentration: Ratio, rKpc: Ratio) => number;
  nfwDensityMsunKpc3Integer: (massMsun: bigint, radiusKpc: bigint, concentration: bigint, rKpc: bigint) => number;
  nfwEnclosedMassMsunF32: (massMsun: number, radiusKpc: number, concentration: number, rKpc: number) => number;
  nfwEnclosedMassMsunRatio: (massMsun: Ratio, radiusKpc: Ratio, concentration: Ratio, rKpc: Ratio) => number;
  nfwEnclosedMassMsunInteger: (massMsun: bigint, radiusKpc: bigint, concentration: bigint, rKpc: bigint) => number;
  nfwCircularVelocityKmSF32: (massMsun: number, radiusKpc: number, concentration: number, rKpc: number) => number;
  nfwCircularVelocityKmSRatio: (massMsun: Ratio, radiusKpc: Ratio, concentration: Ratio, rKpc: Ratio) => number;
  nfwCircularVelocityKmSInteger: (massMsun: bigint, radiusKpc: bigint, concentration: bigint, rKpc: bigint) => number;
  nfwPotentialKm2S2F32: (massMsun: number, radiusKpc: number, concentration: number, rKpc: number) => number;
  nfwPotentialKm2S2Ratio: (massMsun: Ratio, radiusKpc: Ratio, concentration: Ratio, rKpc: Ratio) => number;
  nfwPotentialKm2S2Integer: (massMsun: bigint, radiusKpc: bigint, concentration: bigint, rKpc: bigint) => number;
  nfwConvertConcentrationF32: (concentration: number, fromOverdensity: number, toOverdensity: number) => number;
  nfwConvertConcentrationRatio: (concentration: Ratio, fromOverdensity: Ratio, toOverdensity: Ratio) => number;
  nfwConvertConcentrationInteger: (concentration: bigint, fromOverdensity: bigint, toOverdensity: bigint) => number;
  haloConcentrationF32: (key: string, massMsunPerH: number, z: number) => number;
  haloConcentrationRatio: (key: string, massMsunPerH: Ratio, z: Ratio) => number;
  haloConcentrationInteger: (key: string, massMsunPerH: bigint, z: bigint) => number;
  haloMultiplicityF32: (key: string, sigma: number, z: number) => number;
  haloMultiplicityRatio: (key: string, sigma: Ratio, z: Ratio) => number;
  haloMultiplicityInteger: (key: string, sigma: bigint, z: bigint) => number;
  eFunctionF32: (params: Params, z: number) => number;
  eFunctionRatio: (params: Params, z: Ratio) => number;
  eFunctionInteger: (params: Params, z: bigint) => number;
  invEFunctionF32: (params: Params, z: number) => number;
  invEFunctionRatio: (params: Params, z: Ratio) => number;
  invEFunctionInteger: (params: Params, z: bigint) => number;
  hubbleParameterF32: (params: Params, z: number) => number;
  hubbleParameterRatio: (params: Params, z: Ratio) => number;
  hubbleParameterInteger: (params: Params, z: bigint) => number;
  redshiftAtComovingDistanceF32: (params: Params, value: number) => number;
  redshiftAtComovingDistanceRatio: (params: Params, value: Ratio) => number;
  redshiftAtComovingDistanceInteger: (params: Params, value: bigint) => number;
  redshiftAtLuminosityDistanceF32: (params: Params, value: number) => number;
  redshiftAtLuminosityDistanceRatio: (params: Params, value: Ratio) => number;
  redshiftAtLuminosityDistanceInteger: (params: Params, value: bigint) => number;
  redshiftAtDistanceModulusF32: (params: Params, value: number) => number;
  redshiftAtDistanceModulusRatio: (params: Params, value: Ratio) => number;
  redshiftAtDistanceModulusInteger: (params: Params, value: bigint) => number;
  redshiftAtLookbackTimeF32: (params: Params, value: number) => number;
  redshiftAtLookbackTimeRatio: (params: Params, value: Ratio) => number;
  redshiftAtLookbackTimeInteger: (params: Params, value: bigint) => number;
  redshiftAtAgeF32: (params: Params, value: number) => number;
  redshiftAtAgeRatio: (params: Params, value: Ratio) => number;
  redshiftAtAgeInteger: (params: Params, value: bigint) => number;
  powerSpectrumEh98F32: (params: Params, k: number, z: number, nS: number, amplitude: number, omegaB: number, tCmb: number) => number;
  powerSpectrumEh98Ratio: (params: Params, k: Ratio, z: Ratio, nS: Ratio, amplitude: Ratio, omegaB: Ratio, tCmb: Ratio) => number;
  powerSpectrumEh98Integer: (params: Params, k: bigint, z: bigint, nS: bigint, amplitude: bigint, omegaB: bigint, tCmb: bigint) => number;
  sigma8FromAmplitudeF32: (params: Params, nS: number, amplitude: number, omegaB: number, tCmb: number) => number;
  sigma8FromAmplitudeRatio: (params: Params, nS: Ratio, amplitude: Ratio, omegaB: Ratio, tCmb: Ratio) => number;
  sigma8FromAmplitudeInteger: (params: Params, nS: bigint, amplitude: bigint, omegaB: bigint, tCmb: bigint) => number;
  amplitudeFromSigma8F32: (params: Params, nS: number, sigma8: number, omegaB: number, tCmb: number) => number;
  amplitudeFromSigma8Ratio: (params: Params, nS: Ratio, sigma8: Ratio, omegaB: Ratio, tCmb: Ratio) => number;
  amplitudeFromSigma8Integer: (params: Params, nS: bigint, sigma8: bigint, omegaB: bigint, tCmb: bigint) => number;
  recombinationRedshiftHs96F32: (baryonH2: number, matterH2: number) => number;
  recombinationRedshiftHs96Ratio: (baryonH2: Ratio, matterH2: Ratio) => number;
  recombinationRedshiftHs96Integer: (baryonH2: bigint, matterH2: bigint) => number;
  dragRedshiftEh98F32: (baryonH2: number, matterH2: number) => number;
  dragRedshiftEh98Ratio: (baryonH2: Ratio, matterH2: Ratio) => number;
  dragRedshiftEh98Integer: (baryonH2: bigint, matterH2: bigint) => number;
  distanceModulusF32: (params: Params, z: number) => number;
  distanceModulusRatio: (params: Params, z: Ratio) => number;
  distanceModulusInteger: (params: Params, z: bigint) => number;
  properKpcPerArcminF32: (params: Params, z: number) => number;
  properKpcPerArcminRatio: (params: Params, z: Ratio) => number;
  properKpcPerArcminInteger: (params: Params, z: bigint) => number;
  properKpcPerArcsecF32: (params: Params, z: number) => number;
  properKpcPerArcsecRatio: (params: Params, z: Ratio) => number;
  properKpcPerArcsecInteger: (params: Params, z: bigint) => number;
  comovingKpcPerArcminF32: (params: Params, z: number) => number;
  comovingKpcPerArcminRatio: (params: Params, z: Ratio) => number;
  comovingKpcPerArcminInteger: (params: Params, z: bigint) => number;
  hubbleTimeF32: (params: Params) => number;
  lookbackTimeF32: (params: Params, z: number) => number;
  lookbackTimeRatio: (params: Params, z: Ratio) => number;
  lookbackTimeInteger: (params: Params, z: bigint) => number;
  lookbackTimeBetweenF32: (params: Params, z1: number, z2: number) => number;
  lookbackTimeBetweenRatio: (params: Params, z1: Ratio, z2: Ratio) => number;
  lookbackTimeBetweenInteger: (params: Params, z1: bigint, z2: bigint) => number;
  ageF32: (params: Params, z: number) => number;
  ageRatio: (params: Params, z: Ratio) => number;
  ageInteger: (params: Params, z: bigint) => number;
  transferEh98F32: (k: number, omegaM: number, omegaB: number, h: number, tCmb: number) => number;
  transferEh98Ratio: (k: Ratio, omegaM: Ratio, omegaB: Ratio, h: Ratio, tCmb: Ratio) => number;
  transferEh98Integer: (k: bigint, omegaM: bigint, omegaB: bigint, h: bigint, tCmb: bigint) => number;
  transferEh98NowiggleF32: (k: number, omegaM: number, omegaB: number, h: number, tCmb: number) => number;
  transferEh98NowiggleRatio: (k: Ratio, omegaM: Ratio, omegaB: Ratio, h: Ratio, tCmb: Ratio) => number;
  transferEh98NowiggleInteger: (k: bigint, omegaM: bigint, omegaB: bigint, h: bigint, tCmb: bigint) => number;
  hubbleDistanceF32: (params: Params) => number;
  transverseComovingDistanceF32: (params: Params, z: number) => number;
  transverseComovingDistanceRatio: (params: Params, z: Ratio) => number;
  transverseComovingDistanceInteger: (params: Params, z: bigint) => number;
  comovingDistanceBetweenF32: (params: Params, z1: number, z2: number) => number;
  comovingDistanceBetweenRatio: (params: Params, z1: Ratio, z2: Ratio) => number;
  comovingDistanceBetweenInteger: (params: Params, z1: bigint, z2: bigint) => number;
  angularDiameterDistanceBetweenF32: (params: Params, z1: number, z2: number) => number;
  angularDiameterDistanceBetweenRatio: (params: Params, z1: Ratio, z2: Ratio) => number;
  angularDiameterDistanceBetweenInteger: (params: Params, z1: bigint, z2: bigint) => number;
  particleHorizonF32: (params: Params, z: number) => number;
  particleHorizonRatio: (params: Params, z: Ratio) => number;
  particleHorizonInteger: (params: Params, z: bigint) => number;
  soundHorizonF32: (params: Params, ob0: number, z: number) => number;
  soundHorizonRatio: (params: Params, ob0: Ratio, z: Ratio) => number;
  soundHorizonInteger: (params: Params, ob0: bigint, z: bigint) => number;
  surveyComovingVolumeF32: (params: Params, zLow: number, zHigh: number, areaDeg2: number) => number;
  surveyComovingVolumeRatio: (params: Params, zLow: Ratio, zHigh: Ratio, areaDeg2: Ratio) => number;
  surveyComovingVolumeInteger: (params: Params, zLow: bigint, zHigh: bigint, areaDeg2: bigint) => number;
  comovingVolumeF32: (params: Params, z: number) => number;
  comovingVolumeRatio: (params: Params, z: Ratio) => number;
  comovingVolumeInteger: (params: Params, z: bigint) => number;
  comovingVolumeBetweenF32: (params: Params, z1: number, z2: number) => number;
  comovingVolumeBetweenRatio: (params: Params, z1: Ratio, z2: Ratio) => number;
  comovingVolumeBetweenInteger: (params: Params, z1: bigint, z2: bigint) => number;
  differentialComovingVolumeF32: (params: Params, z: number) => number;
  differentialComovingVolumeRatio: (params: Params, z: Ratio) => number;
  differentialComovingVolumeInteger: (params: Params, z: bigint) => number;
/* number-forms:end */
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
