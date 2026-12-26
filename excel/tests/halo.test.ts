import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { before, test } from "node:test";
import { load } from "../../wasm/js/cosmo.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const rows = readFileSync(new URL("../../tests/data/halo.tsv", import.meta.url), "utf8")
  .split("\n")
  .filter((line) => line !== "" && !line.startsWith("#"))
  .slice(1)
  .map((line) => line.split("\t"));

before(async (): Promise<void> => {
  const path = process.env.RICEMATH_COSMO_WASM;
  assert.ok(path, "RICEMATH_COSMO_WASM is not set");
  setEngine(await load(readFileSync(path)));
});

await test("Given the halo reference file, when the halo functions run, then they meet the Rust tolerance", (): void => {
  let count = 0;
  for (const [f, type, key, ...rest] of rows) {
    if (type !== "f64" || f === "tinker_alpha") continue;
    const a = rest.slice(0, 5).map(Number);
    const oracle = Number(rest[5]);
    const c = [[a[0], a[1], 0, 0, 0, 0, 0, 0, 0]];
    const got = {
      virial_overdensity_bn98: () => functions.virial_overdensity_bn98(c, a[2]),
      halo_radius_kpc: () => functions.halo_radius_kpc(c, a[2], a[3], a[4]),
      halo_mass_msun: () => functions.halo_mass_msun(c, a[2], a[3], a[4]),
      nfw_density_msun_kpc3: () => functions.nfw_density_msun_kpc3(a[0], a[1], a[2], a[3]),
      nfw_enclosed_mass_msun: () => functions.nfw_enclosed_mass_msun(a[0], a[1], a[2], a[3]),
      nfw_circular_velocity_km_s: () =>
        functions.nfw_circular_velocity_km_s(a[0], a[1], a[2], a[3]),
      nfw_potential_km2_s2: () => functions.nfw_potential_km2_s2(a[0], a[1], a[2], a[3]),
      nfw_convert_concentration: () => functions.nfw_convert_concentration(a[0], a[1], a[2]),
      halo_concentration: () => functions.halo_concentration(key, a[0], a[1]),
      halo_multiplicity: () => functions.halo_multiplicity(key, a[0], a[1]),
    }[f]?.();
    assert.ok(got !== undefined, `unexpected function ${f}`);
    const bound = Number(rest[6]) * 2 ** -52 * Math.abs(oracle);
    assert.ok(Math.abs(got - oracle) <= bound, `${f} ${String(got)}`);
    count++;
  }
  assert.ok(count >= 60, `only ${String(count)} rows`);
});

await test("Given invalid inputs, when the halo functions run, then Excel errors name the input", (): void => {
  const c = [[70, 0.3, 0, 0, 0, 0, 0, 0, 0]];
  assert.throws(() => functions.virial_overdensity_bn98(c, -1), /^Error: #NUM! z:/);
  assert.throws(() => functions.halo_radius_kpc(c, 0, -1, 200), /^Error: #NUM! mass_msun:/);
  assert.throws(() => functions.nfw_enclosed_mass_msun(1e12, 200, 5, -1), /^Error: #NUM! r_kpc:/);
  assert.throws(() => functions.halo_multiplicity("none", 1, 0), /^Error: #NUM! key:/);
  assert.throws(() => functions.cosmology_set("none"), /^Error: #NUM! key:/);
  assert.throws(() => functions.proper_kpc_per_arcsec(c, -1), /^Error: #NUM! z:/);
  assert.throws(() => functions.luminosity_erg_s(c, 1, -1), /^Error: #NUM! flux_erg_s_cm2:/);
});

await test("Given a named set, when it is read, then ob0 follows from ob_h2 and h0", (): void => {
  const [row] = functions.cosmology_set("planck2018_ttteee_lowe_lensing");
  const [h0, , , obH2, , , , , , , ob0] = row;
  assert.ok(Math.abs(ob0 - obH2 / (h0 / 100) ** 2) <= 1e-12 * ob0);
});
