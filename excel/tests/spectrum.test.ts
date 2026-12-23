import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { before, test } from "node:test";
import { load } from "../../wasm/js/cosmo.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const rows = (path: string): string[][] =>
  readFileSync(new URL(path, import.meta.url), "utf8")
    .split("\n")
    .filter((line) => line !== "" && !line.startsWith("#"))
    .slice(1)
    .map((line) => line.split("\t"));
const near = (got: number, oracle: number, bound: number, extra = 0): boolean =>
  Math.abs(got - oracle) <= bound * (Math.abs(oracle) + extra);

before(async (): Promise<void> => {
  const path = process.env.RICEMATH_COSMO_WASM;
  assert.ok(path, "RICEMATH_COSMO_WASM is not set");
  setEngine(await load(readFileSync(path)));
});

await test("Given the reference files, when the spectrum functions run, then they meet the Rust tolerance", (): void => {
  for (const [f, om, ob, h, tc, k, o, bound] of rows("../../tests/data/transfer_eh98.tsv")) {
    const fn = f === "transfer_eh98" ? functions.transfer_eh98 : functions.transfer_eh98_nowiggle;
    const got = fn(Number(k), Number(om), Number(ob), Number(h), Number(tc));
    assert.ok(near(got, Number(o), Number(bound), 1e-3), [f, k, got].join(" "));
  }
  for (const [f, type, wb, wm, o, , bound] of rows("../../tests/data/recombination.tsv")) {
    if (type !== "f64") continue;
    const fn =
      f === "recombination_redshift_hs96"
        ? functions.recombination_redshift_hs96
        : functions.drag_redshift_eh98;
    const got = fn(Number(wb), Number(wm));
    assert.ok(near(got, Number(o), Number(bound) * 2 ** -52), [f, got].join(" "));
  }
  for (const [f, om, ob, h, tc, ns, a1, a2, o, bound] of rows(
    "../../tests/data/power_spectrum.tsv",
  )) {
    const c = [[Number(h) * 100, Number(om), 0, 0, 0, 0, 0, 0, 0]];
    const got =
      f === "power"
        ? functions.power_spectrum_eh98(
            c,
            Number(a1),
            Number(a2),
            Number(ns),
            2.5e4,
            Number(ob),
            Number(tc),
          )
        : f === "sigma8"
          ? functions.sigma8_from_amplitude(c, Number(ns), Number(a1), Number(ob), Number(tc))
          : functions.amplitude_from_sigma8(c, Number(ns), Number(a1), Number(ob), Number(tc));
    assert.ok(near(got, Number(o), Number(bound)), [f, got].join(" "));
  }
});

await test("Given invalid inputs, when the spectrum functions run, then Excel errors name the input", (): void => {
  const c = [[70, 0.3, 0, 0, 0, 0, 0, 0, 0]];
  assert.throws(() => functions.transfer_eh98(-1, 0.3, 0.05, 0.7, 2.725), /^Error: #NUM! k:/);
  assert.throws(
    () => functions.transfer_eh98_nowiggle(-1, 0.3, 0.05, 0.7, 2.725),
    /^Error: #NUM! k:/,
  );
  assert.throws(() => functions.recombination_redshift_hs96(-1, 0.14), /^Error: #NUM! baryon_h2:/);
  assert.throws(() => functions.drag_redshift_eh98(-1, 0.14), /^Error: #NUM! baryon_h2:/);
  assert.throws(
    () => functions.power_spectrum_eh98(c, -1, 0, 1, 1, 0.05, 2.725),
    /^Error: #NUM! k:/,
  );
  assert.throws(
    () => functions.sigma8_from_amplitude(c, 1, -1, 0.05, 2.725),
    /^Error: #NUM! amplitude:/,
  );
  assert.throws(
    () => functions.amplitude_from_sigma8(c, 1, -1, 0.05, 2.725),
    /^Error: #NUM! sigma8:/,
  );
});
