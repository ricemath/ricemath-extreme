package extreme

import (
	"math"
	"slices"
)

// Abs is exact and Sqrt is correctly rounded, including after float32 conversion.
// Other math wrappers use Go algorithms rather than Rust libm; float32 inputs
// are evaluated in float64 and rounded back, within the shared fixture bounds.
func is32[T Float]() bool { return T(1+0x1p-24) == 1 }

func choose[T any](condition bool, yes, no T) T {
	if condition {
		return yes
	}
	return no
}
func epsilon[T Float]() T          { return choose(is32[T](), T(0x1p-23), T(0x1p-52)) }
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](a, b T) T       { return choose(a < b, a, b) }
func fmax[T Float](a, b T) T       { return choose(a > b, a, b) }
func isFinite[T Float](x T) bool   { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }
func expM1[T Float](x T) T         { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T            { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T          { return T(math.Log1p(float64(x))) }
func powf[T Float](x, y T) T       { return T(math.Pow(float64(x), float64(y))) }
func lnGamma[T Float](x T) T       { v, _ := math.Lgamma(float64(x)); return T(v) }
func isNaN[T Float](x T) bool      { return math.IsNaN(float64(x)) }
func invalidUnless(valid bool, name, reason string) error {
	return choose(valid, error(nil), error(&InvalidInputError{name, reason}))
}

func checkFinite[T Float](name string, v T) error {
	return invalidUnless(isFinite(v), name, "must be finite")
}

func checkPositive[T Float](name string, v T) error {
	return invalidUnless(isFinite(v) && v > 0, name, "must be finite and greater than 0")
}

func checkProbability[T Float](name string, v T) error {
	return invalidUnless(isFinite(v) && v >= 0 && v <= 1, name, "must be finite, at least 0 and at most 1")
}

func firstError(errors ...error) error {
	for _, e := range errors {
		if e != nil {
			return e
		}
	}
	return nil
}

func checkParams[T Float](loc, scale, shape T) error {
	return firstError(checkFinite("loc", loc), checkPositive("scale", scale), checkFinite("shape", shape))
}

func checkData[T Float](data []T, minLen int) error {
	return invalidUnless(len(data) >= minLen && !slices.ContainsFunc(data, func(v T) bool { return !isFinite(v) }), "data", choose(len(data) < minLen, "has too few values", "every value must be finite"))
}

func checkSorted[T Float](data []T) error {
	for i := 1; i < len(data); i++ {
		if data[i-1] > data[i] || isNaN(data[i-1]) || isNaN(data[i]) {
			return invalidUnless(false, "data", "must be sorted ascending")
		}
	}
	return nil
}

func value[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{"the result is not a finite value of the type"}
	}
	return v, nil
}
