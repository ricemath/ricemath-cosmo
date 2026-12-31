/**
 * Model inputs. Missing numeric fields default to zero.
 * @typedef {Object} Params
 * @property {boolean} [flat=true]
 * @property {number} [h0]
 * @property {number} [om0]
 * @property {number} [ode0] Used only when flat is false.
 * @property {number} [tCmb0=0] Temperature in K.
 * @property {number} [nEff=0]
 * @property {"lambda"|"w"|"w0wa"} [darkEnergy="lambda"]
 * @property {number} [w] Constant w.
 * @property {number} [w0]
 * @property {number} [wa]
 */
/** @typedef {Object<string, Function>} Functions Named functions and the raw call method. */
/**
 * The module exports that this wrapper uses.
 * @typedef {{
 *   memory: WebAssembly.Memory,
 *   rm_cosmo_wasm_version: () => number,
 *   rm_cosmo_wasm_function_count: () => number,
 *   rm_cosmo_wasm_function_name: (index: number) => number,
 *   rm_cosmo_wasm_status_name: (status: number) => number,
 *   rm_cosmo_wasm_args: (count: number) => number,
 *   rm_cosmo_wasm_error_ptr: () => number,
 *   rm_cosmo_wasm_result_len: () => number,
 *   rm_cosmo_wasm_result_ptr: () => number,
 *   rm_cosmo_wasm_call: (number: number) => number,
 *   rm_cosmo_wasm_call_f32: (number: number) => number,
 *   [name: string]: any,
 * }} CosmoExports
 */

/** Numeric status codes shared with the module. */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3,
  NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100,
  BAD_STD_DEV: 101, BAD_CORRELATION: 102, UNAVAILABLE: 103, CONFIG: 104,
});

/** Names of the model values that can be measured, in the order of the module's coordinates. */
const MODEL_KEYS = ["h0", "om0", "ode0", "tCmb0", "nEff", "w0", "wa"];
/** Model fields that can hold a record: the same, with the constant w. */
const RECORD_KEYS = [...MODEL_KEYS, "w"];
/** Names of the same coordinates in the module, for warnings. */
const isRecord = (/** @type {unknown} */ x) => typeof x === "object" && x !== null;


/** An error of config text: the kind, the line (0 for a call of set) and the byte range. */
export class ConfigError extends Error {
  /** @override */
  name = "ConfigError";
  /** @param {string} kind @param {number} line @param {number} start @param {number} end */
  constructor(kind, line, start, end) {
    super(`line ${line}: ${kind}`);
    this.kind = kind;
    this.line = line;
    this.start = start;
    this.end = end;
  }
}

/** A module error, or an invalid wrapper call. */
export class CosmoError extends Error {
  /** @override */
  name = "CosmoError";
  /**
   * @param {number} status
   * @param {string} code Module status name.
   * @param {string} [input=""] Invalid input name.
   * @param {string} [reason=""] Error reason.
   */
  constructor(status, code, input = "", reason = "") {
    super(`${code} (status ${status})${input || reason ? `: ${[input, reason].filter(Boolean).join(" ")}` : ""}`);
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/**
 * Member name, module function name, number of arguments after the model, and true when the
 * function takes no model (then the member has no params argument).
 * @type {ReadonlyArray<[string, string, number, boolean?]>}
 */
const MEMBERS = [
  ["model", "model", 0],
  ["particleHorizon", "particle_horizon", 1],
  ["soundHorizon", "sound_horizon", 2],
  ["comovingVolumeBetween", "comoving_volume_between", 2],
  ["growthFactor", "growth_factor", 1],
  ["growthRate", "growth_rate", 1],
  ["age", "age", 1],
  ["angularDiameterDistance", "angular_diameter_distance", 1],
  ["angularDiameterDistanceBetween", "angular_diameter_distance_between", 2],
  ["comovingDistance", "comoving_distance", 1],
  ["comovingDistanceBetween", "comoving_distance_between", 2],
  ["comovingKpcPerArcmin", "comoving_kpc_per_arcmin", 1],
  ["comovingVolume", "comoving_volume", 1],
  ["criticalDensity", "critical_density", 1],
  ["darkEnergyDensityScale", "dark_energy_density_scale", 1],
  ["darkEnergyW", "dark_energy_w", 1],
  ["differentialComovingVolume", "differential_comoving_volume", 1],
  ["distanceModulus", "distance_modulus", 1],
  ["eFunction", "e_function", 1],
  ["hubbleDistance", "hubble_distance", 0],
  ["hubbleParameter", "hubble_parameter", 1],
  ["hubbleTime", "hubble_time", 0],
  ["invEFunction", "inv_e_function", 1],
  ["lookbackTime", "lookback_time", 1],
  ["luminosityDistance", "luminosity_distance", 1],
  ["omegaCurvature", "omega_curvature", 1],
  ["omegaDarkEnergy", "omega_dark_energy", 1],
  ["omegaMatter", "omega_matter", 1],
  ["omegaNeutrino", "omega_neutrino", 1],
  ["omegaPhoton", "omega_photon", 1],
  ["properKpcPerArcmin", "proper_kpc_per_arcmin", 1],
  ["transverseComovingDistance", "transverse_comoving_distance", 1],
  ["redshiftAtAge", "redshift_at_age", 1],
  ["redshiftAtComovingDistance", "redshift_at_comoving_distance", 1],
  ["redshiftAtDistanceModulus", "redshift_at_distance_modulus", 1],
  ["redshiftAtLookbackTime", "redshift_at_lookback_time", 1],
  ["redshiftAtLuminosityDistance", "redshift_at_luminosity_distance", 1],
  ["transferEh98", "transfer_eh98", 5, true],
  ["transferEh98Nowiggle", "transfer_eh98_nowiggle", 5, true],
  ["recombinationRedshiftHs96", "recombination_redshift_hs96", 2, true],
  ["dragRedshiftEh98", "drag_redshift_eh98", 2, true],
  ["powerSpectrumEh98", "power_spectrum_eh98", 6],
  ["sigma8FromAmplitude", "sigma8_from_amplitude", 4],
  ["amplitudeFromSigma8", "amplitude_from_sigma8", 4],
  ["virialOverdensityBn98", "virial_overdensity_bn98", 1],
  ["haloRadiusKpc", "halo_radius_kpc", 3],
  ["haloMassMsun", "halo_mass_msun", 3],
  ["nfwDensityMsunKpc3", "nfw_density_msun_kpc3", 4, true],
  ["nfwEnclosedMassMsun", "nfw_enclosed_mass_msun", 4, true],
  ["nfwCircularVelocityKmS", "nfw_circular_velocity_km_s", 4, true],
  ["nfwPotentialKm2S2", "nfw_potential_km2_s2", 4, true],
  ["nfwConvertConcentration", "nfw_convert_concentration", 3, true],
  ["haloConcentration", "halo_concentration", 3, true],
  ["haloMultiplicity", "halo_multiplicity", 3, true],
  ["properKpcPerArcsec", "proper_kpc_per_arcsec", 1],
  ["lookbackTimeBetween", "lookback_time_between", 2],
  ["surveyComovingVolume", "survey_comoving_volume", 3],
  ["luminosityErgS", "luminosity_erg_s", 2],
  ["fluxErgSCm2", "flux_erg_s_cm2", 2],
  ["bandLuminosityErgS", "band_luminosity_erg_s", 3],
  ["cosmologySet", "cosmology_set", 1, true],
];

/**
 * Members whose first argument is a key of a table in the module; the table gives the index.
 * The order is the order of the key lists of the Rust crate.
 * @type {Readonly<Record<string, ReadonlyArray<string>>>}
 */
const KEYED = {
  haloConcentration: ["duffy2008_200c_full_z0_2", "duttonmaccio2014_nfw_200c", "duttonmaccio2014_nfw_vir"],
  haloMultiplicity: ["tinker2008_table2_delta200"],
  cosmologySet: ["planck2018_ttteee_lowe_lensing", "planck2018_ttteee_lowe_lensing_bao",
    "planck2015_ttteee_lowp_lensing_ext", "wmap9_ecmb_bao_h0"],
};
/** Names of the eleven values of a named parameter set, in result order. */
const SET_FIELDS = ["h0", "om0", "ode0", "obH2", "ocH2", "nS", "sigma8", "tCmb0", "nEff", "sumMNuEv", "ob0"];

/**
 * True when every argument is a number and the count is right, so the plain path applies.
 * @param {Params} params @param {any[]} args @param {number} count
 */
function allNumbers(params, args, count) {
  if (args.length !== count) return false;
  for (let i = 0; i < count; i += 1) if (typeof args[i] !== "number") return false;
  for (const key of RECORD_KEYS) if (isRecord(/** @type {any} */ (params)?.[key])) return false;
  return true;
}

const INT64_MIN = -(2n ** 63n);
const INT64_MAX = 2n ** 63n - 1n;
/** @param {bigint} a @param {bigint} b */
const gcd = (a, b) => { while (b) [a, b] = [b, a % b]; return a; };
/** @param {bigint} x */
const bitLength = (x) => x.toString(2).length;
/**
 * The nearest double of a ratio in lowest terms; ties go to even.
 * @param {bigint} num @param {bigint} den
 */
function roundedRatio(num, den) {
  const magnitude = num < 0n ? -num : num;
  const shift = Math.max(0, 66 - (bitLength(magnitude) - bitLength(den)));
  const scaled = magnitude << BigInt(shift);
  // A set low bit stands for the dropped rest, so that the conversion rounds once.
  const quotient = (scaled / den) | (scaled % den === 0n ? 0n : 1n);
  return (num < 0n ? -1 : 1) * Number(quotient) * 2 ** -shift;
}

/* number-forms:begin */
/* @generated by tools/gen_wasm_number_forms.py; do not edit. */
/**
 * Members with number forms: member, count of real arguments, count of key
 * arguments and
 * the forms (f: F32, r: Ratio, i: Integer).
 * @type {ReadonlyArray<[string, number, number, string]>}
 */
const NUMBER_FORMS = [
  ["omegaMatter", 1, 0, "fri"],
  ["omegaDarkEnergy", 1, 0, "fri"],
  ["omegaPhoton", 1, 0, "fri"],
  ["omegaNeutrino", 1, 0, "fri"],
  ["omegaCurvature", 1, 0, "fri"],
  ["criticalDensity", 1, 0, "fri"],
  ["darkEnergyDensityScale", 1, 0, "fri"],
  ["darkEnergyW", 1, 0, "fri"],
  ["growthFactor", 1, 0, "fri"],
  ["growthRate", 1, 0, "fri"],
  ["comovingDistance", 1, 0, "fri"],
  ["luminosityDistance", 1, 0, "fri"],
  ["angularDiameterDistance", 1, 0, "fri"],
  ["luminosityErgS", 2, 0, "fri"],
  ["fluxErgSCm2", 2, 0, "fri"],
  ["bandLuminosityErgS", 3, 0, "fri"],
  ["virialOverdensityBn98", 1, 0, "fri"],
  ["haloRadiusKpc", 3, 0, "fri"],
  ["haloMassMsun", 3, 0, "fri"],
  ["nfwDensityMsunKpc3", 4, 0, "fri"],
  ["nfwEnclosedMassMsun", 4, 0, "fri"],
  ["nfwCircularVelocityKmS", 4, 0, "fri"],
  ["nfwPotentialKm2S2", 4, 0, "fri"],
  ["nfwConvertConcentration", 3, 0, "fri"],
  ["haloConcentration", 2, 1, "fri"],
  ["haloMultiplicity", 2, 1, "fri"],
  ["eFunction", 1, 0, "fri"],
  ["invEFunction", 1, 0, "fri"],
  ["hubbleParameter", 1, 0, "fri"],
  ["redshiftAtComovingDistance", 1, 0, "fri"],
  ["redshiftAtLuminosityDistance", 1, 0, "fri"],
  ["redshiftAtDistanceModulus", 1, 0, "fri"],
  ["redshiftAtLookbackTime", 1, 0, "fri"],
  ["redshiftAtAge", 1, 0, "fri"],
  ["powerSpectrumEh98", 6, 0, "fri"],
  ["sigma8FromAmplitude", 4, 0, "fri"],
  ["amplitudeFromSigma8", 4, 0, "fri"],
  ["recombinationRedshiftHs96", 2, 0, "fri"],
  ["dragRedshiftEh98", 2, 0, "fri"],
  ["distanceModulus", 1, 0, "fri"],
  ["properKpcPerArcmin", 1, 0, "fri"],
  ["properKpcPerArcsec", 1, 0, "fri"],
  ["comovingKpcPerArcmin", 1, 0, "fri"],
  ["hubbleTime", 0, 0, "f"],
  ["lookbackTime", 1, 0, "fri"],
  ["lookbackTimeBetween", 2, 0, "fri"],
  ["age", 1, 0, "fri"],
  ["transferEh98", 5, 0, "fri"],
  ["transferEh98Nowiggle", 5, 0, "fri"],
  ["hubbleDistance", 0, 0, "f"],
  ["transverseComovingDistance", 1, 0, "fri"],
  ["comovingDistanceBetween", 2, 0, "fri"],
  ["angularDiameterDistanceBetween", 2, 0, "fri"],
  ["particleHorizon", 1, 0, "fri"],
  ["soundHorizon", 2, 0, "fri"],
  ["surveyComovingVolume", 3, 0, "fri"],
  ["comovingVolume", 1, 0, "fri"],
  ["comovingVolumeBetween", 2, 0, "fri"],
  ["differentialComovingVolume", 1, 0, "fri"],
];
/* number-forms:end */
/** File name of the module that the npm package holds next to this file. */
const PACKAGED_WASM = "cosmo.wasm";

/**
 * Read the packaged module: node:fs in Node (file: URL), fetch in a browser.
 * @returns {Promise<BufferSource>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  if (url.protocol === "file:") {
    // Specifiers in variables: the wrapper is also typed and used without the Node types.
    const fsModule = "node:fs/promises";
    const urlModule = "node:url";
    const { readFile } = await import(fsModule);
    const { fileURLToPath } = await import(urlModule);
    return /** @type {BufferSource} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate caller-supplied bytes or a compiled module without imports.
 * With no argument, load the module file packaged next to this file.
 * @param {BufferSource|WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports,
 * functionNames: ReadonlyArray<string>, Settings: Function, f64: Functions, f32: Functions}>}
 */
export async function load(source) {
  const input = source === undefined ? await packagedBytes() : source;
  const loaded = /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */ (
    await WebAssembly.instantiate(input, {}));
  const exports = /** @type {CosmoExports} */ (/** @type {unknown} */ (
    (loaded instanceof WebAssembly.Instance ? loaded : loaded.instance).exports));
  const decoder = new TextDecoder();
  /** @param {number} address @param {number} [length] */
  const text = (address, length) => {
    const bytes = new Uint8Array(exports.memory.buffer, address, length);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  const version = text(exports.rm_cosmo_wasm_version());
  const functionNames = Object.freeze(Array.from(
    { length: exports.rm_cosmo_wasm_function_count() },
    (_, i) => text(exports.rm_cosmo_wasm_function_name(i)),
  ));
  const badCallCode = text(exports.rm_cosmo_wasm_status_name(STATUS.BAD_CALL));
  /** @param {string} input @param {string} reason */
  const badCall = (input, reason) => new CosmoError(STATUS.BAD_CALL, badCallCode, input, reason);
  /**
   * One measured input: a number, or a plain { value, stdDev } record.
   * @param {unknown} x @param {string} input
   * @returns {[number, number]}
   */
  const measured = (x, input) => {
    if (typeof x === "number") return [x, 0];
    if (x === undefined) return [0, 0];
    if (!isRecord(x)) throw badCall(input, "must be a number or { value, stdDev }");
    const record = /** @type {Record<string, unknown>} */ (x);
    const proto = Object.getPrototypeOf(x);
    if ((proto !== Object.prototype && proto !== null)
      || "gradient" in record || "correlations" in record || "warnings" in record) {
      throw badCall(input, "an uncertain result loses its correlations; pass { value, stdDev } and a correlation matrix");
    }
    const { value, stdDev } = record;
    if (typeof value !== "number") throw badCall(input, "value must be a number");
    if (typeof stdDev !== "number" || !(stdDev >= 0) || stdDev === Infinity) {
      throw new CosmoError(STATUS.BAD_STD_DEV, text(exports.rm_cosmo_wasm_status_name(STATUS.BAD_STD_DEV)),
        "std_dev", `std_dev of ${input} is negative, infinite or NaN`);
    }
    return [value, stdDev];
  };
  /** @param {(number: number) => number} run @param {(number: number) => number} runU */
  const functions = (run, runU) => {
    /** @param {string} name @param {Params} params @param {number[]} args */
    const call = (name, params, args) => {
      const number = functionNames.indexOf(name);
      if (number < 0) throw badCall("name", "unknown function name");
      const { flat = true, darkEnergy = "lambda" } = params;
      const dark = ["lambda", "w", "w0wa"].indexOf(darkEnergy);
      if (dark < 0) throw badCall("darkEnergy", "must be lambda, w or w0wa");
      const values = [
        flat ? 0 : 1, dark, params.h0 ?? 0, params.om0 ?? 0,
        flat ? 0 : (params.ode0 ?? 0), params.tCmb0 ?? 0, params.nEff ?? 0,
        dark === 1 ? (params.w ?? 0) : dark === 2 ? (params.w0 ?? 0) : 0,
        dark === 2 ? (params.wa ?? 0) : 0, ...args,
      ];
      return send(number, values, run);
    };
    /** @param {number} number @param {number[]} values @param {(number: number) => number} runner */
    const send = (number, values, runner) => {
      const address = exports.rm_cosmo_wasm_args(values.length);
      new Float64Array(exports.memory.buffer, address, values.length).set(values);
      const status = runner(number);
      if (status !== STATUS.OK) {
        const pointer = exports.rm_cosmo_wasm_error_ptr();
        const recordedStatus = new DataView(exports.memory.buffer).getInt32(pointer, true);
        const input = text(pointer + 4, 28);
        const reason = text(pointer + 32, 96);
        const code = text(exports.rm_cosmo_wasm_status_name(recordedStatus));
        throw new CosmoError(recordedStatus, code, input, reason);
      }
      const length = exports.rm_cosmo_wasm_result_len();
      const pointer = exports.rm_cosmo_wasm_result_ptr();
      return new Float64Array(exports.memory.buffer, pointer, length).slice();
    };
    /**
     * The measured form of a member: nominal values, deviations and optional correlations.
     * @param {string} member @param {string} name @param {boolean|undefined} plain
     * @param {number} count @param {Params} params @param {any[]} args
     */
    const callMeasured = (member, name, plain, count, params, args) => {
      const number = functionNames.indexOf(name);
      let correlation;
      if (args.length === count + 1) {
        const options = args[args.length - 1];
        if (!isRecord(options) || "value" in options || !("correlation" in options)) {
          throw badCall(member, "wrong argument count");
        }
        correlation = options.correlation;
        args = args.slice(0, count);
      }
      if (args.length !== count) throw badCall(member, "wrong argument count");
      const { flat = true, darkEnergy = "lambda" } = params;
      const dark = ["lambda", "w", "w0wa"].indexOf(darkEnergy);
      if (dark < 0) throw badCall("darkEnergy", "must be lambda, w or w0wa");
      /** @type {Record<string, unknown>} */
      const p = /** @type {any} */ (params);
      const fields = plain ? [] : [
        measured(p.h0, "h0"), measured(p.om0, "om0"), measured(flat ? 0 : p.ode0, "ode0"),
        measured(p.tCmb0, "tCmb0"), measured(p.nEff, "nEff"),
        dark === 1 ? measured(p.w, "w") : dark === 2 ? measured(p.w0, "w0") : [0, 0],
        dark === 2 ? measured(p.wa, "wa") : [0, 0],
      ];
      const inputs = args.map((x, i) => measured(x, `argument ${i + 1}`));
      const all = [...fields, ...inputs];
      const n = all.length;
      /** @type {number[]} */
      let matrix = [];
      if (correlation !== undefined) {
        if (!Array.isArray(correlation) || correlation.length !== n
          || correlation.some((row) => !Array.isArray(row) || row.length !== n
            || row.some((x) => typeof x !== "number"))) {
          throw badCall("correlation", `must be a ${n} by ${n} array of numbers`);
        }
        matrix = correlation.flat();
      }
      const model = plain ? [0, 0, 0, 0, 0, 0, 0, 0, 0] : [
        flat ? 0 : 1, dark, ...fields.map((f) => f[0]),
      ];
      const values = [...model, ...inputs.map((f) => f[0]), ...all.map((f) => f[1]), ...matrix];
      const result = send(number, values, runU);
      const input = text(exports.rm_cosmo_wasm_warning_ptr(), 28);
      const warnings = input ? [{ kind: "near_limit", input }] : [];
      for (const w of warnings) globalThis.console?.warn(`${w.kind}: ${w.input}`);
      return { value: result[0], stdDev: result[1], gradient: Array.from(result.subarray(2)), warnings };
    };
    /** @type {Functions} */
    const api = { call };
    for (const [member, name, count, plain] of MEMBERS) {
      /** @param {...any} given */
      api[member] = (...given) => {
        const params = plain ? {} : /** @type {Params} */ (given[0]);
        const args = plain ? given : given.slice(1);
        const keys = KEYED[member];
        if (keys && typeof args[0] === "string") {
          // An unknown key becomes an index that no entry has, so the core reports it.
          const at = keys.indexOf(args[0]);
          args[0] = at < 0 ? 255 : at;
        }
        // The plain numeric path comes first; records are looked for only when it fails.
        if (member !== "model" && !allNumbers(params, args, count)
          && (args.some(isRecord) || (!plain && RECORD_KEYS.some((k) => isRecord(/** @type {any} */ (params)?.[k]))))) {
          return callMeasured(member, name, plain, count, params, args);
        }
        if (args.length !== count) throw badCall(member, "wrong argument count");
        const result = call(name, params, args);
        if (member === "cosmologySet") return Object.fromEntries(SET_FIELDS.map((k, i) => [k, result[i]]));
        if (member !== "model") return result[0];
        const [h0, om0, ode0, ogamma0, onu0, or0, ok0, flat] = result;
        return { h0, om0, ode0, ogamma0, onu0, or0, ok0, flat: flat !== 0 };
      };
    }
    return api;
  };
  const encoder = new TextEncoder();
  /** Settings kinds of a config text error, by the code of the module. */
  const CONFIG_KINDS = ["", "unknown key", "unknown set name", "not a finite number",
    "value outside its range", "negative standard deviation", "text outside the accepted syntax",
    "block deeper than two levels", "key occurs two times", "section occurs two times",
    "YAML outside the accepted subset"];
  /** @param {string} value */
  const putText = (value) => {
    const bytes = encoder.encode(value);
    const address = exports.rm_cosmo_wasm_text(bytes.length);
    new Uint8Array(exports.memory.buffer, address, bytes.length).set(bytes);
  };
  const outText = () => decoder.decode(new Uint8Array(exports.memory.buffer,
    exports.rm_cosmo_wasm_text_out_ptr(), exports.rm_cosmo_wasm_text_out_len()));
  /** @param {number} status */
  const check = (status) => {
    if (status === STATUS.OK) return;
    const pointer = exports.rm_cosmo_wasm_error_ptr();
    const recorded = new DataView(exports.memory.buffer).getInt32(pointer, true);
    if (recorded === STATUS.CONFIG) {
      const [kind, line, start, end] = new Uint32Array(exports.memory.buffer,
        exports.rm_cosmo_wasm_config_error_ptr(), 4);
      throw new ConfigError(CONFIG_KINDS[kind] ?? "config error", line, start, end);
    }
    throw new CosmoError(recorded, text(exports.rm_cosmo_wasm_status_name(recorded)),
      text(pointer + 4, 28), text(pointer + 32, 96));
  };
  const result0 = () => new Float64Array(exports.memory.buffer, exports.rm_cosmo_wasm_result_ptr(), 1)[0];
  /** Member names of the calls that have a settings form, and their function numbers. */
  const WITH = { age: 1, angularDiameterDistance: 2, comovingDistance: 4,
    distanceModulus: 12, lookbackTime: 18, luminosityDistance: 19 };
  /** The settings record of the module. The wrapper reads no file; give it text. */
  class Settings {
    /** The default settings. */
    constructor() { this.handle = exports.rm_cosmo_wasm_settings_new(); }
    /** @param {string} config @returns {Settings} */
    static fromYaml(config) {
      putText(config);
      check(exports.rm_cosmo_wasm_settings_from_yaml());
      return Settings.#adopt(result0());
    }
    /** @param {string} config @returns {Settings} */
    static fromEnvText(config) {
      putText(config);
      check(exports.rm_cosmo_wasm_settings_from_env_text());
      return Settings.#adopt(result0());
    }
    /** @param {number} handle */
    static #adopt(handle) {
      const made = new Settings();
      exports.rm_cosmo_wasm_settings_free(made.handle);
      made.handle = handle;
      return made;
    }
    /** @param {string} key @returns {number} */
    get(key) {
      putText(key);
      check(exports.rm_cosmo_wasm_settings_get(this.handle));
      return result0();
    }
    /** @param {string} key @param {number} value @returns {this} */
    set(key, value) {
      putText(key);
      check(exports.rm_cosmo_wasm_settings_set(this.handle, value));
      return this;
    }
    /** @param {string} key @param {string} name @returns {this} */
    setNamed(key, name) {
      putText(`${key}\0${name}`);
      check(exports.rm_cosmo_wasm_settings_set_named(this.handle));
      return this;
    }
    /** @returns {string} */
    yaml() {
      check(exports.rm_cosmo_wasm_settings_yaml(this.handle));
      return outText();
    }
    /** @returns {bigint} FNV-1a, 64 bit, of the config text. */
    fingerprint() {
      check(exports.rm_cosmo_wasm_settings_fingerprint(this.handle));
      return BigInt(`0x${outText()}`);
    }
    /**
     * A function with the model of the settings, such as "comovingDistance".
     * @param {string} member @param {number} z @returns {number}
     */
    call(member, z) {
      const number = /** @type {Record<string, number>} */ (WITH)[member];
      if (number === undefined) throw badCall(member, "function has no settings form");
      const address = exports.rm_cosmo_wasm_args(1);
      new Float64Array(exports.memory.buffer, address, 1)[0] = z;
      check(exports.rm_cosmo_wasm_call_with(this.handle, number));
      return result0();
    }
    /** Frees the record in the module. */
    free() { exports.rm_cosmo_wasm_settings_free(this.handle); }
  }
  /** @param {string} input @param {string} reason */
  const invalid = (input, reason) => new CosmoError(STATUS.INVALID_INPUT,
    text(exports.rm_cosmo_wasm_status_name(STATUS.INVALID_INPUT)), input, reason);
  /** @param {unknown} x @param {string} input @returns {number} */
  const exactInteger = (x, input) => {
    if (typeof x !== "bigint" || x < INT64_MIN || x > INT64_MAX) {
      throw invalid(input, "must be a bigint in the range of a 64-bit integer");
    }
    const value = Number(x);
    if (BigInt(value) !== x) throw invalid(input, "the integer does not fit exactly in a number");
    return value;
  };
  /** @param {unknown} x @param {string} input @returns {number} */
  const exactRatio = (x, input) => {
    if (typeof x === "bigint") return exactInteger(x, input);
    const part = /** @type {{num?: unknown, den?: unknown}} */ (x);
    if (!isRecord(x) || typeof part.num !== "bigint" || typeof part.den !== "bigint"
      || part.num < INT64_MIN || part.num > INT64_MAX || part.den < INT64_MIN || part.den > INT64_MAX) {
      throw invalid(input, "must be a bigint or { num, den } with bigint parts in the range of a 64-bit integer");
    }
    if (part.den === 0n) throw invalid(input, "the denominator must not be 0");
    const sign = part.den < 0n ? -1n : 1n;
    let num = part.num * sign;
    let den = part.den * sign;
    const common = gcd(num < 0n ? -num : num, den);
    num /= common;
    den /= common;
    return den === 1n ? exactInteger(num, input) : roundedRatio(num, den);
  };
  /** @param {unknown} x @param {string} input @returns {number} */
  const singleInput = (x, input) => {
    if (typeof x !== "number") throw badCall(input, "must be a number");
    const single = Math.fround(x);
    if (Number.isFinite(x) && !Number.isFinite(single)) throw invalid(input, "outside the range of f32");
    return single;
  };
  /**
   * Add the forms of NUMBER_FORMS to an object of members.
   * @param {Functions} api The members whose plain call runs the form.
   * @param {Functions} single The members of the single precision calls.
   */
  const addForms = (api, single) => {
    for (const [member, count, keys, forms] of NUMBER_FORMS) {
      const head = /** @type {Array<unknown>} */ (MEMBERS).find((x) => x[0] === member)?.[3] ? 0 : 1;
      const first = head + keys;
      /** @param {string} suffix @param {Functions} target @param {(x: unknown, input: string) => unknown} convert */
      const define = (suffix, target, convert) => {
        const name = member + suffix;
        api[name] = (/** @type {any[]} */ ...given) => {
          if (given.length !== first + count) throw badCall(name, "wrong argument count");
          const list = given.map((x, i) => {
            if (i >= first) return convert(x, `argument ${i - head + 1}`);
            return suffix === "F32" && head === 1 && i === 0 ? roundedModel(x) : x;
          });
          return target[member](...list);
        };
      };
      if (forms.includes("f")) {
        define("F32", single, singleInput);
        const plain = api[member + "F32"];
        api[member + "F32"] = (/** @type {any[]} */ ...given) => Math.fround(plain(...given));
      }
      if (forms.includes("r")) define("Ratio", api, exactRatio);
      if (forms.includes("i")) define("Integer", api, exactInteger);
    }
  };
  /** @param {any} model The model with each number rounded to single precision. */
  const roundedModel = (model) => Object.fromEntries(Object.entries(model ?? {}).map(
    ([key, value]) => [key, typeof value === "number" ? singleInput(value, key) : value]));
  const f64 = functions(exports.rm_cosmo_wasm_call, exports.rm_cosmo_wasm_call_u);
  const f32 = functions(exports.rm_cosmo_wasm_call_f32, exports.rm_cosmo_wasm_call_u_f32);
  addForms(f64, f32);
  addForms(f32, f32);
  return { version, exports, functionNames, Settings, f64, f32 };
}
