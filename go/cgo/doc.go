// Package extremecgo calls Rust through the optional C library. The pure Go
// package extreme is the default; use this package when exact Rust results matter.
// It needs cgo, a C compiler and target/release/libricemath_extreme_capi.a,
// built with "cargo build --release -p ricemath-extreme-capi".
// With CGO_ENABLED=0 only this package comment is built.
// It covers float64 and F32 float32 distribution functions, moments, L-moments,
// fits, log-likelihoods, mean excess, return levels, gradients and variances.
// Each call owns its error record and maps errors to the types of package extreme.
//
// These functions have no C equivalent and remain in the pure Go package only:
// GevRLargestLogLikelihood, PointProcessLogLikelihood, GevScore, GevObservedInformation,
// GpdScore, GpdObservedInformation, GpdProfileLogLikelihood, GpdShapeProfileInterval,
// GevLKurtosis, GpdLKurtosis, GevReturnPeriod, GpdReturnPeriod, GevReturnLevelInterval,
// GpdReturnLevelInterval, RunsClusterCount, RunsExtremalIndex, IntervalsExtremalIndex,
// HillEstimator, MomentEstimator and PickandsEstimator.
package extremecgo
