import { CosmoError, STATUS } from "../../wasm/js/cosmo.js";
import { call, engine } from "./engine.ts";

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
