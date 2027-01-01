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

/** Module names of the functions that accept measured inputs, with the label of each output. */
/** @type {ReadonlyMap<string, ReadonlyArray<string>>} */
const MEASURED = new Map([
  ...["gev", "gpd"].flatMap(d => ["pdf", "ln_pdf", "cdf", "sf", "quantile", "mean", "variance",
    "l_moments", "l_kurtosis", "return_level", "return_period", "return_level_gradient"]
    .map(f => `${d}_${f}`)).filter(n => !["gpd_mean_excess"].includes(n)
      && !["gev_mean_excess"].includes(n)).map(n => /** @type {[string, string[]]} */ ([n, []])),
  ["gpd_mean_excess", []],
]);
for (const name of [...MEASURED.keys()]) {
  if (name.endsWith("l_moments")) MEASURED.set(name, ["l1", "l2", "l3"]);
  else if (name === "gev_return_level_gradient") MEASURED.set(name, ["loc", "scale", "shape"]);
  else if (name === "gpd_return_level_gradient") MEASURED.set(name, ["rate", "scale", "shape"]);
}

/** @param {unknown} arg @returns {arg is {value: number, stdDev: number}} */
function isRecord(arg) {
  return typeof arg === "object" && arg !== null && !Array.isArray(arg) && "value" in arg && "stdDev" in arg;
}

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

/** @typedef {{num: bigint, den: bigint}} Ratio */
/** @typedef {readonly [string, string[], string[], ((...args: Ratio[]) => Ratio) | null]} NumberForm */
/** @type {NumberForm[]} */
// NUMBER_FORMS

/** @param {bigint} num @param {bigint} [den] @returns {Ratio} */
function ratio(num, den = 1n) {
  if (den === 0n) badCall("ratio denominator is zero");
  if (den < 0n) { num = -num; den = -den; }
  let a = num < 0n ? -num : num, b = den;
  while (b) { const remainder = a % b; a = b; b = remainder; }
  return Object.freeze({num: num / a, den: den / a});
}

/** @param {string} op @param {Ratio} a @param {Ratio} b @returns {Ratio} */
function operate(op, a, b) {
  switch (op) {
    case "+": return ratio(a.num * b.den + b.num * a.den, a.den * b.den);
    case "-": return ratio(a.num * b.den - b.num * a.den, a.den * b.den);
    case "*": return ratio(a.num * b.num, a.den * b.den);
    case "/": return ratio(a.num * b.den, a.den * b.num);
    case "**": return ratio(a.num ** b.num, a.den ** b.num);
    default: return badCall("unknown ratio operation");
  }
}

/** @param {unknown} value @param {boolean} integer @returns {Ratio} */
function inputRatio(value, integer) {
  const pair = typeof value === "bigint" ? {num: value, den: 1n} : value;
  if (!pair || typeof pair !== "object" || !("num" in pair) || !("den" in pair)
    || typeof pair.num !== "bigint" || typeof pair.den !== "bigint"
    || (integer && typeof value !== "bigint")) badCall("expected a bigint or {num, den} bigint parts");
  for (const part of [pair.num, pair.den]) {
    if (part < -(1n << 63n) || part >= (1n << 63n)) badCall("ratio part is outside signed 64-bit range");
  }
  return ratio(pair.num, pair.den);
}

/** @param {unknown} value @param {(value: any) => any} convert @returns {any} */
function mapNumbers(value, convert) {
  if (typeof value === "object" && value !== null && !("num" in value)) {
    if (!("length" in value)) badCall("expected a number array");
    return Array.from(/** @type {ArrayLike<unknown>} */ (value), item => mapNumbers(item, convert));
  }
  return convert(value);
}

/** @param {Functions} f64 @param {Functions} f32 */
function installNumberForms(f64, f32) {
  for (const [member, kinds, forms, exact] of NUMBER_FORMS) {
    for (const functions of [f64, f32]) {
      for (const suffix of forms) {
        functions[member + suffix] = (...args) => {
          if (args.length !== kinds.length) badCall(`wrong argument count: ${member}${suffix}`);
          if (suffix === "F32") {
            const converted = args.map((arg, i) => kinds[i] === "whole" ? arg
              : mapNumbers(arg, value => {
                if (typeof value !== "number") badCall("expected a number");
                return Math.fround(value);
              }));
            const output = f32[member](...converted);
            if (typeof output === "number") return Math.fround(output);
            if (Array.isArray(output)) return Object.freeze(mapNumbers(output, Math.fround));
            return Object.freeze(Object.fromEntries(Object.entries(output).map(([key, value]) => [key, Math.fround(value)])));
          }
          const ratios = args.map((arg, i) => kinds[i] === "whole" ? arg
            : mapNumbers(arg, value => inputRatio(value, suffix === "I64")));
          const numbers = ratios.map((arg, i) => kinds[i] === "whole" ? arg
            : mapNumbers(arg, value => {
              const rounded = Number(value.num) / Number(value.den);
              if (!exact && value.den === 1n && BigInt(rounded) !== value.num) {
                badCall("integer cannot be represented exactly as double");
              }
              return rounded;
            }));
          const plain = f64[member](...numbers);
          return exact ? exact(...ratios) : plain;
        };
      }
    }
  }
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
    /**
     * Measured call: every argument is a number (exact) or a {value, stdDev} record.
     * @param {string} member @param {string} name @param {string[]} labels
     * @param {ReadonlyArray<unknown>} args
     */
    function measured(member, name, labels, args) {
      const inputs = MEMBERS.find(row => row[0] === member)?.[2].split(" ") ?? [];
      const values = [], deviations = [];
      args.forEach((arg, i) => {
        const input = inputs[i] ?? String(i);
        if (typeof arg === "number") { values.push(arg); deviations.push(0); return; }
        const plain = typeof arg === "object" && arg !== null
          && [Object.prototype, null].includes(Object.getPrototypeOf(arg));
        if (!plain || !isRecord(arg) || Object.keys(arg).length !== 2) {
          const kind = typeof arg === "object" && arg !== null && !Array.isArray(arg);
          if (kind) {
            badCall(`${input}: a RiceMath Uncertain object loses correlation; pass {value, stdDev} records and propagate with the gradient`);
          }
          badCall(`${input}: expected a number or a {value, stdDev} record`);
        }
        const {value, stdDev} = arg;
        if (typeof value !== "number") badCall(`${input}: value must be a number`);
        if (typeof stdDev !== "number" || !Number.isFinite(stdDev) || stdDev < 0) {
          throw new ExtremeError(STATUS.INVALID_INPUT, "invalid_input", "stdDev",
            `stdDev of ${input} is negative, infinite or NaN`);
        }
        values.push(value); deviations.push(stdDev);
      });
      const number = functionNames.indexOf(name);
      const all = [...values, ...deviations];
      const pointer = exports.rm_extreme_wasm_args(all.length);
      if (!pointer) badCall("argument allocation failed");
      new Float64Array(exports.memory.buffer, pointer, all.length).set(all);
      const status = exports[entry.endsWith("_f32") ? "rm_extreme_wasm_call_u_f32" : "rm_extreme_wasm_call_u"](number);
      if (status !== STATUS.OK) {
        const detail = exports.rm_extreme_wasm_error_ptr();
        const field = text(detail + 48);
        throw new ExtremeError(status, text(exports.rm_extreme_wasm_status_name(status)),
          field === "std_dev" ? "stdDev" : field, text(detail + 80));
      }
      const width = values.length + 4;
      const length = exports.rm_extreme_wasm_result_len();
      const flat = new Float64Array(exports.memory.buffer, exports.rm_extreme_wasm_result_ptr(), length);
      const textBase = exports.rm_extreme_wasm_text_ptr();
      const nearLimit = /** @type {string[]} */ ([]);
      /** @type {Record<string, string>} */
      const unavailable = {};
      const rows = Array.from({length: length / width}, (_, k) => {
        const row = flat.subarray(k * width, (k + 1) * width);
        const note = row[3] >= 0 ? text(textBase + row[3]) : "";
        const label = labels[k] ?? "value";
        if (row[0] === 0) { unavailable[label] = note; return null; }
        if (note && !nearLimit.includes(note)) nearLimit.push(note);
        return Object.freeze({value: row[1], stdDev: row[2], gradient: Object.freeze(Array.from(row.subarray(4)))});
      });
      if (nearLimit.length) console.warn(`near_limit: ${nearLimit.join(", ")}`);
      const meta = {near_limit: Object.freeze(nearLimit), unavailable: Object.freeze(unavailable)};
      if (labels.length === 0) return Object.freeze({...rows[0], ...meta});
      return Object.freeze({...Object.fromEntries(labels.map((l, k) => [l, rows[k]])), ...meta});
    }
    /** @type {Functions} */
    const functions = {call};
    for (const [member, name, argumentsText] of MEMBERS) {
      /** @param {...Argument} args */
      functions[member] = (...args) => {
        if (args.length !== argumentsText.split(" ").length) badCall(`wrong argument count: ${name}`);
        const flat = args.flatMap(arg => typeof arg === "number" ? [arg]
          : Array.from(/** @type {ArrayLike<number | ReadonlyArray<number>>} */ (arg)).flat());
        try {
          return result(name, [...call(name, flat)]);
        } catch (error) {
          // Records are looked for only after the plain path has failed.
          const labels = MEASURED.get(name);
          if (labels && error instanceof ExtremeError && error.status === STATUS.BAD_CALL
            && args.some(arg => typeof arg === "object" && arg !== null && !Array.isArray(arg))) {
            return measured(member, name, [...labels], args);
          }
          throw error;
        }
      };
    }
    return functions;
  }
  const f64 = precision("rm_extreme_wasm_call"), f32 = precision("rm_extreme_wasm_call_f32");
  installNumberForms(f64, f32);
  return Object.freeze({version, exports, functionNames,
    f64: Object.freeze(f64), f32: Object.freeze(f32)});
}
