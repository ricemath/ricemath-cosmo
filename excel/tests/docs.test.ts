import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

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
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(text.includes(`## ${section}\n`), `missing section ${section}`);
  }
  assert.match(text, /owner steps/u);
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

await test("Given README, when read, then the language bindings contain exactly one Excel link", (): void => {
  const readme = readFileSync(new URL("../../README.md", import.meta.url), "utf8");
  const link = "[docs/excel.md](docs/excel.md)";
  assert.equal(readme.split(link).length, 2);
  const section = readme.split("## Other languages\n")[1]?.split("\n## ")[0];
  const excel = section?.split("### Excel (Office add-in)\n")[1]?.split("\n### ")[0];
  assert.ok(excel?.includes(link), "Excel link is missing from the language bindings");
});
