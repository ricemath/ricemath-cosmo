import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const view = new DataView(new ArrayBuffer(8));
export function bits(value: number): string {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, "0");
}
function number(hex: string): number {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
}
interface Result {
  name: string;
  id: string;
  args: number[];
  status: number;
  value: string | undefined;
  input: string | undefined;
}
export function results(path: string): Result[] {
  const rows: Result[] = [];
  for (const line of readFileSync(path, "utf8").trim().split("\n")) {
    if (!line.startsWith("R\t")) continue;
    const [tag, precision, name, id, args, status, value, input, ...rest] = line.split("\t");
    assert.ok(tag === "R" && rest.length === 0 && name && id && args && status && value && input);
    if (precision !== "f64") continue;
    rows.push({
      name,
      id,
      args: args.split(",").map(number),
      status: Number(status),
      value: value === "-" ? undefined : value,
      input: input === "-" ? undefined : input,
    });
  }
  return rows;
}
export function fixtures(file: string): Map<number, Record<string, string>> {
  const directory = file.startsWith("growth") ? "data" : "fixtures";
  const lines = readFileSync(
    new URL(`../../../tests/${directory}/${file}`, import.meta.url),
    "utf8",
  )
    .trim()
    .split("\n");
  const rows = new Map<number, Record<string, string>>();
  let header: string[] | undefined;
  for (const [index, line] of lines.entries()) {
    if (line.startsWith("#")) continue;
    if (header === undefined) {
      header = line.split("\t");
      continue;
    }
    const values = line.split("\t");
    assert.equal(values.length, header.length);
    rows.set(index + 1, Object.fromEntries(header.map((key, i) => [key, values[i] ?? ""])));
  }
  return rows;
}
