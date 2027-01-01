import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

await test("Given the assigned C functions, when Excel coverage is read, then each has an explicit technical disposition", (): void => {
  const coverage = readFileSync(
    new URL("../../docs/language-coverage.md", import.meta.url),
    "utf8",
  );
  const names = [
    "set_count",
    "set_key",
    "set_values_of",
    "settings_age",
    "settings_angular_diameter_distance",
    "settings_apply_yaml",
    "settings_comoving_distance",
    "settings_cosmology",
    "settings_default",
    "settings_distance_modulus",
    "settings_fingerprint",
    "settings_get",
    "settings_halo_concentration",
    "settings_halo_mass_msun",
    "settings_halo_multiplicity",
    "settings_halo_radius_kpc",
    "settings_info",
    "settings_info_count",
    "settings_lookback_time",
    "settings_luminosity_distance",
    "settings_luminosity_erg_s",
    "settings_proper_kpc_per_arcsec",
    "settings_set",
    "settings_set_named",
    "settings_set_with_sd",
    "settings_validate",
    "settings_yaml",
  ];
  for (const name of names) {
    const row = coverage.split("\n").find((line) => line.startsWith(`| excel | ${name} | `));
    assert.ok(row, `missing technical reason for ${name}`);
    assert.doesNotMatch(row, /later|not yet|to do/iu);
  }
});

await test("Given a named set, when converted with either radiation flag, then its model range replays the wrapper and existing data", async (): Promise<void> => {
  const { load } = await import("../../wasm/js/cosmo.js");
  const { setEngine } = await import("../src/engine.ts");
  const functions = await import("../src/functions.ts");
  const { set_params } = await import("../src/sets.ts");
  const path = process.env.RICEMATH_COSMO_WASM;
  assert.ok(path, "RICEMATH_COSMO_WASM is not set");
  const module = await load(readFileSync(path));
  setEngine(module);
  const key = "planck2018_ttteee_lowe_lensing";
  const set = module.f64.cosmologySet(key);
  for (const radiation of [0, 1, -1, 2]) {
    const range = set_params(key, radiation);
    const params = functions.cosmology(range);
    const t = radiation === 0 ? 0 : set.tCmb0;
    const n = radiation === 0 ? 0 : set.nEff;
    const model = module.f64.model({ flat: true, h0: set.h0, om0: set.om0, tCmb0: t, nEff: n });
    assert.deepEqual(range, [[model.h0, model.om0, model.ode0, t, n, 0, -1, 0, 0]]);
    const data = readFileSync(new URL("../../tests/data/growth.tsv", import.meta.url), "utf8");
    let count = 0;
    for (const line of data.split("\n")) {
      if (!line.startsWith("growth_factor\t")) continue;
      const z = Number(line.split("\t")[2]);
      if (Number.isFinite(z) && z >= 0) {
        assert.equal(functions.comoving_distance(range, z), module.f64.comovingDistance(params, z));
      } else {
        assert.throws(() => functions.comoving_distance(range, z), /^Error: #NUM! z:/);
      }
      count++;
    }
    assert.ok(count > 0);
  }
  assert.throws(() => set_params("none", 0), /^Error: #NUM! /);
  for (const flag of [0.5, NaN, Infinity]) {
    assert.throws(() => set_params(key, flag), /^Error: #NUM! use_radiation:/);
  }
});
