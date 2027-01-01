import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import type { Functions } from "../../wasm/js/cosmo.js";
import { load } from "../../wasm/js/cosmo.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, results, fixtures, parseResults } from "./lib/fixtures.ts";

// Excel cells use double precision numbers and cannot carry bigint or ratio objects.
// Single precision calls use the same worksheet functions with ordinary number inputs.
const numberForms = /(?:F32|Ratio|Integer)$/u;
function worksheetMembers(wrapper: Functions): string[] {
  return Object.keys(wrapper).filter(
    (name) =>
      name !== "call" &&
      !(numberForms.test(name) && Object.hasOwn(wrapper, name.replace(numberForms, ""))),
  );
}

function coverage(wrapper: Functions, bound: object): void {
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const member of worksheetMembers(wrapper)) {
    const name = member.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
    assert.ok(Object.hasOwn(bound, name), `missing custom function for wrapper member ${member}`);
    assert.equal(source.split(`@customfunction ${name.toUpperCase()}\n`).length, 2, member);
  }
}

function checkFixture(
  file: string,
  line: string,
  id: string,
  name: string,
  tables: Map<string, Map<number, Record<string, string>>>,
): void {
  if (/^(horizon|sound_horizon|volume_between)/.test(file)) {
    const lines = readFileSync(new URL(`../../tests/data/${file}`, import.meta.url), "utf8").split(
      "\n",
    );
    assert.ok(lines[Number(line) - 1]?.startsWith(`${name}\t`), id);
  } else {
    if (!tables.has(file)) tables.set(file, fixtures(file));
    const fixture = tables.get(file)?.get(Number(line));
    if (name === "model") assert.ok(fixture?.id, id);
    else assert.equal(fixture?.function, name, id);
  }
}

await test("Given a missing custom function, when coverage runs, then it names the wrapper member", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_COSMO_WASM;
  assert.ok(wasm);
  const module = await load(readFileSync(wasm));
  coverage(module.f64, functions);
  for (const suffix of ["F32", "Ratio", "Integer"]) {
    const member = `unbound${suffix}`;
    const wrapper = { ...module.f64, [member]: (): number => 0 };
    assert.throws(
      () => {
        coverage(wrapper, functions);
      },
      { message: `missing custom function for wrapper member ${member}` },
    );
  }
  for (const member of worksheetMembers(module.f64)) {
    const name = member.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
    const bound = Object.fromEntries(Object.entries(functions).filter(([key]) => key !== name));
    assert.throws(
      () => {
        coverage(module.f64, bound);
      },
      {
        message: `missing custom function for wrapper member ${member}`,
      },
    );
  }
});

// Functions with no model rows in the native transcripts.
const unreplayed = new Set([
  "band_luminosity_erg_s",
  "survey_comoving_volume",
  "virial_overdensity_bn98",
  "cosmology_set",
  "flux_erg_s_cm2",
  "halo_concentration",
  "halo_mass_msun",
  "halo_multiplicity",
  "halo_radius_kpc",
  "lookback_time_between",
  "luminosity_erg_s",
  "nfw_circular_velocity_km_s",
  "nfw_convert_concentration",
  "nfw_density_msun_kpc3",
  "nfw_enclosed_mass_msun",
  "nfw_potential_km2_s2",
  "proper_kpc_per_arcsec",
  "amplitude_from_sigma8",
  "cosmology",
  "drag_redshift_eh98",
  "power_spectrum_eh98",
  "recombination_redshift_hs96",
  "sigma8_from_amplitude",
  "transfer_eh98",
  "transfer_eh98_nowiggle",
]);

await test("Given native results, every bound function returns equal bits or an Excel error", async (): Promise<void> => {
  const path = process.env.RICEMATH_COSMO_RESULTS;
  assert.ok(path, "RICEMATH_COSMO_RESULTS is not set");
  const wasm = process.env.RICEMATH_COSMO_WASM;
  assert.ok(wasm, "RICEMATH_COSMO_WASM is not set");
  const module = await load(readFileSync(wasm));
  coverage(module.f64, functions);
  setEngine(module);
  const bound = functions as unknown as Record<
    string,
    (c: number[][], ...args: number[]) => number | (number | boolean)[][]
  >;
  const tables = new Map<string, Map<number, Record<string, string>>>();
  const seen = new Set<string>();
  let replayed = 0;
  const supplemental = parseResults(
    execFileSync(
      fileURLToPath(new URL("../../target/debug/examples/fixture_results", import.meta.url)),
      ["--excel"],
      { encoding: "utf8", timeout: 10000 },
    ),
  ).filter((row) => row.name !== "model");
  for (const row of [...results(path), ...supplemental]) {
    const fn = bound[row.name];
    assert.ok(fn, `missing custom function ${row.name}`);
    const [file, line] = row.id.split(":");
    assert.ok(file && line);
    checkFixture(file, line, row.id, row.name, tables);
    const [kind, dark, h0, om0, ode0, t, n, w0, wa, ...args] = row.args;
    assert.ok(kind !== undefined && dark !== undefined && h0 !== undefined && om0 !== undefined);
    assert.ok(
      ode0 !== undefined &&
        t !== undefined &&
        n !== undefined &&
        w0 !== undefined &&
        wa !== undefined,
    );
    const c = [[h0, om0, ode0, t, n, dark, w0, wa, kind]];
    if (row.status === 0) {
      const value = fn(c, ...args);
      const values = typeof value === "number" ? [value] : value.flat().map(Number);
      assert.equal(values.map(bits).join(","), row.value, row.id);
    } else {
      const code = row.status === 1 || row.status === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        () => fn(c, ...args),
        (error: unknown): boolean => {
          assert.ok(error instanceof Error);
          assert.ok(error.message.startsWith(`${code} `), row.id);
          if (row.input !== undefined) assert.ok(error.message.includes(`${row.input}:`), row.id);
          return true;
        },
      );
    }
    seen.add(row.name);
    replayed++;
  }
  // These functions take no model rows in the native transcripts; the wasm tests, excel/tests/halo.test.ts and the document lines check them.
  assert.deepEqual(
    [...seen].sort(),
    Object.keys(functions)
      .filter((name) => !unreplayed.has(name))
      .sort(),
  );
  assert.ok(replayed > 0);
  console.log(`Excel replay: ${String(replayed)} f64 rows with equal bits or mapped errors`);
});

await test("Given optional model codes, reject invalid enums and read ranges row by row", (): void => {
  const row = [[70, 0.3, 0.7, 0, 0, 0, 0, 0, 1]];
  assert.equal(
    bits(functions.e_function([row[0]?.slice(0, 3) ?? [], row[0]?.slice(3) ?? []], 1)),
    bits(functions.e_function(row, 1)),
  );
  for (const index of [5, 8]) {
    for (const value of [-1, 0.5, NaN, Infinity, 3]) {
      const cells = row.flat();
      cells[index] = value;
      assert.throws(() => functions.e_function([cells], 0), /^Error: #NUM! c:/);
    }
  }
});
