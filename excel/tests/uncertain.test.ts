import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { before, test } from "node:test";
import { load } from "../../wasm/js/cosmo.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as uncertain from "../src/functions_u.ts";

type Plain = (...args: unknown[]) => number;
type WithSd = (...args: unknown[]) => (number | string)[][];
const plainTable = functions as unknown as Record<string, Plain>;
const uncertainTable = uncertain as unknown as Record<string, WithSd>;

before(async (): Promise<void> => {
  const path = process.env.RICEMATH_COSMO_WASM;
  assert.ok(path, "RICEMATH_COSMO_WASM is not set");
  setEngine(await load(readFileSync(path)));
});

const reference = readFileSync(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
)
  .split("\n")
  .filter((line) => line !== "" && !line.startsWith("#"))
  .map((line) => line.split("\t"));
const close = (got: number, want: number): boolean =>
  Math.abs(got - want) <= 1e-9 * Math.abs(want) + 1e-300 ||
  Math.abs(got - want) < 1e-12 * Math.abs(got);

await test("Given the reference table, when the _U functions run, then value bits and std_dev agree", (): void => {
  let checked = 0;
  for (const r of reference) {
    const [flat = "", kind = "", fn = ""] = r;
    const num = r.slice(3, 28).map(Number);
    const v = num.slice(0, 8);
    const s = num.slice(8, 16);
    const out = num[24] ?? Number.NaN;
    const plain = plainTable[fn];
    const withSd = uncertainTable[`${fn}_u`];
    if (plain === undefined || withSd === undefined) continue;
    if (fn === "drag_redshift_eh98" && v[3] === 0 && v[4] === 0) continue;
    let got: (number | string)[];
    let want: number;
    if (fn === "drag_redshift_eh98" || fn === "recombination_redshift_hs96") {
      got = withSd(v[0], v[1], s[0], s[1])[0] ?? [];
      want = plain(v[0], v[1]);
    } else {
      const dark = kind === "lambda" ? 0 : kind === "constant" ? 1 : 2;
      const c = [[v[0], v[1], v[2], v[3], v[4], dark, v[5], v[6], flat === "1" ? 0 : 1]];
      const sd = [[s[0], s[1], s[2], s[3], s[4], 0, s[5], s[6], 0]];
      got = withSd(c, v[7], sd, s[7])[0] ?? [];
      want = plain(c, v[7]);
    }
    assert.equal(got.length, 3, fn);
    assert.ok(Object.is(got[0], want), `${fn} value bits`);
    assert.ok(
      close(Number(got[1]), out),
      `${fn} ${kind} std_dev ${String(got[1])} vs ${String(out)}`,
    );
    assert.equal(typeof got[2], "string", fn);
    checked += 1;
  }
  assert.ok(checked >= 60, `checked ${String(checked)}`);
});

const c = [[70, 0.3, 0.7, 0, 0, 0, -1, 0, 0]];
const none = [[0, 0, 0, 0, 0, 0, 0, 0, 0]];

await test("Given empty or zero standard deviations, when a _U function runs, then std_dev is 0 and the note is empty", (): void => {
  const zero = uncertain.age_u(c, 1, none, 0);
  assert.deepEqual(zero, [[functions.age(c, 1), 0, ""]]);
  const blank = uncertain.age_u(c, 1, [["", "", "", "", "", "", "", "", ""]] as never, "" as never);
  assert.deepEqual(blank, zero);
});

await test("Given a z near its limit, when a _U function runs, then the full result has a note naming z", (): void => {
  const [[value, sd, note]] = uncertain.omega_matter_u(c, 0.05, none, 0.1) as [
    [number, number, string],
  ];
  assert.equal(value, functions.omega_matter(c, 0.05));
  assert.ok(sd > 0);
  assert.match(note, /^near_limit: z/);
});

await test("Given a bad standard deviation, when a _U function runs, then the error names std_dev", (): void => {
  for (const bad of [-1, Number.POSITIVE_INFINITY, Number.NaN]) {
    assert.throws(() => uncertain.omega_matter_u(c, 1, none, bad), /std_dev/);
  }
  assert.throws(() => uncertain.omega_matter_u(c, 1, none, "x" as never), /std_dev/);
});

await test("Given a nominal value outside its range, when a _U function runs, then it is an error as in the plain call", (): void => {
  assert.throws(() => uncertain.omega_matter_u(c, -1, none, 0.1));
  assert.throws(() => functions.omega_matter(c, -1));
});

// These functions have no _U form: the Rust crate has no propagation form for them (docs/expansion).
const noUncertainForm = new Set([
  "VIRIAL_OVERDENSITY_BN98",
  "HALO_RADIUS_KPC",
  "HALO_MASS_MSUN",
  "NFW_DENSITY_MSUN_KPC3",
  "NFW_ENCLOSED_MASS_MSUN",
  "NFW_CIRCULAR_VELOCITY_KM_S",
  "NFW_POTENTIAL_KM2_S2",
  "NFW_CONVERT_CONCENTRATION",
  "HALO_CONCENTRATION",
  "HALO_MULTIPLICITY",
  "COSMOLOGY_SET",
  "PROPER_KPC_PER_ARCSEC",
  "LOOKBACK_TIME_BETWEEN",
  "SURVEY_COMOVING_VOLUME",
  "LUMINOSITY_ERG_S",
  "FLUX_ERG_S_CM2",
  "BAND_LUMINOSITY_ERG_S",
]);

await test("Given the plain functions, when listed, then each has a _U function with the std_dev arguments", (): void => {
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/@customfunction (\w+)\n/g)]
    .map((match) => match[1] ?? "")
    .filter((id) => id !== "MODEL" && !noUncertainForm.has(id));
  assert.equal(ids.length, 43);
  for (const id of ids) {
    const fn = uncertainTable[`${id.toLowerCase()}_u`];
    assert.ok(fn !== undefined, id);
    const plain = plainTable[id.toLowerCase()];
    assert.equal(fn.length, (plain?.length ?? 0) * 2, id);
  }
});
