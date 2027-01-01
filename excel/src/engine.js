import { ExtremeError } from "../../wasm/js/extreme.js";
let current;
const defaultErrorFactory = (code, message) => Object.assign(new Error(message), { code });
let errorFactory = defaultErrorFactory;
/** Install the caller-loaded wasm wrapper. */
export function setEngine(value) {
    current = value;
}
/** Return the installed wrapper, failing before initialization. */
export function engine() {
    if (!current)
        throw new Error("Excel engine is not set");
    return current;
}
/** Supply the Office.js error constructor adapter, or restore plain errors. */
export function setErrorFactory(factory = defaultErrorFactory) {
    errorFactory = factory;
}
/** Translate statistical errors into Excel errors without hiding other exceptions. */
export function call(fn) {
    try {
        return fn();
    }
    catch (error) {
        if (!(error instanceof ExtremeError))
            throw error;
        const code = error.code === "invalid_input" || error.code === "no_value" ? "#NUM!" : "#VALUE!";
        throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.reason}`);
    }
}
/** Build an Excel error value for a result cell, with the reason as its text. */
export function errorCell(code, message) {
    return errorFactory(code, message);
}
