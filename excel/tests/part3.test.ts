import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { before, test } from "node:test";
import { load } from "../../wasm/js/cosmo.js";
import type { Cosmo, Params } from "../../wasm/js/cosmo.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

const names = [
  "proper_kpc_per_arcmin",
  "comoving_kpc_per_arcmin",
  "hubble_time",
  "lookback_time",
  "age",
  "redshift_at_lookback_time",
  "redshift_at_age",
  "hubble_distance",
  "transverse_comoving_distance",
  "comoving_distance_between",
  "angular_diameter_distance_between",
  "particle_horizon",
  "sound_horizon",
  "comoving_volume",
  "comoving_volume_between",
  "differential_comoving_volume",
];
const bound = functions as Record<
  string,
  (c: number[][], ...args: number[]) => number | (number | boolean)[][]
>;
function invoke(name: string, c: number[][], ...args: number[]): number {
  const fn = bound[name];
  assert.ok(fn, `missing custom function ${name}`);
  const value = fn(c, ...args);
  assert.equal(typeof value, "number", name);
  assert.ok(typeof value === "number");
  return value;
}

let module: Cosmo;
before(async (): Promise<void> => {
  const path = process.env.RICEMATH_COSMO_WASM;
  assert.ok(path, "RICEMATH_COSMO_WASM is not set");
  module = await load(readFileSync(path));
  setEngine(module);
});

await test("Given part 3 functions, when called with two valid inputs, then wrapper bits match", (): void => {
  for (const name of names)
    assert.equal(typeof bound[name], "function", `missing custom function ${name}`);
  const wrapper = module.f64 as unknown as Record<string, (c: Params, ...args: number[]) => number>;
  for (const flat of [true, false]) {
    const c = [[70, 0.3, 0.6, 2.725, 3.046, 0, 0, 0, flat ? 0 : 1]];
    const params = { flat, h0: 70, om0: 0.3, ode0: 0.6, tCmb0: 2.725, nEff: 3.046 };
    for (const name of names) {
      const member = name.replace(/_([a-z])/g, (_, letter: string) => letter.toUpperCase());
      const args = name.endsWith("_between")
        ? [0.25, 1]
        : name === "sound_horizon"
          ? [0.049, 1100]
          : name === "hubble_time" || name === "hubble_distance"
            ? []
            : [flat ? 1 : 2];
      const fn = wrapper[member];
      assert.ok(fn, member);
      assert.equal(bits(invoke(name, c, ...args)), bits(fn(params, ...args)), name);
    }
  }
});

await test("Given invalid inputs in each module, when called, then Excel errors name the input", (): void => {
  const c = [[70, 0.3, 0.7, 2.725, 3.046]];
  for (const name of [
    "proper_kpc_per_arcmin",
    "lookback_time",
    "redshift_at_age",
    "particle_horizon",
    "comoving_volume",
  ]) {
    for (const value of [-1, NaN, Infinity]) {
      assert.throws(() => invoke(name, c, value), /^Error: #NUM! (z|value):/, name);
    }
  }
  for (const name of [
    "comoving_distance_between",
    "angular_diameter_distance_between",
    "comoving_volume_between",
  ]) {
    assert.throws(() => invoke(name, c, 2, 1), /^Error: #NUM! z2:/, name);
    assert.equal(bits(invoke(name, c, 1, 1)), bits(0), name);
  }
  assert.throws(() => invoke("sound_horizon", c, 0.4, 1100), /^Error: #NUM! ob0:/);
  assert.throws(() => invoke("sound_horizon", [[70, 0.3, 0.7]], 0.049, 1100), /^Error: #NUM!/);
  assert.throws(() => invoke("hubble_time", [[-70, 0.3, 0.7]]), /^Error: #NUM! h0:/);
});
