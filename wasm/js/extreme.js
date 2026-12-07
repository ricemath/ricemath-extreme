/** Plain Wasm ABI adapter; all statistical values come from the module. */
/** @typedef {Readonly<{loc: number, scale: number, shape: number}>} Params */
/** @typedef {Readonly<{l1: number, l2: number, l3: number, t3: number}>} LMoments */
/** @typedef {number | ArrayLike<number> | ReadonlyArray<ReadonlyArray<number>>} Argument */
/** @typedef {Record<string, (...args: any[]) => any>} Functions */
/** @typedef {Record<string, (...args: number[]) => number> & {memory: WebAssembly.Memory}} ABI */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3,
  NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100,
});

export class ExtremeError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ""}: ${reason}`);
    this.name = "ExtremeError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Each row gives the member, module name, and positional argument names.
/** @type {ReadonlyArray<readonly [string, string, string]>} */
const MEMBERS = [
  ["sampleLMoments", "sample_l_moments", "data"],
  ["gevFitPwm", "gev_fit_pwm", "data"],
  ["gpdFitPwm", "gpd_fit_pwm", "threshold data"],
  ["gevFitMle", "gev_fit_mle", "data"],
  ["gpdFitMle", "gpd_fit_mle", "threshold data"],
  ["gevLogLikelihood", "gev_log_likelihood", "loc scale shape data"],
  ["gpdLogLikelihood", "gpd_log_likelihood", "threshold scale shape data"],
  ["meanExcess", "mean_excess", "threshold data"],
  ["gevReturnLevel", "gev_return_level", "period loc scale shape"],
  ["gpdReturnLevel", "gpd_return_level", "period rate threshold scale shape"],
  ["gpdMeanExcess", "gpd_mean_excess", "level threshold scale shape"],
  ["gevReturnLevelGradient", "gev_return_level_gradient", "period loc scale shape"],
  ["gevReturnLevelVariance", "gev_return_level_variance", "period loc scale shape cov"],
  ["gpdReturnLevelGradient", "gpd_return_level_gradient", "period rate threshold scale shape"],
  ["gpdReturnLevelVariance", "gpd_return_level_variance", "period rate threshold scale shape cov"],
  ["gevPdf", "gev_pdf", "x loc scale shape"],
  ["gevLnPdf", "gev_ln_pdf", "x loc scale shape"],
  ["gevCdf", "gev_cdf", "x loc scale shape"],
  ["gevSf", "gev_sf", "x loc scale shape"],
  ["gevQuantile", "gev_quantile", "p loc scale shape"],
  ["gpdPdf", "gpd_pdf", "x loc scale shape"],
  ["gpdLnPdf", "gpd_ln_pdf", "x loc scale shape"],
  ["gpdCdf", "gpd_cdf", "x loc scale shape"],
  ["gpdSf", "gpd_sf", "x loc scale shape"],
  ["gpdQuantile", "gpd_quantile", "p loc scale shape"],
  ["gevMean", "gev_mean", "loc scale shape"],
  ["gevVariance", "gev_variance", "loc scale shape"],
  ["gpdMean", "gpd_mean", "loc scale shape"],
  ["gpdVariance", "gpd_variance", "loc scale shape"],
  ["gevLMoments", "gev_l_moments", "loc scale shape"],
  ["gpdLMoments", "gpd_l_moments", "loc scale shape"],
  ["gpdProfileLogLikelihood", "gpd_profile_log_likelihood", "threshold shape data"],
  ["gpdShapeProfileInterval", "gpd_shape_profile_interval", "threshold critical data"],
  ["gevRLargestLogLikelihood", "gev_r_largest_log_likelihood", "r loc scale shape data"],
  ["pointProcessLogLikelihood", "point_process_log_likelihood", "threshold blocks loc scale shape data"],
  ["gevScore", "gev_score", "loc scale shape data"],
  ["gevObservedInformation", "gev_observed_information", "loc scale shape data"],
  ["gpdScore", "gpd_score", "threshold scale shape data"],
  ["gpdObservedInformation", "gpd_observed_information", "threshold scale shape data"],
  ["gevLKurtosis", "gev_l_kurtosis", "shape"],
  ["gpdLKurtosis", "gpd_l_kurtosis", "shape"],
  ["gevReturnPeriod", "gev_return_period", "level loc scale shape"],
  ["gpdReturnPeriod", "gpd_return_period", "level rate threshold scale shape"],
  ["gevReturnLevelInterval", "gev_return_level_interval", "period loc scale shape cov z"],
  ["gpdReturnLevelInterval", "gpd_return_level_interval", "period rate threshold scale shape cov z"],
  ["runsClusterCount", "runs_cluster_count", "threshold run data"],
  ["runsExtremalIndex", "runs_extremal_index", "threshold run data"],
  ["intervalsExtremalIndex", "intervals_extremal_index", "threshold data"],
  ["hillEstimator", "hill_estimator", "k data"],
  ["momentEstimator", "moment_estimator", "k data"],
  ["pickandsEstimator", "pickands_estimator", "k data"],
];

/** @param {string} reason @returns {never} */
function badCall(reason) { throw new ExtremeError(STATUS.BAD_CALL, "bad_call", "", reason); }

/** @param {string} name @param {number[]} values */
function result(name, values) {
  const fields = name.endsWith("l_moments") ? ["l1", "l2", "l3", "t3"]
    : /_fit_(pwm|mle)$/.test(name) ? ["loc", "scale", "shape"] : null;
  if (fields) return Object.freeze(Object.fromEntries(fields.map((key, i) => [key, values[i]])));
  if (name.endsWith("observed_information")) {
    const width = name.startsWith("gev_") ? 3 : 2;
    return Object.freeze(Array.from({length: width}, (_, i) =>
      Object.freeze(values.slice(i * width, (i + 1) * width))));
  }
  return values.length === 1 ? values[0] : Object.freeze(values);
}

/** File name of the module that the npm package ships next to this file. */
const PACKAGED_WASM = "ricemath_extreme.wasm";

/** Read the packaged module: node:fs for a file: URL (Node), fetch otherwise (browser). */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  if (url.protocol === "file:") {
    // Non-literal specifiers keep the wrapper free of Node type declarations.
    const fsName = "node:fs/promises", urlName = "node:url";
    const {readFile} = await import(fsName);
    const {fileURLToPath} = await import(urlName);
    return /** @type {Uint8Array} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) badCall(`cannot fetch ${url.href}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
}

/**
 * Instantiate caller-supplied bytes or a compiled module, without imports. With no argument,
 * load the module packaged next to this file.
 * @param {BufferSource | WebAssembly.Module} [source]
 */
export async function load(source) {
  const bytes = source === undefined ? await packagedBytes() : source;
  const module = bytes instanceof WebAssembly.Module ? bytes : await WebAssembly.compile(bytes);
  const instance = await WebAssembly.instantiate(module, {});
  const exports = /** @type {ABI} */ (/** @type {unknown} */ (instance.exports));
  const decoder = new TextDecoder();
  /** @param {number} pointer */
  function text(pointer) {
    const bytes = new Uint8Array(exports.memory.buffer);
    const end = bytes.indexOf(0, pointer);
    return decoder.decode(bytes.subarray(pointer, end < 0 ? bytes.length : end));
  }
  const version = text(exports.rm_extreme_wasm_version());
  const count = exports.rm_extreme_wasm_function_count();
  const functionNames = Object.freeze(Array.from({length: count}, (_, i) =>
    text(exports.rm_extreme_wasm_function_name(i))));
  /** @param {string} entry */
  function precision(entry) {
    /** @param {string} name @param {ArrayLike<number>} args @returns {ReadonlyArray<number>} */
    function call(name, args) {
      const number = functionNames.indexOf(name);
      if (number < 0) badCall(`unknown function: ${name}`);
      const values = Array.from(args);
      if (values.length > 16777216) badCall("too many values");
      const pointer = exports.rm_extreme_wasm_args(values.length);
      if (!pointer) badCall("argument allocation failed");
      new Float64Array(exports.memory.buffer, pointer, values.length).set(values);
      const status = exports[entry](number);
      if (status !== STATUS.OK) {
        const detail = exports.rm_extreme_wasm_error_ptr();
        const input = text(detail + 48);
        const reason = text(detail + 80);
        const code = text(exports.rm_extreme_wasm_status_name(status));
        throw new ExtremeError(status, code, input, reason);
      }
      const resultPointer = exports.rm_extreme_wasm_result_ptr();
      const length = exports.rm_extreme_wasm_result_len();
      return Object.freeze(Array.from(new Float64Array(exports.memory.buffer, resultPointer, length)));
    }
    /** @type {Functions} */
    const functions = {call};
    for (const [member, name, argumentsText] of MEMBERS) {
      /** @param {...Argument} args */
      functions[member] = (...args) => {
        if (args.length !== argumentsText.split(" ").length) badCall(`wrong argument count: ${name}`);
        const flat = args.flatMap(arg => typeof arg === "number" ? [arg]
          : Array.from(/** @type {ArrayLike<number | ReadonlyArray<number>>} */ (arg)).flat());
        return result(name, [...call(name, flat)]);
      };
    }
    return Object.freeze(functions);
  }
  return Object.freeze({version, exports, functionNames,
    f64: precision("rm_extreme_wasm_call"), f32: precision("rm_extreme_wasm_call_f32")});
}
