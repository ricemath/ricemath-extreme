import { ExtremeError } from "../../wasm/js/extreme.js";
import { call, engine } from "./engine.ts";

/**
 * The GEV probability density of block maxima at x.
 * @customfunction GEV_PDF
 * @param x Finite observation, in data units; density is zero outside the support.
 * @param loc Finite location, in data units.
 * @param scale Finite positive scale, in data units.
 * @param shape Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0.
 * @returns Density, in inverse data units.
 */
export function gev_pdf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gevPdf(x, loc, scale, shape));
}

/**
 * The natural logarithm of the GEV probability density at x.
 * @customfunction GEV_LN_PDF
 * @param x Finite observation, in data units; requires x inside the support.
 * @param loc Finite location, in data units.
 * @param scale Finite positive scale, in data units.
 * @param shape Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0.
 * @returns Natural log density, with density measured in inverse data units.
 */
export function gev_ln_pdf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gevLnPdf(x, loc, scale, shape));
}

/**
 * The GEV cumulative probability P(X <= x) for block maxima.
 * @customfunction GEV_CDF
 * @param x Finite observation, in data units; probability is zero or one outside the support.
 * @param loc Finite location, in data units.
 * @param scale Finite positive scale, in data units.
 * @param shape Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0.
 * @returns Unitless probability in [0, 1].
 */
export function gev_cdf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gevCdf(x, loc, scale, shape));
}

/**
 * The GEV exceedance probability P(X > x), computed directly for upper tails.
 * @customfunction GEV_SF
 * @param x Finite observation, in data units; probability is zero or one outside the support.
 * @param loc Finite location, in data units.
 * @param scale Finite positive scale, in data units.
 * @param shape Finite shape, unitless; support is 1 + shape * (x - loc) / scale > 0.
 * @returns Unitless probability in [0, 1].
 */
export function gev_sf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gevSf(x, loc, scale, shape));
}

/** The GEV quantile.
 * @customfunction GEV_QUANTILE
 * @param p Finite unitless probability in [0, 1]; endpoints require finite support ends.
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Value in data units; an unbounded endpoint has no value. */
export function gev_quantile(p: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gevQuantile(p, loc, scale, shape));
}

/** The GPD probability density.
 * @customfunction GPD_PDF
 * @param x Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Density in inverse data units. */
export function gpd_pdf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdPdf(x, loc, scale, shape));
}

/** The GPD natural log density.
 * @customfunction GPD_LN_PDF
 * @param x Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Log density, with density in inverse data units. */
export function gpd_ln_pdf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdLnPdf(x, loc, scale, shape));
}

/** The GPD cumulative probability.
 * @customfunction GPD_CDF
 * @param x Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Unitless probability in [0, 1]. */
export function gpd_cdf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdCdf(x, loc, scale, shape));
}

/** The GPD exceedance probability.
 * @customfunction GPD_SF
 * @param x Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Unitless probability in [0, 1]. */
export function gpd_sf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdSf(x, loc, scale, shape));
}

/** The GPD quantile.
 * @customfunction GPD_QUANTILE
 * @param p Finite unitless probability in [0, 1]; endpoints require finite support ends.
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Value in data units; an unbounded endpoint has no value. */
export function gpd_quantile(p: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdQuantile(p, loc, scale, shape));
}

/** Sum of natural log densities for the GEV.
 * @customfunction GEV_LOG_LIKELIHOOD
 * @param data Nonempty finite range in data units, read row by row, in any order.
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Sum of log densities, with densities in inverse data units. */
export function gev_log_likelihood(
  data: number[][],
  loc: number,
  scale: number,
  shape: number,
): number {
  return call((): number => engine().f64.gevLogLikelihood(loc, scale, shape, data.flat()));
}

/** Log-likelihood gradient for the GEV.
 * @customfunction GEV_SCORE
 * @param data Nonempty finite range in data units, read row by row, in any order.
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Column in loc, scale, shape order; derivative units follow these parameters. */
export function gev_score(data: number[][], loc: number, scale: number, shape: number): number[][] {
  return call((): number[][] =>
    engine()
      .f64.gevScore(loc, scale, shape, data.flat())
      .map((value): number[] => [value]),
  );
}

/** Negative log-likelihood Hessian for the GEV.
 * @customfunction GEV_OBSERVED_INFORMATION
 * @param data Nonempty finite range in data units, read row by row, in any order.
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Matrix in loc, scale, shape order; derivative units follow these parameters. */
export function gev_observed_information(
  data: number[][],
  loc: number,
  scale: number,
  shape: number,
): number[][] {
  return call((): number[][] =>
    engine()
      .f64.gevObservedInformation(loc, scale, shape, data.flat())
      .map((row): number[] => [...row]),
  );
}

/** Sum of natural log densities for the GPD.
 * @customfunction GPD_LOG_LIKELIHOOD
 * @param data Nonempty finite range in data units, read row by row, in any order.
 * @param threshold Finite known threshold in data units; pass observations in original units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Sum of log densities, with densities in inverse data units. */
export function gpd_log_likelihood(
  data: number[][],
  threshold: number,
  scale: number,
  shape: number,
): number {
  return call((): number => engine().f64.gpdLogLikelihood(threshold, scale, shape, data.flat()));
}

/** Log-likelihood gradient for the GPD.
 * @customfunction GPD_SCORE
 * @param data Nonempty finite range in data units, read row by row, in any order.
 * @param threshold Finite known threshold in data units; pass observations in original units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Column in scale, shape order; derivative units follow these parameters. */
export function gpd_score(
  data: number[][],
  threshold: number,
  scale: number,
  shape: number,
): number[][] {
  return call((): number[][] =>
    engine()
      .f64.gpdScore(threshold, scale, shape, data.flat())
      .map((value): number[] => [value]),
  );
}

/** Negative log-likelihood Hessian for the GPD.
 * @customfunction GPD_OBSERVED_INFORMATION
 * @param data Nonempty finite range in data units, read row by row, in any order.
 * @param threshold Finite known threshold in data units; pass observations in original units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Matrix in scale, shape order; derivative units follow these parameters. */
export function gpd_observed_information(
  data: number[][],
  threshold: number,
  scale: number,
  shape: number,
): number[][] {
  return call((): number[][] =>
    engine()
      .f64.gpdObservedInformation(threshold, scale, shape, data.flat())
      .map((row): number[] => [...row]),
  );
}

/** GEV log-likelihood of descending r-largest blocks.
 * @customfunction GEV_R_LARGEST_LOG_LIKELIHOOD
 * @param data Finite range in data units, descending within each block; length is a positive multiple of r.
 * @param r Integer number of values per block, from 1 through 4294967295, unitless.
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Sum of log densities, with densities in inverse data units. */
export function gev_r_largest_log_likelihood(
  data: number[][],
  r: number,
  loc: number,
  scale: number,
  shape: number,
): number {
  if (!Number.isInteger(r) || r < 1 || r > 4294967295)
    return call((): never => {
      throw new ExtremeError(1, "invalid_input", "r", "must be an integer in [1, 4294967295]");
    });
  return call((): number =>
    engine().f64.gevRLargestLogLikelihood(r, loc, scale, shape, data.flat()),
  );
}

/** Point process log-likelihood of threshold exceedances.
 * @customfunction POINT_PROCESS_LOG_LIKELIHOOD
 * @param data Finite exceedances above threshold, in data units, row by row; may be empty.
 * @param threshold Finite known threshold in data units; pass observations in original units.
 * @param blocks Finite positive observation duration in blocks.
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Log-likelihood, with observations in data units. */
export function point_process_log_likelihood(
  data: number[][],
  threshold: number,
  blocks: number,
  loc: number,
  scale: number,
  shape: number,
): number {
  return call((): number =>
    engine().f64.pointProcessLogLikelihood(threshold, blocks, loc, scale, shape, data.flat()),
  );
}

/** Maximum likelihood GPD fit at a known threshold.
 * @customfunction GPD_FIT_MLE
 * @param data At least three finite, nonconstant observations >= threshold, in data units, row by row.
 * @param threshold Finite known threshold in data units; pass observations in original units.
 * @returns Row [loc, scale, shape]; loc and scale in data units, shape unitless. */
export function gpd_fit_mle(data: number[][], threshold: number): number[][] {
  return call((): number[][] =>
    ((): number[][] => {
      const v = engine().f64.gpdFitMle(threshold, data.flat());
      return [[v.loc, v.scale, v.shape]];
    })(),
  );
}

/** GPD log-likelihood maximized over scale at fixed shape.
 * @customfunction GPD_PROFILE_LOG_LIKELIHOOD
 * @param data At least three finite, nonconstant observations >= threshold, in data units, row by row.
 * @param threshold Finite known threshold in data units; pass observations in original units.
 * @param shape Finite unitless shape; a finite profile requires shape > -1.
 * @returns Column [scale_hat, log_likelihood]; scale in data units, log density sum. */
export function gpd_profile_log_likelihood(
  data: number[][],
  threshold: number,
  shape: number,
): number[][] {
  return call((): number[][] =>
    engine()
      .f64.gpdProfileLogLikelihood(threshold, shape, data.flat())
      .map((v): number[] => [v]),
  );
}

/** Shape endpoints at a profile likelihood-ratio deviance.
 * @customfunction GPD_SHAPE_PROFILE_INTERVAL
 * @param data At least three finite, nonconstant observations >= threshold, in data units, row by row.
 * @param threshold Finite known threshold in data units; pass observations in original units.
 * @param critical Finite positive unitless likelihood-ratio deviance.
 * @returns Column [lower, upper] of unitless shapes within [-0.99, 3]. */
export function gpd_shape_profile_interval(
  data: number[][],
  threshold: number,
  critical: number,
): number[][] {
  return call((): number[][] =>
    engine()
      .f64.gpdShapeProfileInterval(threshold, critical, data.flat())
      .map((v): number[] => [v]),
  );
}

/** Population mean of the GEV.
 * @customfunction GEV_MEAN
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 1.
 * @returns Mean in data units. */
export function gev_mean(loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gevMean(loc, scale, shape));
}

/** Population variance of the GEV.
 * @customfunction GEV_VARIANCE
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 0.5.
 * @returns Variance in squared data units. */
export function gev_variance(loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gevVariance(loc, scale, shape));
}

/** Population l-moments of the GEV.
 * @customfunction GEV_L_MOMENTS
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 1.
 * @returns Row [l1, l2, l3, t3]; first three in data units, t3 unitless. */
export function gev_l_moments(loc: number, scale: number, shape: number): number[][] {
  return call((): number[][] =>
    ((): number[][] => {
      const v = engine().f64.gevLMoments(loc, scale, shape);
      return [[v.l1, v.l2, v.l3, v.t3]];
    })(),
  );
}

/** Population mean of the GPD.
 * @customfunction GPD_MEAN
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 1.
 * @returns Mean in data units. */
export function gpd_mean(loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdMean(loc, scale, shape));
}

/** Population variance of the GPD.
 * @customfunction GPD_VARIANCE
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 0.5.
 * @returns Variance in squared data units. */
export function gpd_variance(loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdVariance(loc, scale, shape));
}

/** Population l-moments of the GPD.
 * @customfunction GPD_L_MOMENTS
 * @param loc Finite location in data units; the GPD threshold.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 1.
 * @returns Row [l1, l2, l3, t3]; first three in data units, t3 unitless. */
export function gpd_l_moments(loc: number, scale: number, shape: number): number[][] {
  return call((): number[][] =>
    ((): number[][] => {
      const v = engine().f64.gpdLMoments(loc, scale, shape);
      return [[v.l1, v.l2, v.l3, v.t3]];
    })(),
  );
}

/** Population GEV L-kurtosis.
 * @customfunction GEV_L_KURTOSIS
 * @param shape Finite unitless shape; finite results require shape < 1.
 * @returns Unitless L-kurtosis. */
export function gev_l_kurtosis(shape: number): number {
  return call((): number => engine().f64.gevLKurtosis(shape));
}
