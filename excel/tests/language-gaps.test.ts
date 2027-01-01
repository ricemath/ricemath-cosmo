import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

await test("Given the assigned C functions, when Excel coverage is read, then each has an explicit technical disposition", (): void => {
  const coverage = readFileSync(new URL("../../docs/language-coverage.md", import.meta.url), "utf8");
  const names = [
    "set_count", "set_key", "set_values_of",
    "settings_age", "settings_angular_diameter_distance", "settings_apply_yaml",
    "settings_comoving_distance", "settings_cosmology", "settings_default",
    "settings_distance_modulus", "settings_fingerprint", "settings_get",
    "settings_halo_concentration", "settings_halo_mass_msun", "settings_halo_multiplicity",
    "settings_halo_radius_kpc", "settings_info", "settings_info_count", "settings_lookback_time",
    "settings_luminosity_distance", "settings_luminosity_erg_s", "settings_proper_kpc_per_arcsec",
    "settings_set", "settings_set_named", "settings_set_with_sd", "settings_validate", "settings_yaml",
  ];
  for (const name of names) {
    const row = coverage.split("\n").find((line) => line.startsWith(`| excel | ${name} | `));
    assert.ok(row, `missing technical reason for ${name}`);
    assert.doesNotMatch(row, /later|not yet|to do/iu);
  }
});
