import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/interp.js";
import { setEngine } from "../src/engine.ts";
import * as basic from "../src/functions.ts";
import * as derivativeFunctions from "../src/uncertainty.ts";
import * as rationalFunctions from "../src/rational.ts";
import * as aaaFunctions from "../src/rational_aaa.ts";
import * as splineFunctions from "../src/splines.ts";
import { formatCell } from "../examples/example.ts";

const functions = {
  ...basic,
  ...splineFunctions,
  ...rationalFunctions,
  ...aaaFunctions,
  ...derivativeFunctions,
};

// Parse only the literal formulas used in the guide; never execute document text as JavaScript.
export function splitArguments(source: string, delimiter = ","): string[] {
  let depth = 0;
  let quoted = false;
  let start = 0;
  const parts: string[] = [];
  for (let i = 0; i < source.length; i++) {
    const ch = source[i];
    if (ch === '"') quoted = !quoted;
    if (!quoted) {
      if (ch === "{" || ch === "(") depth++;
      if (ch === "}" || ch === ")") depth--;
      if (ch === delimiter && depth === 0) {
        parts.push(source.slice(start, i).trim());
        start = i + 1;
      }
    }
  }
  assert.equal(depth, 0, "balanced formula");
  assert.equal(quoted, false, "closed text literal");
  parts.push(source.slice(start).trim());
  return parts;
}

type Value = number | boolean | string | number[][];
export function evaluateFormula(source: string): Value {
  source = source.trim().replace(/^=/, "");
  const call = /^INTERP\.([A-Z0-9_]+)\((.*)\)$/.exec(source);
  if (call) {
    const id = call[1]?.toLowerCase();
    assert.ok(id && Object.hasOwn(functions, id), "known public formula");
    const fn = functions[id as keyof typeof functions];
    const args = splitArguments(call[2] ?? "").map((arg): Value => evaluateFormula(arg));
    return (fn as (...values: Value[]) => Value)(...args);
  }
  if (source.startsWith("{") && source.endsWith("}")) {
    return splitArguments(source.slice(1, -1), ";").map((row): number[] =>
      splitArguments(row).map((cell): number => {
        assert.match(cell, /^-?\d+(?:\.\d+)?$/);
        return Number(cell);
      }),
    );
  }
  if (/^"[^"\n]*"$/.test(source)) return source.slice(1, -1);
  assert.match(source, /^-?\d+(?:\.\d+)?$/);
  return Number(source);
}

export function printedFormula(source: string): string {
  try {
    const value = evaluateFormula(source);
    if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
    assert.notEqual(typeof value, "string");
    return formatCell(value as number | number[][]);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    const cell = /^#(?:NUM|VALUE)!/.exec(error.message);
    if (!cell) throw error;
    return cell[0];
  }
}

await test("Given each worksheet example, when replayed through the Office binding, then its displayed cells match", async (): Promise<void> => {
  const path = process.env.RICEMATH_INTERP_WASM;
  assert.ok(path);
  setEngine(await load(await readFile(path)));
  const document = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
  const blocks = [
    ...document.matchAll(/<!-- replay-example -->\n```excel\n([^`]+)```\n\n```text\n([^`]+)```/g),
  ];
  assert.equal(blocks.length, 49, "two quick starts and forty-seven function examples");
  for (const block of blocks) {
    assert.equal(printedFormula(block[1] ?? ""), block[2]?.trimEnd(), block[1]);
  }
  assert.throws((): Value => evaluateFormula("INTERP.UNKNOWN(1)"));
  assert.throws((): Value => evaluateFormula("process.exit()"));
});
