import { CosmoError, STATUS } from "../../wasm/js/cosmo.js";
import type { Input, ParamsU, Uncertain } from "../../wasm/js/cosmo.js";
import { call, excelError } from "./engine.ts";
import { cosmology } from "./functions.ts";

/** A standard deviation cell: an empty cell counts as 0, text is refused. */
function deviation(cell: unknown): number {
  if (cell === undefined || cell === null || cell === "") return 0;
  if (typeof cell !== "number") {
    throw excelError("#VALUE!", "std_dev: a standard deviation cell must be a number");
  }
  return cell;
}
/** One measured input from a nominal value and a standard deviation cell. */
export function measured(value: number, sd: unknown): Input {
  return { value, stdDev: deviation(sd) };
}
/** The cosmology range with its standard deviation range (same cell layout, dark and kind unused). */
export function modelU(c: number[][], sd: number[][]): ParamsU {
  const p = cosmology(c);
  const s = sd.flat();
  const at = (value: number | undefined, i: number): Input | undefined =>
    value === undefined ? undefined : measured(value, s[i]);
  const out: ParamsU = { flat: p.flat, darkEnergy: p.darkEnergy };
  out.h0 = at(p.h0, 0);
  out.om0 = at(p.om0, 1);
  if (p.flat !== true) out.ode0 = at(p.ode0, 2);
  out.tCmb0 = at(p.tCmb0, 3);
  out.nEff = at(p.nEff, 4);
  if (p.darkEnergy === "w") out.w = at(p.w0, 6);
  if (p.darkEnergy === "w0wa") {
    out.w0 = at(p.w0, 6);
    out.wa = at(p.wa, 7);
  }
  return out;
}
/** Run a measured call and give the row: value, std_dev, note. */
export function row(fn: () => Uncertain): (number | string)[][] {
  return call(() => {
    try {
      const r = fn();
      return [[r.value, r.stdDev, r.warnings.map((w) => `near_limit: ${w.input}`).join("; ")]];
    } catch (error) {
      if (error instanceof CosmoError && error.status === STATUS.UNAVAILABLE) {
        throw excelError("#N/A", error.reason);
      }
      throw error;
    }
  });
}
