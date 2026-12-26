import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/cosmo.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.env.RICEMATH_COSMO_WASM;
const eps = 2 ** -52;

await test("Given tests/data/halo.tsv, when the Excel functions run, then they agree at the Rust tolerance", async (): Promise<void> => {
  assert.ok(path !== undefined && path !== "", "RICEMATH_COSMO_WASM is not set");
  setEngine(await load(readFileSync(path)));
  const rows = readFileSync(new URL("../../tests/data/halo.tsv", import.meta.url), "utf8")
    .split("\n")
    .filter((l) => l !== "" && !l.startsWith("#"))
    .slice(1)
    .map((l) => l.split("\t"));
  let n = 0;
  for (const [name = "", type, key = "", ...rest] of rows) {
    if (type !== "f64") continue;
    const a = rest.slice(0, 5).map(Number) as [number, number, number, number, number];
    const oracle = Number(rest[5]);
    const k = Number(rest[6]);
    const c = [[a[0], a[1], 1 - a[1], 0, 0, 0, 0, 0, 0]];
    let got: number;
    switch (name) {
      case "virial_overdensity_bn98":
        got = f.virial_overdensity_bn98(c, a[2]);
        break;
      case "halo_radius_kpc":
        got = f.halo_radius_kpc(c, a[2], a[3], a[4]);
        break;
      case "halo_mass_msun":
        got = f.halo_mass_msun(c, a[2], a[3], a[4]);
        break;
      case "nfw_density_msun_kpc3":
        got = f.nfw_density_msun_kpc3(a[0], a[1], a[2], a[3]);
        break;
      case "nfw_enclosed_mass_msun":
        got = f.nfw_enclosed_mass_msun(a[0], a[1], a[2], a[3]);
        break;
      case "nfw_circular_velocity_km_s":
        got = f.nfw_circular_velocity_km_s(a[0], a[1], a[2], a[3]);
        break;
      case "nfw_potential_km2_s2":
        got = f.nfw_potential_km2_s2(a[0], a[1], a[2], a[3]);
        break;
      case "nfw_convert_concentration":
        got = f.nfw_convert_concentration(a[0], a[1], a[2]);
        break;
      case "halo_concentration":
        got = f.halo_concentration(key, a[0], a[1]);
        break;
      case "halo_multiplicity":
        got = f.halo_multiplicity(key, a[0], a[1]);
        break;
      default:
        continue;
    }
    const within = Math.abs(got - oracle) <= k * eps * Math.abs(oracle);
    assert.ok(within, `${name}: ${String(got)} vs ${String(oracle)}`);
    n++;
  }
  assert.ok(n >= 60, `only ${String(n)} rows`);
});

await test("Given a named set, when read, then ob0 follows obH2 and an unknown key is #NUM!", (): void => {
  const row = f.cosmology_set("planck2018_ttteee_lowe_lensing")[0];
  assert.ok(row !== undefined);
  const [h0 = 0, , , obH2 = 0, , , , , , , ob0 = 0] = row;
  assert.ok(Math.abs(ob0 - obH2 / (h0 / 100) ** 2) <= 1e-12 * ob0);
  assert.throws(() => f.cosmology_set("none"), /^Error: #NUM! /);
});

await test("Given invalid input, when a halo function runs, then it throws #NUM! naming the input", (): void => {
  const c = [[70, 0.3, 0.7, 0, 0, 0, 0, 0, 0]];
  assert.throws(() => f.virial_overdensity_bn98(c, -1), /^Error: #NUM! z/);
  assert.throws(() => f.nfw_enclosed_mass_msun(1e12, 200, 5, -1), /^Error: #NUM! r_kpc/);
  assert.throws(() => f.halo_multiplicity("none", 1, 0), /^Error: #NUM! key/);
});
