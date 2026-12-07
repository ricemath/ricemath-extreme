/** Results use JavaScript numbers for both precisions. */
export type Params = Readonly<{ loc: number; scale: number; shape: number }>;
export type LMoments = Readonly<{ l1: number; l2: number; l3: number; t3: number }>;
export type Data = ArrayLike<number>;
export type Pair = readonly [number, number];
export type Triple = readonly [number, number, number];
export type Covariance = readonly [Triple, Triple, Triple];
export type Matrix2 = readonly [Pair, Pair];
export const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NO_CONVERGENCE: 3;
  NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100;
}>;
export class ExtremeError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
export interface Functions {
  call(name: string, args: Data): ReadonlyArray<number>;
  sampleLMoments(data: Data): LMoments;
  gevFitPwm(data: Data): Params;
  gpdFitPwm(threshold: number, data: Data): Params;
  gevFitMle(data: Data): Params;
  gpdFitMle(threshold: number, data: Data): Params;
  gevLogLikelihood(loc: number, scale: number, shape: number, data: Data): number;
  gpdLogLikelihood(threshold: number, scale: number, shape: number, data: Data): number;
  meanExcess(threshold: number, data: Data): number;
  gevReturnLevel(period: number, loc: number, scale: number, shape: number): number;
  gpdReturnLevel(period: number, rate: number, threshold: number, scale: number, shape: number): number;
  gpdMeanExcess(level: number, threshold: number, scale: number, shape: number): number;
  gevReturnLevelGradient(period: number, loc: number, scale: number, shape: number): Triple;
  gevReturnLevelVariance(period: number, loc: number, scale: number, shape: number, cov: Covariance): number;
  gpdReturnLevelGradient(period: number, rate: number, threshold: number, scale: number, shape: number): Triple;
  gpdReturnLevelVariance(period: number, rate: number, threshold: number, scale: number, shape: number, cov: Covariance): number;
  gevPdf(x: number, loc: number, scale: number, shape: number): number;
  gevLnPdf(x: number, loc: number, scale: number, shape: number): number;
  gevCdf(x: number, loc: number, scale: number, shape: number): number;
  gevSf(x: number, loc: number, scale: number, shape: number): number;
  gevQuantile(p: number, loc: number, scale: number, shape: number): number;
  gpdPdf(x: number, loc: number, scale: number, shape: number): number;
  gpdLnPdf(x: number, loc: number, scale: number, shape: number): number;
  gpdCdf(x: number, loc: number, scale: number, shape: number): number;
  gpdSf(x: number, loc: number, scale: number, shape: number): number;
  gpdQuantile(p: number, loc: number, scale: number, shape: number): number;
  gevMean(loc: number, scale: number, shape: number): number;
  gevVariance(loc: number, scale: number, shape: number): number;
  gpdMean(loc: number, scale: number, shape: number): number;
  gpdVariance(loc: number, scale: number, shape: number): number;
  gevLMoments(loc: number, scale: number, shape: number): LMoments;
  gpdLMoments(loc: number, scale: number, shape: number): LMoments;
  gpdProfileLogLikelihood(threshold: number, shape: number, data: Data): Pair;
  gpdShapeProfileInterval(threshold: number, critical: number, data: Data): Pair;
  gevRLargestLogLikelihood(r: number, loc: number, scale: number, shape: number, data: Data): number;
  pointProcessLogLikelihood(threshold: number, blocks: number, loc: number, scale: number, shape: number, data: Data): number;
  gevScore(loc: number, scale: number, shape: number, data: Data): Triple;
  gevObservedInformation(loc: number, scale: number, shape: number, data: Data): Covariance;
  gpdScore(threshold: number, scale: number, shape: number, data: Data): Pair;
  gpdObservedInformation(threshold: number, scale: number, shape: number, data: Data): Matrix2;
  gevLKurtosis(shape: number): number;
  gpdLKurtosis(shape: number): number;
  gevReturnPeriod(level: number, loc: number, scale: number, shape: number): number;
  gpdReturnPeriod(level: number, rate: number, threshold: number, scale: number, shape: number): number;
  gevReturnLevelInterval(period: number, loc: number, scale: number, shape: number, cov: Covariance, z: number): Pair;
  gpdReturnLevelInterval(period: number, rate: number, threshold: number, scale: number, shape: number, cov: Covariance, z: number): Pair;
  runsClusterCount(threshold: number, run: number, data: Data): number;
  runsExtremalIndex(threshold: number, run: number, data: Data): number;
  intervalsExtremalIndex(threshold: number, data: Data): number;
  hillEstimator(k: number, data: Data): number;
  momentEstimator(k: number, data: Data): number;
  pickandsEstimator(k: number, data: Data): number;
}
export interface ExtremeModule {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: ReadonlyArray<string>;
  readonly f64: Readonly<Functions>;
  readonly f32: Readonly<Functions>;
}
/** With no argument, loads ricemath_extreme.wasm packaged next to extreme.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<ExtremeModule>;
