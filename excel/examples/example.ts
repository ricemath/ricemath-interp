import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/interp.js";
import { setEngine } from "../src/engine.ts";
import * as interp from "../src/functions.ts";

/** Format scalar and spilled cells with 12 significant digits. */
export function formatCell(value: number | number[][]): string {
  if (typeof value === "number") return value.toPrecision(12);
  return value
    .map((row): string => row.map((v): string => v.toPrecision(12)).join(", "))
    .join("; ");
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  setEngine(await load(await readFile(path)));
  const x = [[0, 1, 2]];
  const y = [[0, 1, 4]];
  const rows: [string, () => number | number[][]][] = [
    ["=INTERP.LINEAR_EVAL({0,1,2},{0,1,4},0.5)", (): number[][] => interp.linear_eval(x, y, 0.5)],
    [
      "=INTERP.CUBIC_INTEGRAL({0,1,2},{0,1,4},{0,2,4},0,2)",
      (): number => interp.cubic_integral(x, y, [[0, 2, 4]], 0, 2),
    ],
    ["=INTERP.PCHIP_SLOPES({0,1,2},{0,1,4})", (): number[][] => interp.pchip_slopes(x, y)],
    ["=INTERP.AKIMA_SLOPES({0,1,2},{0,1,4})", (): number[][] => interp.akima_slopes(x, y)],
    [
      "=INTERP.BILINEAR({0,1},{0,1},{0,2;1,3},{0.25,0.5})",
      (): number[][] =>
        interp.bilinear(
          [[0, 1]],
          [[0, 1]],
          [
            [0, 2],
            [1, 3],
          ],
          [[0.25, 0.5]],
        ),
    ],
    ["=INTERP.LINEAR_EVAL({0,1,2},{0,1,4},3)", (): number[][] => interp.linear_eval(x, y, 3)],
    [
      "=INTERP.LINEAR_EVAL({0,1,2},{0,1,4},0.5,2)",
      (): number[][] => interp.linear_eval(x, y, 0.5, 2),
    ],
  ];
  console.log("Formula | Result (commas across columns; semicolons down rows)");
  for (const [formula, evaluate] of rows) {
    let result: string;
    try {
      result = formatCell(evaluate());
    } catch (error: unknown) {
      if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
      result = error.message;
    }
    console.log(`${formula} | ${result}`);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
