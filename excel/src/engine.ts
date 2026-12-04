import { ExtremeError, STATUS } from "../../wasm/js/extreme.js";
import type { ExtremeModule } from "../../wasm/js/extreme.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: ExtremeModule | undefined;
const defaultErrorFactory: ErrorFactory = (code, message): Error =>
  Object.assign(new Error(message), { code });
let errorFactory = defaultErrorFactory;

/** Install the caller-loaded wasm wrapper. */
export function setEngine(value: ExtremeModule): void {
  current = value;
}

/** Return the installed wrapper, failing before initialization. */
export function engine(): ExtremeModule {
  if (!current) throw new Error("Excel engine is not set");
  return current;
}

/** Supply the Office.js error constructor adapter, or restore plain errors. */
export function setErrorFactory(factory: ErrorFactory = defaultErrorFactory): void {
  errorFactory = factory;
}

/** Translate statistical errors into Excel errors without hiding other exceptions. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof ExtremeError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.reason}`);
  }
}
