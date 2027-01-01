/** Results use JavaScript numbers for both precisions. */
export type Params = Readonly<{ loc: number; scale: number; shape: number }>;
export type LMoments = Readonly<{ l1: number; l2: number; l3: number; t3: number }>;
export type Data = ArrayLike<number>;
export type Pair = readonly [number, number];
export type Triple = readonly [number, number, number];
export type Covariance = readonly [Triple, Triple, Triple];
export type Matrix2 = readonly [Pair, Pair];
/** A measured input: a value and its standard deviation (independent of the other inputs). */
export type MeasuredInput = Readonly<{ value: number; stdDev: number }>;
/** A plain number is exact; a record is measured. */
export type Input = number | MeasuredInput;
/** One measured output: the value, its standard deviation and the gradient for all inputs in call order. */
export type Output = Readonly<{ value: number; stdDev: number; gradient: ReadonlyArray<number> }>;
/** Added to every measured result: inputs near a limit and the reason of each unavailable output. */
export type Notes = Readonly<{ near_limit: ReadonlyArray<string>; unavailable: Readonly<Record<string, string>> }>;
export type Measured = Output & Notes;
export type MeasuredLMoments = Readonly<{ l1: Output | null; l2: Output | null; l3: Output | null }> & Notes;
export type MeasuredGevGradient = Readonly<{ loc: Output | null; scale: Output | null; shape: Output | null }> & Notes;
export type MeasuredGpdGradient = Readonly<{ rate: Output | null; scale: Output | null; shape: Output | null }> & Notes;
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
export type Ratio = Readonly<{num: bigint; den: bigint}>;
export type RatioInput = bigint | Ratio;
export type RatioData = ArrayLike<RatioInput>;
export type RatioTriple = readonly [RatioInput, RatioInput, RatioInput];
export type IntegerTriple = readonly [bigint, bigint, bigint];
export type IntegerCovariance = readonly [IntegerTriple, IntegerTriple, IntegerTriple];
export type RatioCovariance = readonly [RatioTriple, RatioTriple, RatioTriple];
export interface Functions {
  // NUMBER_FORMS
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
  gevReturnLevel(period: Input, loc: Input, scale: Input, shape: Input): Measured;
  gpdReturnLevel(period: number, rate: number, threshold: number, scale: number, shape: number): number;
  gpdReturnLevel(period: Input, rate: Input, threshold: Input, scale: Input, shape: Input): Measured;
  gpdMeanExcess(level: number, threshold: number, scale: number, shape: number): number;
  gpdMeanExcess(level: Input, threshold: Input, scale: Input, shape: Input): Measured;
  gevReturnLevelGradient(period: number, loc: number, scale: number, shape: number): Triple;
  gevReturnLevelGradient(period: Input, loc: Input, scale: Input, shape: Input): MeasuredGevGradient;
  gevReturnLevelVariance(period: number, loc: number, scale: number, shape: number, cov: Covariance): number;
  gpdReturnLevelGradient(period: number, rate: number, threshold: number, scale: number, shape: number): Triple;
  gpdReturnLevelGradient(period: Input, rate: Input, threshold: Input, scale: Input, shape: Input): MeasuredGpdGradient;
  gpdReturnLevelVariance(period: number, rate: number, threshold: number, scale: number, shape: number, cov: Covariance): number;
  gevPdf(x: number, loc: number, scale: number, shape: number): number;
  gevPdf(x: Input, loc: Input, scale: Input, shape: Input): Measured;
  gevLnPdf(x: number, loc: number, scale: number, shape: number): number;
  gevLnPdf(x: Input, loc: Input, scale: Input, shape: Input): Measured;
  gevCdf(x: number, loc: number, scale: number, shape: number): number;
  gevCdf(x: Input, loc: Input, scale: Input, shape: Input): Measured;
  gevSf(x: number, loc: number, scale: number, shape: number): number;
  gevSf(x: Input, loc: Input, scale: Input, shape: Input): Measured;
  gevQuantile(p: number, loc: number, scale: number, shape: number): number;
  gevQuantile(p: Input, loc: Input, scale: Input, shape: Input): Measured;
  gpdPdf(x: number, loc: number, scale: number, shape: number): number;
  gpdPdf(x: Input, loc: Input, scale: Input, shape: Input): Measured;
  gpdLnPdf(x: number, loc: number, scale: number, shape: number): number;
  gpdLnPdf(x: Input, loc: Input, scale: Input, shape: Input): Measured;
  gpdCdf(x: number, loc: number, scale: number, shape: number): number;
  gpdCdf(x: Input, loc: Input, scale: Input, shape: Input): Measured;
  gpdSf(x: number, loc: number, scale: number, shape: number): number;
  gpdSf(x: Input, loc: Input, scale: Input, shape: Input): Measured;
  gpdQuantile(p: number, loc: number, scale: number, shape: number): number;
  gpdQuantile(p: Input, loc: Input, scale: Input, shape: Input): Measured;
  gevMean(loc: number, scale: number, shape: number): number;
  gevMean(loc: Input, scale: Input, shape: Input): Measured;
  gevVariance(loc: number, scale: number, shape: number): number;
  gevVariance(loc: Input, scale: Input, shape: Input): Measured;
  gpdMean(loc: number, scale: number, shape: number): number;
  gpdMean(loc: Input, scale: Input, shape: Input): Measured;
  gpdVariance(loc: number, scale: number, shape: number): number;
  gpdVariance(loc: Input, scale: Input, shape: Input): Measured;
  gevLMoments(loc: number, scale: number, shape: number): LMoments;
  gevLMoments(loc: Input, scale: Input, shape: Input): MeasuredLMoments;
  gpdLMoments(loc: number, scale: number, shape: number): LMoments;
  gpdLMoments(loc: Input, scale: Input, shape: Input): MeasuredLMoments;
  gpdProfileLogLikelihood(threshold: number, shape: number, data: Data): Pair;
  gpdShapeProfileInterval(threshold: number, critical: number, data: Data): Pair;
  gevRLargestLogLikelihood(r: number, loc: number, scale: number, shape: number, data: Data): number;
  pointProcessLogLikelihood(threshold: number, blocks: number, loc: number, scale: number, shape: number, data: Data): number;
  gevScore(loc: number, scale: number, shape: number, data: Data): Triple;
  gevObservedInformation(loc: number, scale: number, shape: number, data: Data): Covariance;
  gpdScore(threshold: number, scale: number, shape: number, data: Data): Pair;
  gpdObservedInformation(threshold: number, scale: number, shape: number, data: Data): Matrix2;
  gevLKurtosis(shape: number): number;
  gevLKurtosis(shape: Input): Measured;
  gpdLKurtosis(shape: number): number;
  gpdLKurtosis(shape: Input): Measured;
  gevReturnPeriod(level: number, loc: number, scale: number, shape: number): number;
  gevReturnPeriod(level: Input, loc: Input, scale: Input, shape: Input): Measured;
  gpdReturnPeriod(level: number, rate: number, threshold: number, scale: number, shape: number): number;
  gpdReturnPeriod(level: Input, rate: Input, threshold: Input, scale: Input, shape: Input): Measured;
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
