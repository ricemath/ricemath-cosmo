import { CosmoError, STATUS } from "../../wasm/js/cosmo.js";
import type { Cosmo } from "../../wasm/js/cosmo.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

export type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: Cosmo | undefined;
let makeError: ErrorFactory = (code, message) => new Error(`${code} ${message}`);

/** Store the loaded wasm module. */
export function setEngine(module: Cosmo): void {
  current = module;
}

/** The loaded wasm module; throws before `setEngine`. */
export function engine(): Cosmo {
  if (current === undefined) {
    throw new Error("engine is not loaded: call setEngine first");
  }
  return current;
}

/** Replace the error factory (the add-in passes `CustomFunctions.Error`). */
export function setErrorFactory(factory: ErrorFactory): void {
  makeError = factory;
}

/** Run a wrapper call and map a `CosmoError` to an Excel error. Other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof CosmoError)) {
      throw error;
    }
    const code: ExcelErrorCode =
      error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE
        ? "#NUM!"
        : "#VALUE!";
    const named = code === "#NUM!" && error.input !== "" ? `${error.input}: ` : "";
    throw makeError(code, `${named}${error.reason}`);
  }
}

/** Build an Excel error with the factory in use (the add-in passes `CustomFunctions.Error`). */
export function excelError(code: ExcelErrorCode, message: string): Error {
  return makeError(code, message);
}
