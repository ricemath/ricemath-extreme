// Package extremecgo is the optional cgo companion of package extreme. It
// calls the Rust code itself through the C library of capi/, so a Go user who
// needs the exact Rust results can have them. The pure Go package extreme is
// the default; choose this package only when exact Rust results matter more
// than a build without a C toolchain.
//
// It needs cgo, a C compiler and the static library
// target/release/libricemath_extreme_capi.a, built first with
// "cargo build --release -p ricemath-extreme-capi". With CGO_ENABLED=0 only
// this comment is built.
//
// The package covers the float64 functions with the names and signatures of
// package extreme, and the float32 functions with the suffix F32: the sample
// and distribution L-moments, the PWM and maximum likelihood fits, the
// log-likelihoods, the mean excess, the return levels with their gradients and
// variances, and the pdf, log pdf, cdf, sf, quantile, mean and variance of the
// GEV and GPD. A status of the C library maps to the error type of package
// extreme with the input name of the error record: RM_EXTREME_INVALID_INPUT to
// *extreme.InvalidInputError, RM_EXTREME_NO_VALUE to *extreme.NoValueError and
// RM_EXTREME_NO_CONVERGENCE to *extreme.NoConvergenceError. A null pointer,
// panic or unknown error gives an error that names the status. Each call has
// its own error record, so calls from many goroutines are safe.
//
// These Rust functions have no C function and exist only in package extreme:
// GevRLargestLogLikelihood, PointProcessLogLikelihood, GevScore,
// GevObservedInformation, GpdScore, GpdObservedInformation,
// GpdProfileLogLikelihood, GpdShapeProfileInterval, GevLKurtosis,
// GpdLKurtosis, GevReturnPeriod, GpdReturnPeriod, GevReturnLevelInterval,
// GpdReturnLevelInterval, RunsClusterCount, RunsExtremalIndex,
// IntervalsExtremalIndex, HillEstimator, MomentEstimator and
// PickandsEstimator.
package extremecgo
