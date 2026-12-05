import { InterpError, STATUS } from "../../wasm/js/interp.js";
import type { Interp } from "../../wasm/js/interp.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let current: Interp | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

/** Set the loaded WebAssembly wrapper for custom functions. */
export function setEngine(value: Interp): void {
  current = value;
}

/** Return the initialized wrapper. */
export function engine(): Interp {
  if (!current) throw new Error("Excel engine is not initialized");
  return current;
}

/** Supply the Office.js CustomFunctions.Error constructor adapter. */
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** Convert interpolation failures into Excel errors, retaining the input name. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof InterpError)) throw error;
    const code =
      error.status >= STATUS.TOO_FEW_POINTS && error.status <= STATUS.OUT_OF_RANGE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.message}`);
  }
}
