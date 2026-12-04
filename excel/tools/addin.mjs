import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const root = resolve(import.meta.dirname, "../..");
const read = (path) => readFileSync(join(root, path), "utf8");
const requireThat = (ok, message) => {
  if (!ok) throw new Error(message);
};
const shape = (type) => ({
  type: type.includes("|") ? "any" : type.replaceAll("[]", "").trim(),
  dimensionality: type.endsWith("[][]") ? "matrix" : "scalar",
});
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const blocks = read(`excel/src/${file}`).matchAll(
      /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\(([^)]*)\): ([^{]+)\{/g,
    );
    for (const [, block, name, args, result] of blocks) {
      const lines = block.split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const id = lines.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
      if (!id) continue;
      const description = lines
        .slice(
          0,
          lines.findIndex((line) => line.startsWith("@")),
        )
        .join(" ")
        .trim();
      requireThat(description, `${id}: missing description`);
      const parameters = args
        .split(",")
        .filter(Boolean)
        .map((arg) => {
          const [param, type] = arg.trim().split(/:\s*/);
          const text = lines
            .find((line) => line.startsWith(`@param ${param} `))
            ?.slice(param.length + 8)
            .trim();
          requireThat(text, `${id}: missing @param ${param} text`);
          return { name: param, description: text, ...shape(type) };
        });
      requireThat(!functions.some((fn) => fn.id === id), `${name}: duplicate id ${id}`);
      functions.push({ id, name: id, description, parameters, result: shape(result.trim()) });
    }
  }
  requireThat(functions.length, "no custom functions");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const output = `${JSON.stringify(data, null, 2)}\n`;
  const path = "excel/generated/functions.json";
  if (check) {
    const actual = existsSync(join(root, path)) ? read(path).split("\n") : [];
    const expected = output.split("\n");
    const line = expected.findIndex((text, i) => actual[i] !== text);
    const index = line < 0 && actual.length !== expected.length ? expected.length : line;
    let id = data.functions[0].id;
    for (const text of expected.slice(0, index + 1)) id = /"id": "([^"]+)"/.exec(text)?.[1] ?? id;
    requireThat(index < 0, `${id}: functions.json differs at line ${index + 1}`);
  } else {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), output);
  }
}
// Parse the manifest's XML subset; reject unsupported declarations and malformed tokens.
function xmlElements(xml) {
  const stack = [],
    elements = [];
  let roots = 0;
  const tokens =
    xml
      .replace(/<!--[\s\S]*?-->/g, "")
      .replace(/^<\?xml[^?]*\?>\s*/, "")
      .match(/<[^>]*>|[^<]+/g) ?? [];
  requireThat(
    tokens.join("") === xml.replace(/<!--[\s\S]*?-->/g, "").replace(/^<\?xml[^?]*\?>\s*/, ""),
    "malformed XML",
  );
  for (const token of tokens) {
    requireThat(!/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(token), "bad XML entity");
    if (!token.startsWith("<")) {
      requireThat(stack.length || !token.trim(), "text outside XML root");
      if (stack.length) stack.at(-1).text += token;
      continue;
    }
    if (token.startsWith("</")) {
      requireThat(
        /^<\/[\w:.-]+\s*>$/.test(token) && stack.pop()?.name === token.slice(2, -1).trim(),
        "mismatched XML tag",
      );
      continue;
    }
    const match = /^<([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*"[^"<>]*")*)\s*(\/?)>$/.exec(token);
    requireThat(match, "malformed XML tag");
    const attrs = Object.fromEntries(
      [...match[2].matchAll(/([\w:.-]+)\s*=\s*"([^"]*)"/g)].map((m) => [m[1], m[2]]),
    );
    requireThat(
      Object.keys(attrs).length === [...match[2].matchAll(/=/g)].length,
      "duplicate XML attribute",
    );
    if (!stack.length) roots++;
    const element = { name: match[1], attrs, text: "" };
    elements.push(element);
    if (!match[3]) stack.push(element);
  }
  requireThat(
    roots === 1 && !stack.length && elements[0]?.name === "OfficeApp",
    "invalid XML root",
  );
  return elements;
}
const assets = [
  "excel/src/functions.html",
  "excel/src/register.js",
  "excel/generated/functions.json",
];
function checkManifest(out) {
  const elements = xmlElements(read("excel/manifest.xml"));
  const value = (name) => elements.find((e) => e.name === name)?.text.trim();
  requireThat(
    /^[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}$/i.test(value("Id") ?? ""),
    "invalid Id GUID",
  );
  requireThat(
    value("Version") === `${JSON.parse(read("excel/package.json")).version}.0`,
    "wrong Version",
  );
  const resources = new Map(elements.filter((e) => e.attrs.id).map((e) => [e.attrs.id, e]));
  const namespace = elements.find((e) => e.name === "Namespace");
  requireThat(
    resources.get(namespace?.attrs.resid)?.attrs.DefaultValue === "COSMO",
    "namespace must be COSMO",
  );
  for (const e of elements) {
    if (e.attrs.resid)
      requireThat(resources.has(e.attrs.resid), `missing resource ${e.attrs.resid}`);
    const url = e.attrs.DefaultValue;
    if (!url?.startsWith("https:")) continue;
    const parsed = new URL(url),
      path = parsed.pathname.slice(1);
    requireThat(
      parsed.origin === "https://localhost:3000" && assets.includes(path),
      `missing build resource ${url}`,
    );
    const source = path.endsWith("register.js") ? path.replace(/\.js$/, ".ts") : path;
    requireThat(existsSync(join(out ?? root, out ? path : source)), `missing resource ${path}`);
  }
  for (const path of assets)
    requireThat(
      elements.some((e) => e.attrs.DefaultValue === `https://localhost:3000/${path}`),
      `missing manifest resource ${path}`,
    );
}
function build(out) {
  requireThat(out, "build requires an output directory");
  checkManifest();
  const result = spawnSync(
    "tsc",
    [
      "-p",
      join(root, "excel/tsconfig.json"),
      "--noEmit",
      "false",
      "--rootDir",
      root,
      "--outDir",
      out,
    ],
    { stdio: "inherit" },
  );
  requireThat(result.status === 0, "tsc failed");
  for (const path of [
    "wasm/js/cosmo.js",
    "wasm/js/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    mkdirSync(dirname(join(out, path)), { recursive: true });
    cpSync(join(root, path), join(out, path));
  }
  const wasm = join(root, "target/wasm/ricemath_cosmo_wasm.wasm");
  if (existsSync(wasm)) cpSync(wasm, join(out, "excel/src/ricemath_cosmo_wasm.wasm"));
  else console.log("SKIPPED: wasm module is not built; add-in module copy");
  checkManifest(out);
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json") functionsJson(arg === "--check");
  else if (command === "check-manifest") checkManifest();
  else if (command === "build") build(arg && resolve(arg));
  else throw new Error("expected functions-json [--check], check-manifest, or build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
