import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/cosmo.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const document = new URL("../../docs/excel.md", import.meta.url);
const example = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
function readDocument(): string {
  return readFileSync(document, "utf8");
}
function outputBlock(text: string): string {
  const after = text.split(marker);
  assert.equal(after.length, 2, "expected exactly one example output marker");
  const block = /^\s*```text\n([\s\S]*?)```/u.exec(after[1] ?? "");
  assert.ok(block?.[1], "missing example output block");
  return block[1];
}
function compareOutput(text: string, actual: string): void {
  const expected = outputBlock(text).split("\n");
  const lines = actual.split("\n");
  const start = text.slice(0, text.indexOf(outputBlock(text))).split("\n").length;
  for (let i = 0; i < Math.max(expected.length, lines.length); i++) {
    assert.equal(lines[i], expected[i], `docs/excel.md line ${String(start + i)}`);
  }
}
function runExample(): string {
  const path = process.env.RICEMATH_COSMO_WASM;
  assert.ok(path, "RICEMATH_COSMO_WASM is not set");
  return execFileSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(example), path],
    {
      encoding: "utf8",
      timeout: 10_000,
    },
  );
}

await test("Given the head, when the example runs, then its output equals the document", (): void => {
  const text = readDocument();
  compareOutput(text, runExample());
});

await test("Given a changed output line, when compared, then the failure names that document line", (): void => {
  const text = readDocument();
  const actual = runExample();
  const output = outputBlock(text);
  const start = text.slice(0, text.indexOf(output)).split("\n").length;
  for (const [index, line] of output.trimEnd().split("\n").entries()) {
    const changed = text.replace(output, output.replace(line, `${line} changed`));
    assert.throws(
      (): void => {
        compareOutput(changed, actual);
      },
      {
        message: new RegExp(`docs/excel\\.md line ${String(start + index)}\\b`, "u"),
      },
    );
  }
});

await test("Given the document, when checked, then its source, sections and every function ID are present", (): void => {
  const text = readDocument();
  const source = /```ts\n([\s\S]*?)```/u.exec(text)?.[1];
  assert.equal(source, readFileSync(example, "utf8"), "example source differs");
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(text.includes(`## ${section}\n`), `missing section ${section}`);
  }
  assert.match(text, /sideload/u);
  assert.ok(!text.includes("TODO"));
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  for (const { id } of metadata.functions) {
    assert.ok(text.includes(`| \`COSMO.${id}\` |`), `missing function ${id}`);
  }
});

await test("Given each formula line of the document, when replayed through the add-in code, then its shown value equals the replay", async (): Promise<void> => {
  const path = process.env.RICEMATH_COSMO_WASM;
  assert.ok(path, "RICEMATH_COSMO_WASM is not set");
  setEngine(await load(readFileSync(path)));
  const cells = [70, 0.3, 0.7, 2.725, 3.046, 0, 0, 0, 0];
  const table = functions as unknown as Record<string, (...args: unknown[]) => unknown>;
  const shown = (v: unknown): string =>
    typeof v === "boolean" ? (v ? "TRUE" : "FALSE") : String(Number((v as number).toPrecision(12)));
  let count = 0;
  for (const line of readDocument().split("\n")) {
    const m = /^=COSMO\.(\w+)\(([^)]*)\) \| (.*)$/u.exec(line);
    if (!m) continue;
    const [, id = "", argText = "", want = ""] = m;
    const parts = argText.split(",");
    const head = /^A1:([A-Z])1$/u.exec(parts[0] ?? "");
    const rest = head ? parts.slice(1) : parts;
    const args: unknown[] = rest.map((a) => (a.startsWith('"') ? a.slice(1, -1) : Number(a)));
    const range = head ? [cells.slice(0, (head[1] ?? "A").charCodeAt(0) - 64)] : [];
    if (range.length > 0) args.unshift(range);
    const fn = table[id.toLowerCase()];
    assert.ok(fn, `unknown function ${id}`);
    let got: string;
    try {
      const v = fn(...args);
      got = Array.isArray(v) ? (v[0] as unknown[]).map(shown).join(", ") : shown(v);
    } catch (error) {
      assert.ok(error instanceof Error);
      got = error.message;
    }
    assert.equal(got, want, line);
    count += 1;
  }
  assert.ok(count >= 36, "too few formula lines");
});

await test("Given README, when read, then the language bindings contain exactly one Excel link", (): void => {
  const readme = readFileSync(new URL("../../README.md", import.meta.url), "utf8");
  const link = "[Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md)";
  assert.equal(readme.split(link).length, 2);
  const languages = readme.split("\n").find((line) => line.startsWith("**Languages:** "));
  assert.ok(languages?.includes(link), "Excel link is missing from the Languages line");
});
