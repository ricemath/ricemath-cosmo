import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/cosmo.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, results, fixtures, parseResults } from "./lib/fixtures.ts";

await test("Given native results, every bound function returns equal bits or an Excel error", async (): Promise<void> => {
  const path = process.env.RICEMATH_COSMO_RESULTS;
  assert.ok(path, "RICEMATH_COSMO_RESULTS is not set");
  const wasm = process.env.RICEMATH_COSMO_WASM;
  assert.ok(wasm, "RICEMATH_COSMO_WASM is not set");
  for (const name of ["growth_factor", "growth_rate", "redshift_at_distance_modulus"]) {
    assert.ok(Object.hasOwn(functions, name), `missing custom function ${name}`);
  }
  setEngine(await load(readFileSync(wasm)));
  const bound = functions as Record<string, (c: number[][], z: number) => number>;
  const tables = new Map<string, Map<number, Record<string, string>>>();
  const seen = new Set<string>();
  let replayed = 0;
  const unbound = new Map<string, number>();
  const growth = parseResults(execFileSync(
    fileURLToPath(new URL("../../target/debug/examples/fixture_results", import.meta.url)),
    ["--growth"], { encoding: "utf8", timeout: 10000 },
  )).filter((row) => row.name.startsWith("growth_"));
  for (const row of [...results(path), ...growth]) {
    const fn = bound[row.name];
    if (fn === undefined) {
      unbound.set(row.name, (unbound.get(row.name) ?? 0) + 1);
      continue;
    }
    const [file, line] = row.id.split(":");
    assert.ok(file && line);
    if (!tables.has(file)) tables.set(file, fixtures(file));
    assert.equal(tables.get(file)?.get(Number(line))?.function, row.name, row.id);
    const [kind, dark, h0, om0, ode0, t, n, w0, wa, z] = row.args;
    assert.ok(z !== undefined);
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
      assert.equal(bits(fn(c, z)), row.value, row.id);
    } else {
      const code = row.status === 1 || row.status === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        () => fn(c, z),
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
  assert.deepEqual([...seen].sort(), Object.keys(functions).sort());
  assert.ok(replayed > 0);
  console.log(`Excel replay: ${String(replayed)} f64 rows with equal bits or mapped errors`);
  console.log(`Excel unbound: ${JSON.stringify(Object.fromEntries(unbound))}`);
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
