import * as interp from "../../src/functions.ts";

type Value = number | string | number[][];
type Fn = (...args: never[]) => unknown;

/** Parse and run a worksheet formula such as `=INTERP.LINEAR_EVAL({0,1},{0,1},0.5)`. */
export function replay(formula: string): string {
  const text = formula.trim().replace(/^=/, "");
  let pos = 0;
  const peek = (): string => text.charAt(pos);
  const array = (): number[][] => {
    pos++;
    const rows: number[][] = [[]];
    let digits = "";
    const push = (): void => {
      if (digits !== "") rows[rows.length - 1]?.push(Number(digits));
      digits = "";
    };
    while (peek() !== "}") {
      const c = peek();
      if (c === ",") push();
      else if (c === ";") {
        push();
        rows.push([]);
      } else digits += c;
      pos++;
    }
    push();
    pos++;
    return rows;
  };
  const value = (): Value => {
    const c = peek();
    if (c === "{") return array();
    if (c === '"') {
      const end = text.indexOf('"', pos + 1);
      const s = text.slice(pos + 1, end);
      pos = end + 1;
      return s;
    }
    const m = /^[-+0-9.eE]+|^INTERP\.[A-Z_]+/.exec(text.slice(pos));
    if (!m) throw new Error(`cannot parse formula at ${String(pos)}`);
    pos += m[0].length;
    if (!m[0].startsWith("INTERP.")) return Number(m[0]);
    const name = m[0].slice("INTERP.".length).toLowerCase();
    const args: Value[] = [];
    pos++;
    while (peek() !== ")") {
      args.push(value());
      if (peek() === ",") pos++;
    }
    pos++;
    const fn = (interp as unknown as Record<string, Fn>)[name];
    if (!fn) throw new Error(`unknown function ${name}`);
    return fn(...(args as never[])) as Value;
  };
  const result = value();
  return show(result);
}

function show(result: unknown): string {
  if (typeof result === "boolean") return result ? "TRUE" : "FALSE";
  if (typeof result === "number") return result.toPrecision(12);
  return (result as number[][])
    .map((row): string => row.map((v): string => v.toPrecision(12)).join(", "))
    .join("; ");
}

/** Run a formula and return the printed cell text, or the text of the worksheet error. */
export function replayCell(formula: string): string {
  try {
    return replay(formula);
  } catch (error: unknown) {
    if (error instanceof Error && /^#(?:NUM|VALUE)!:/.test(error.message)) return error.message;
    throw error;
  }
}
