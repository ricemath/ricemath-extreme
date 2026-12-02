// The abs wrapper is exact; sqrt is correctly rounded for both float widths.
// The exp, expM1, ln, ln1p, powf and lnGamma wrappers use Go math algorithms
// rather than Rust libm. For float32 they compute in float64 and round back;
// agreement with Rust is checked within the shared fixture tolerances.

package extreme

import (
	"math"
	"slices"
)

func is32[T Float]() bool { return T(1+0x1p-24) == 1 }

func choose[T any](condition bool, yes, no T) T {
	if condition {
		return yes
	}
	return no
}
func epsilon[T Float]() T                { return choose(is32[T](), T(0x1p-23), T(0x1p-52)) }
func fromF64[T Float](v float64) T       { return T(v) }
func fmin[T Float](a, b T) T             { return choose(a < b, a, b) }
func fmax[T Float](a, b T) T             { return choose(a > b, a, b) }
func isFinite[T Float](x T) bool         { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T                 { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T                { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T                 { return T(math.Exp(float64(x))) }
func expM1[T Float](x T) T               { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T                  { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T                { return T(math.Log1p(float64(x))) }
func powf[T Float](x, y T) T             { return T(math.Pow(float64(x), float64(y))) }
func lnGamma[T Float](x T) T             { v, _ := math.Lgamma(float64(x)); return T(v) }
func isNaN[T Float](x T) bool            { return math.IsNaN(float64(x)) }
func invalid(ok bool, n, r string) error { return choose[error](ok, nil, &InvalidInputError{n, r}) }

func checkFinite[T Float](n string, v T) error { return invalid(isFinite(v), n, "must be finite") }

func checkPositive[T Float](n string, v T) error {
	return invalid(isFinite(v) && v > 0, n, "must be finite and greater than 0")
}

func checkProbability[T Float](n string, v T) error {
	return invalid(isFinite(v) && v >= 0 && v <= 1, n, "must be finite, at least 0 and at most 1")
}

func firstError(e error, rest ...error) error {
	for _, next := range rest {
		e = choose(e != nil, e, next)
	}
	return e
}

func checkParams[T Float](loc, scale, shape T) error {
	return firstError(checkFinite("loc", loc), checkPositive("scale", scale), checkFinite("shape", shape))
}

func checkData[T Float](data []T, minLen int) error {
	return invalid(len(data) >= minLen && !slices.ContainsFunc(data, func(v T) bool { return !isFinite(v) }), "data", choose(len(data) < minLen, "has too few values", "every value must be finite"))
}

func checkSorted[T Float](data []T) error {
	return invalid(slices.IsSortedFunc(data, func(a, b T) int { return choose(a >= b, 0, -1) }), "data", "must be sorted ascending")
}

func value[T Float](v T) (T, error) {
	return choose(isFinite(v), v, T(0)), choose(isFinite(v), error(nil), error(&NoValueError{"the result is not a finite value of the type"}))
}
