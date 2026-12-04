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
