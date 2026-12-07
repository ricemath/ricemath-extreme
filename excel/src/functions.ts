import { ExtremeError } from "../../wasm/js/extreme.js";
import type { Covariance } from "../../wasm/js/extreme.js";
import { call, engine } from "./engine.ts";

type Grid = number[][];
function column(values: readonly number[]): Grid {
  return values.map((value): number[] => [value]);
}
function matrix(rows: readonly (readonly number[])[]): Grid {
  return rows.map((row): number[] => [...row]);
}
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
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; p = 0 requires shape > 0, and p = 1 requires shape < 0.
 * @returns Value in data units; an unbounded endpoint has no value. */
export function gev_quantile(p: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gevQuantile(p, loc, scale, shape));
}
/** The GPD probability density.
 * @customfunction GPD_PDF
 * @param x Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.
 * @param loc Finite known threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Density in inverse data units. */
export function gpd_pdf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdPdf(x, loc, scale, shape));
}
/** The GPD natural log density.
 * @customfunction GPD_LN_PDF
 * @param x Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.
 * @param loc Finite known threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Log density, with density in inverse data units. */
export function gpd_ln_pdf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdLnPdf(x, loc, scale, shape));
}
/** The GPD cumulative probability.
 * @customfunction GPD_CDF
 * @param x Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.
 * @param loc Finite known threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Unitless probability in [0, 1]. */
export function gpd_cdf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdCdf(x, loc, scale, shape));
}
/** The GPD exceedance probability.
 * @customfunction GPD_SF
 * @param x Finite observation in data units; GPD support is x >= loc and 1 + shape * (x-loc)/scale > 0.
 * @param loc Finite known threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Unitless probability in [0, 1]. */
export function gpd_sf(x: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdSf(x, loc, scale, shape));
}
/** The GPD quantile.
 * @customfunction GPD_QUANTILE
 * @param p Finite unitless probability in [0, 1]; p = 0 returns loc.
 * @param loc Finite known threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; p = 1 requires shape < 0 for a finite upper end.
 * @returns Value in data units; an unbounded endpoint has no value. */
export function gpd_quantile(p: number, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdQuantile(p, loc, scale, shape));
}
/** Sum of natural log densities for the GEV.
 * @customfunction GEV_LOG_LIKELIHOOD
 * @param data Nonempty finite range in data units, read row by row, in any order.
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Sum of log densities, with densities in inverse data units. */
export function gev_log_likelihood(data: Grid, loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gevLogLikelihood(loc, scale, shape, data.flat()));
}
/** Log-likelihood gradient for the GEV.
 * @customfunction GEV_SCORE
 * @param data Nonempty finite range in data units, read row by row, in any order.
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Column in loc, scale, shape order; derivative units follow these parameters. */
export function gev_score(data: Grid, loc: number, scale: number, shape: number): Grid {
  return call((): Grid => column(engine().f64.gevScore(loc, scale, shape, data.flat())));
}
/** Negative log-likelihood Hessian for the GEV.
 * @customfunction GEV_OBSERVED_INFORMATION
 * @param data Nonempty finite range in data units, read row by row, in any order.
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Matrix in loc, scale, shape order; derivative units follow these parameters. */
export function gev_observed_information(
  data: Grid,
  loc: number,
  scale: number,
  shape: number,
): Grid {
  return call((): Grid =>
    matrix(engine().f64.gevObservedInformation(loc, scale, shape, data.flat())),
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
  data: Grid,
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
export function gpd_score(data: Grid, threshold: number, scale: number, shape: number): Grid {
  return call((): Grid => column(engine().f64.gpdScore(threshold, scale, shape, data.flat())));
}
/** Negative log-likelihood Hessian for the GPD.
 * @customfunction GPD_OBSERVED_INFORMATION
 * @param data Nonempty finite range in data units, read row by row, in any order.
 * @param threshold Finite known threshold in data units; pass observations in original units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Matrix in scale, shape order; derivative units follow these parameters. */
export function gpd_observed_information(
  data: Grid,
  threshold: number,
  scale: number,
  shape: number,
): Grid {
  return call((): Grid =>
    matrix(engine().f64.gpdObservedInformation(threshold, scale, shape, data.flat())),
  );
}
/** GEV log-likelihood of descending r-largest blocks.
 * @customfunction GEV_R_LARGEST_LOG_LIKELIHOOD
 * @param data Finite range in data units, descending within each block; length is a positive multiple of r.
 * @param r Integer number of values per block, from 1 through 4294967295, unitless.
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Sum of log densities, with densities in inverse data units. */
export function gev_r_largest_log_likelihood(
  data: Grid,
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
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; observations must be inside the support for log densities.
 * @returns Log-likelihood, with observations in data units. */
export function point_process_log_likelihood(
  data: Grid,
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
export function gpd_fit_mle(data: Grid, threshold: number): Grid {
  return call((): Grid => {
    const v = engine().f64.gpdFitMle(threshold, data.flat());
    return [[v.loc, v.scale, v.shape]];
  });
}
/** GPD log-likelihood maximized over scale at fixed shape.
 * @customfunction GPD_PROFILE_LOG_LIKELIHOOD
 * @param data At least three finite, nonconstant observations >= threshold, in data units, row by row.
 * @param threshold Finite known threshold in data units; pass observations in original units.
 * @param shape Finite unitless shape; a finite profile requires shape > -1.
 * @returns Column [scale_hat, log_likelihood]; scale in data units, log density sum. */
export function gpd_profile_log_likelihood(data: Grid, threshold: number, shape: number): Grid {
  return call((): Grid =>
    column(engine().f64.gpdProfileLogLikelihood(threshold, shape, data.flat())),
  );
}
/** Shape endpoints at a profile likelihood-ratio deviance.
 * @customfunction GPD_SHAPE_PROFILE_INTERVAL
 * @param data At least three finite, nonconstant observations >= threshold, in data units, row by row.
 * @param threshold Finite known threshold in data units; pass observations in original units.
 * @param critical Finite positive unitless likelihood-ratio deviance.
 * @returns Column [lower, upper] of unitless shapes within [-0.99, 3]. */
export function gpd_shape_profile_interval(data: Grid, threshold: number, critical: number): Grid {
  return call((): Grid =>
    column(engine().f64.gpdShapeProfileInterval(threshold, critical, data.flat())),
  );
}
/** Population mean of the GEV.
 * @customfunction GEV_MEAN
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 1.
 * @returns Mean in data units. */
export function gev_mean(loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gevMean(loc, scale, shape));
}
/** Population variance of the GEV.
 * @customfunction GEV_VARIANCE
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 0.5.
 * @returns Variance in squared data units. */
export function gev_variance(loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gevVariance(loc, scale, shape));
}
/** Population l-moments of the GEV.
 * @customfunction GEV_L_MOMENTS
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 1.
 * @returns Row [l1, l2, l3, t3]; first three in data units, t3 unitless. */
export function gev_l_moments(loc: number, scale: number, shape: number): Grid {
  return call((): Grid => {
    const v = engine().f64.gevLMoments(loc, scale, shape);
    return [[v.l1, v.l2, v.l3, v.t3]];
  });
}
/** Population mean of the GPD.
 * @customfunction GPD_MEAN
 * @param loc Finite known threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 1.
 * @returns Mean in data units. */
export function gpd_mean(loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdMean(loc, scale, shape));
}
/** Population variance of the GPD.
 * @customfunction GPD_VARIANCE
 * @param loc Finite known threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 0.5.
 * @returns Variance in squared data units. */
export function gpd_variance(loc: number, scale: number, shape: number): number {
  return call((): number => engine().f64.gpdVariance(loc, scale, shape));
}
/** Population l-moments of the GPD.
 * @customfunction GPD_L_MOMENTS
 * @param loc Finite known threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape; finite results require shape < 1.
 * @returns Row [l1, l2, l3, t3]; first three in data units, t3 unitless. */
export function gpd_l_moments(loc: number, scale: number, shape: number): Grid {
  return call((): Grid => {
    const v = engine().f64.gpdLMoments(loc, scale, shape);
    return [[v.l1, v.l2, v.l3, v.t3]];
  });
}
/** Population GEV L-kurtosis.
 * @customfunction GEV_L_KURTOSIS
 * @param shape Finite unitless shape; finite results require shape < 1.
 * @returns Unitless L-kurtosis. */
export function gev_l_kurtosis(shape: number): number {
  return call((): number => engine().f64.gevLKurtosis(shape));
}

function integer(value: number, name: string): number {
  if (!Number.isInteger(value) || value < 1 || value > 4294967295)
    throw new ExtremeError(1, "invalid_input", name, "must be an integer in [1, 4294967295]");
  return value;
}
function covariance(cov: Grid): Covariance {
  if (cov.length !== 3 || cov.some((row): boolean => row.length !== 3))
    throw new ExtremeError(100, "bad_call", "cov", "must be a 3 by 3 range");
  return cov as unknown as Covariance;
}
/** Population GPD L-kurtosis.
 * @customfunction GPD_L_KURTOSIS
 * @param shape Finite unitless shape below 1.
 * @returns Unitless L-kurtosis. */
export function gpd_l_kurtosis(shape: number): number {
  return call((): number => engine().f64.gpdLKurtosis(shape));
}
/** GEV return level.
 * @customfunction GEV_RETURN_LEVEL
 * @param period Finite blocks > 1.
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape.
 * @returns Level in data units. */
// prettier-ignore
export function gev_return_level(
  period: number,
  loc: number,
  scale: number,
  shape: number,
): number {
  return call((): number => engine().f64.gevReturnLevel(period, loc, scale, shape));
};
/** GEV return level gradient.
 * @customfunction GEV_RETURN_LEVEL_GRADIENT
 * @param period Finite blocks > 1.
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape.
 * @returns Column in loc, scale, shape order; derivative units are 1, 1, data. */
// prettier-ignore
export function gev_return_level_gradient(
  period: number,
  loc: number,
  scale: number,
  shape: number,
): Grid {
  return call((): Grid => column(engine().f64.gevReturnLevelGradient(period, loc, scale, shape)));
};
/** GEV return level variance.
 * @customfunction GEV_RETURN_LEVEL_VARIANCE
 * @param period Finite blocks > 1.
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape.
 * @param cov Finite symmetric 3 by 3 covariance in loc, scale, shape order; parameter-product units.
 * @returns Variance in squared data units. */
// prettier-ignore
export function gev_return_level_variance(
  period: number,
  loc: number,
  scale: number,
  shape: number,
  cov: Grid,
): number {
  return call((): number =>
    engine().f64.gevReturnLevelVariance(period, loc, scale, shape, covariance(cov)),
  );
};
/** GEV return level interval.
 * @customfunction GEV_RETURN_LEVEL_INTERVAL
 * @param period Finite blocks > 1.
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape.
 * @param cov Finite symmetric 3 by 3 covariance in loc, scale, shape order; parameter-product units.
 * @param z Finite positive unitless normal critical value.
 * @returns Column [lower, upper], in data units. */
// prettier-ignore
export function gev_return_level_interval(
  period: number,
  loc: number,
  scale: number,
  shape: number,
  cov: Grid,
  z: number,
): Grid {
  return call((): Grid =>
    column(engine().f64.gevReturnLevelInterval(period, loc, scale, shape, covariance(cov), z)),
  );
};
/** GEV return period.
 * @customfunction GEV_RETURN_PERIOD
 * @param level Finite level in data units.
 * @param loc Finite location in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape.
 * @returns Return period in blocks. */
// prettier-ignore
export function gev_return_period(
  level: number,
  loc: number,
  scale: number,
  shape: number,
): number {
  return call((): number => engine().f64.gevReturnPeriod(level, loc, scale, shape));
};
/** GPD return level.
 * @customfunction GPD_RETURN_LEVEL
 * @param period Finite observations > 0; period * rate >= 1.
 * @param rate Finite unitless exceedance probability in (0, 1].
 * @param threshold Finite threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape.
 * @returns Level in data units. */
// prettier-ignore
export function gpd_return_level(
  period: number,
  rate: number,
  threshold: number,
  scale: number,
  shape: number,
): number {
  return call((): number => engine().f64.gpdReturnLevel(period, rate, threshold, scale, shape));
};
/** GPD return level gradient.
 * @customfunction GPD_RETURN_LEVEL_GRADIENT
 * @param period Finite observations > 0; period * rate >= 1.
 * @param rate Finite unitless exceedance probability in (0, 1].
 * @param threshold Finite threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape.
 * @returns Column in rate, scale, shape order; derivative units are data, 1, data. */
// prettier-ignore
export function gpd_return_level_gradient(
  period: number,
  rate: number,
  threshold: number,
  scale: number,
  shape: number,
): Grid {
  return call((): Grid =>
    column(engine().f64.gpdReturnLevelGradient(period, rate, threshold, scale, shape)),
  );
};
/** GPD return level variance.
 * @customfunction GPD_RETURN_LEVEL_VARIANCE
 * @param period Finite observations > 0; period * rate >= 1.
 * @param rate Finite unitless exceedance probability in (0, 1].
 * @param threshold Finite threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape.
 * @param cov Finite symmetric 3 by 3 covariance in rate, scale, shape order; parameter-product units.
 * @returns Variance in squared data units. */
// prettier-ignore
export function gpd_return_level_variance(
  period: number,
  rate: number,
  threshold: number,
  scale: number,
  shape: number,
  cov: Grid,
): number {
  return call((): number =>
    engine().f64.gpdReturnLevelVariance(period, rate, threshold, scale, shape, covariance(cov)),
  );
};
/** GPD return level interval.
 * @customfunction GPD_RETURN_LEVEL_INTERVAL
 * @param period Finite observations > 0; period * rate >= 1.
 * @param rate Finite unitless exceedance probability in (0, 1].
 * @param threshold Finite threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape.
 * @param cov Finite symmetric 3 by 3 covariance in rate, scale, shape order; parameter-product units.
 * @param z Finite positive unitless normal critical value.
 * @returns Column [lower, upper], in data units. */
// prettier-ignore
export function gpd_return_level_interval(
  period: number,
  rate: number,
  threshold: number,
  scale: number,
  shape: number,
  cov: Grid,
  z: number,
): Grid {
  return call((): Grid => column(engine().f64.gpdReturnLevelInterval(period, rate, threshold, scale, shape, covariance(cov), z)));
};
/** GPD return period.
 * @customfunction GPD_RETURN_PERIOD
 * @param level Finite level in data units; at least threshold.
 * @param rate Finite unitless exceedance probability in (0, 1].
 * @param threshold Finite threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape.
 * @returns Return period in observations. */
// prettier-ignore
export function gpd_return_period(
  level: number,
  rate: number,
  threshold: number,
  scale: number,
  shape: number,
): number {
  return call((): number => engine().f64.gpdReturnPeriod(level, rate, threshold, scale, shape));
};
/** Sample L-moments.
 * @customfunction SAMPLE_L_MOMENTS
 * @param data At least 3 finite ascending values with positive L2, in data units, row by row.
 * @returns Row [l1, l2, l3, t3]; l1, l2, l3 in data units; t3 unitless. */
export function sample_l_moments(data: Grid): Grid {
  return call((): Grid => {
    const v = engine().f64.sampleLMoments(data.flat());
    return [[v.l1, v.l2, v.l3, v.t3]];
  });
}
/** Fit GEV parameters by PWM.
 * @customfunction GEV_FIT_PWM
 * @param data At least 3 finite ascending values with positive L2, in data units, row by row.
 * @returns Row [loc, scale, shape]; loc and scale in data units; shape unitless. */
export function gev_fit_pwm(data: Grid): Grid {
  return call((): Grid => {
    const v = engine().f64.gevFitPwm(data.flat());
    return [[v.loc, v.scale, v.shape]];
  });
}
/** Fit GPD parameters by PWM.
 * @customfunction GPD_FIT_PWM
 * @param data At least 3 finite ascending values >= threshold with positive L2, in data units, row by row.
 * @param threshold Finite threshold in data units.
 * @returns Row [loc, scale, shape]; loc and scale in data units; shape unitless. */
export function gpd_fit_pwm(data: Grid, threshold: number): Grid {
  return call((): Grid => {
    const v = engine().f64.gpdFitPwm(threshold, data.flat());
    return [[v.loc, v.scale, v.shape]];
  });
}
/** Fit GEV parameters by maximum likelihood.
 * @customfunction GEV_FIT_MLE
 * @param data At least 3 finite nonconstant values in any order, in data units, row by row.
 * @returns Row [loc, scale, shape]; loc and scale in data units; shape unitless. */
export function gev_fit_mle(data: Grid): Grid {
  return call((): Grid => {
    const v = engine().f64.gevFitMle(data.flat());
    return [[v.loc, v.scale, v.shape]];
  });
}
/** Runs cluster count.
 * @customfunction RUNS_CLUSTER_COUNT
 * @param data At least 2 finite values in time order, in data units, row by row.
 * @param threshold Finite threshold in data units.
 * @param run Integer non-exceedance count in [1, 4294967295].
 * @returns Unitless cluster count; zero without exceedances. */
export function runs_cluster_count(data: Grid, threshold: number, run: number): number {
  return call((): number =>
    engine().f64.runsClusterCount(threshold, integer(run, "run"), data.flat()),
  );
}
/** Runs extremal index.
 * @customfunction RUNS_EXTREMAL_INDEX
 * @param data At least 2 finite values in time order, in data units, row by row.
 * @param threshold Finite threshold in data units.
 * @param run Integer non-exceedance count in [1, 4294967295].
 * @returns Unitless index in (0, 1]. */
export function runs_extremal_index(data: Grid, threshold: number, run: number): number {
  return call((): number =>
    engine().f64.runsExtremalIndex(threshold, integer(run, "run"), data.flat()),
  );
}
/** Intervals extremal index.
 * @customfunction INTERVALS_EXTREMAL_INDEX
 * @param data At least 2 finite values in time order, in data units, row by row.
 * @param threshold Finite threshold in data units.
 * @returns Unitless index at most 1; requires two exceedances. */
export function intervals_extremal_index(data: Grid, threshold: number): number {
  return call((): number => engine().f64.intervalsExtremalIndex(threshold, data.flat()));
}
/** Mean excess.
 * @customfunction MEAN_EXCESS
 * @param data At least 1 finite value in any order, in data units, row by row.
 * @param threshold Finite threshold in data units.
 * @returns Mean strict excess in data units. */
export function mean_excess(data: Grid, threshold: number): number {
  return call((): number => engine().f64.meanExcess(threshold, data.flat()));
}
/** Hill estimator.
 * @customfunction HILL_ESTIMATOR
 * @param data At least 2 finite ascending values, in data units, row by row.
 * @param k Integer tail count, 1 <= k < data length; at most 4294967295.
 * @returns Unitless tail index; requires a positive tail threshold. */
export function hill_estimator(data: Grid, k: number): number {
  return call((): number => engine().f64.hillEstimator(integer(k, "k"), data.flat()));
}
/** Moment estimator.
 * @customfunction MOMENT_ESTIMATOR
 * @param data At least 2 finite ascending values, in data units, row by row.
 * @param k Integer tail count, 1 <= k < data length; at most 4294967295.
 * @returns Unitless tail index; requires positive threshold and nondegenerate log moments. */
export function moment_estimator(data: Grid, k: number): number {
  return call((): number => engine().f64.momentEstimator(integer(k, "k"), data.flat()));
}
/** Pickands estimator.
 * @customfunction PICKANDS_ESTIMATOR
 * @param data At least 4 finite ascending values, in data units, row by row.
 * @param k Integer tail count >= 1, 4k <= data length; at most 4294967295.
 * @returns Unitless tail index; requires positive adjacent rank gaps. */
export function pickands_estimator(data: Grid, k: number): number {
  return call((): number => engine().f64.pickandsEstimator(integer(k, "k"), data.flat()));
}
/** Theoretical GPD mean excess.
 * @customfunction GPD_MEAN_EXCESS
 * @param level Finite level >= threshold, below the upper endpoint, in data units.
 * @param threshold Finite threshold in data units.
 * @param scale Finite positive scale in data units.
 * @param shape Finite unitless shape below 1.
 * @returns Mean excess in data units. */
// prettier-ignore
export function gpd_mean_excess(
  level: number,
  threshold: number,
  scale: number,
  shape: number,
): number {
  return call((): number => engine().f64.gpdMeanExcess(level, threshold, scale, shape));
};
