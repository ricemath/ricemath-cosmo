import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";

const root = resolve(import.meta.dirname, "../..");
function read(path: string): string {
  return readFileSync(join(root, path), "utf8");
}
function run(base: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(base, "excel/tools/addin.mjs"), ...args], {
    cwd: base,
    encoding: "utf8",
    timeout: 45_000,
  });
}
function sandbox(check: (base: string) => void): void {
  mkdirSync(join(root, "target"), { recursive: true });
  const base = mkdtempSync(join(root, "target/excel-test-"));
  try {
    cpSync(join(root, "excel"), join(base, "excel"), { recursive: true });
    check(base);
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
}
await test("Given JSDoc, when checked, then registrations match every callable id", (): void => {
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const metadata = JSON.parse(read("excel/generated/functions.json")) as {
    functions: { id: string }[];
  };
  const ids = [
    ...read("excel/src/register.ts").matchAll(/^  ([A-Z0-9_]+): (?:functions|uncertain|sets)\./gm),
  ].map((match) => match[1]);
  const sources =
    read("excel/src/functions.ts") + read("excel/src/functions_u.ts") + read("excel/src/sets.ts");
  const callable = [...sources.matchAll(/\/\*\*([\s\S]*?)\*\//g)].flatMap((match) => {
    const block = match[1] ?? "";
    const id = /@customfunction ([A-Z0-9_]+)/.exec(block)?.[1];
    return id === undefined || block.includes("Reserved ABI member") ? [] : [id];
  });
  const metaIds = metadata.functions.map((fn) => fn.id).sort();
  assert.deepEqual(ids.sort(), metaIds);
  assert.deepEqual(callable.sort(), metaIds);
});
await test("Given changed param text, when checked, then first difference names its function without writing", (): void => {
  sandbox((base): void => {
    const source = join(base, "excel/src/functions.ts");
    writeFileSync(
      source,
      read("excel/src/functions.ts").replace("@param z Redshift", "@param z Changed redshift"),
    );
    const before = readFileSync(join(base, "excel/generated/functions.json"), "utf8");
    const result = run(base, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /OMEGA_MATTER.*line \d+/);
    assert.equal(readFileSync(join(base, "excel/generated/functions.json"), "utf8"), before);
  });
});
await test("Given missing descriptions, when generated, then the function is named", (): void => {
  for (const text of [
    "@param z Redshift (dimensionless, finite and at least 0).",
    "Matter fraction of the critical density at redshift z.",
  ]) {
    sandbox((base): void => {
      writeFileSync(
        join(base, "excel/src/functions.ts"),
        read("excel/src/functions.ts").replace(text, text.startsWith("@param") ? "@param z" : ""),
      );
      const result = run(base, "functions-json");
      assert.notEqual(result.status, 0);
      assert.match(String(result.stderr), /OMEGA_MATTER/);
    });
  }
});
await test("Given a manifest, when checked, then valid passes and wrong namespace, missing resource, malformed XML fail", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  for (const [from, to] of [
    ['DefaultValue="COSMO"', 'DefaultValue="WRONG"'],
    ["excel/src/functions.html", "absent.html"],
    ["</OfficeApp>", "</Broken>"],
  ]) {
    assert.ok(from && to);
    sandbox((base): void => {
      writeFileSync(join(base, "excel/manifest.xml"), read("excel/manifest.xml").replace(from, to));
      assert.notEqual(run(base, "check-manifest").status, 0);
    });
  }
});
await test("Given tsc, when built, then the repository layout and every browser resource exist", (): void => {
  const out = mkdtempSync(join(root, "target/excel-build-"));
  try {
    const result = run(root, "build", out);
    assert.equal(result.status, 0, String(result.stderr));
    for (const path of [
      "excel/src/register.js",
      "excel/src/engine.js",
      "excel/src/functions.js",
      "wasm/js/cosmo.js",
      "excel/src/functions.html",
      "excel/generated/functions.json",
      "excel/manifest.xml",
    ]) {
      assert.ok(readFileSync(join(out, path)).length, path);
    }
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
});
