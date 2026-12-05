import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const view = new DataView(new ArrayBuffer(8));
export function bits(value: number): string {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
export function decode(field: string): number[] {
  return field === "-"
    ? []
    : field.split(",").map((hex): number => {
        assert.match(hex, /^[0-9a-f]{16}$/);
        view.setBigUint64(0, BigInt(`0x${hex}`));
        return view.getFloat64(0);
      });
}
export async function fixtures(name: string): Promise<string[][]> {
  const text = await readFile(
    new URL(`../../../tests/fixtures/${name}.tsv`, import.meta.url),
    "utf8",
  );
  return text
    .split(/\r?\n/)
    .filter((line): boolean => !!line && !line.startsWith("#"))
    .map((line): string[] => line.split("\t"));
}
export interface Trace {
  file: string;
  caseName: string;
  name: string;
  code: number;
  args: number[];
  status: number;
  results: number[];
  input: string;
}
export async function traces(): Promise<Trace[]> {
  const path = process.env.RICEMATH_INTERP_RESULTS;
  assert.ok(path, "RICEMATH_INTERP_RESULTS must name the native results file");
  const lines = (await readFile(path, "utf8")).trim().split(/\r?\n/);
  const end = lines.pop();
  let count = 0;
  const result: Trace[] = [];
  for (const line of lines) {
    const cells = line.split("\t");
    assert.equal(cells.length, 10, "trace columns");
    const [tag, precision, file, caseName, name, code, args, status, output, input] = cells as [
      string,
      string,
      string,
      string,
      string,
      string,
      string,
      string,
      string,
      string,
    ];
    assert.ok(tag === "R" || tag === "C", "trace tag");
    assert.ok(precision === "f64" || precision === "f32", "trace precision");
    count++;
    if (precision === "f64")
      result.push({
        file,
        caseName,
        name,
        code: Number(code),
        args: decode(args),
        status: Number(status),
        results: decode(output),
        input: input === "-" ? "" : input,
      });
  }
  assert.equal(end, `END ${count}`, "trace count");
  assert.ok(result.length, "nonempty f64 traces");
  return result;
}
