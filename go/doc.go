// Package extreme calculates extreme value statistics for float32 and float64.
//
// It is a port of the Rust crate ricemath-extreme. The package is pure Go and
// uses the standard library only. It needs no cgo and no other module.
//
// The package has the generalised extreme value (GEV) and generalised Pareto
// (GPD) distributions: density, distribution function, survival function and
// quantile. It has maximum likelihood fits and probability weighted moment
// fits, L-moments, return levels with intervals, likelihoods, scores,
// observed information, profile likelihood, and threshold diagnostics.
//
// # Types
//
// Each function is generic over [Float], the type set of float32 and float64.
// A call with float32 arguments gives a float32 result. A call with float64
// arguments gives a float64 result. The results of a fit are [Params] and
// [LMoments].
//
// The API has no unit. Data, locations, scales, thresholds, levels and return
// levels share the data unit. Probabilities, shapes, return periods and
// exceedance rates have no unit.
//
// # Errors
//
// Each function returns a result and an error. The error is nil or one of
// [InvalidInputError], [NoValueError] and [NoConvergenceError]. The sentinels
// [ErrInvalidInput], [ErrNoValue] and [ErrNoConvergence] work with
// errors.Is. Use errors.As to read the fields of an error.
//
// # Examples
//
// See the examples of the package, for example the example of [GevPdf], and
// the document https://github.com/ricemath/ricemath-extreme/blob/HEAD/docs/go.md.
package extreme
