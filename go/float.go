package extreme

import "math"

// Abs is exact and Sqrt is correctly rounded, including after float32 conversion.
// Other math wrappers use Go algorithms rather than Rust libm; float32 inputs
// are evaluated in float64 and rounded back, within the shared fixture bounds.
func is32[T Float]() bool { return T(1+0x1p-24) == 1 }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](a, b T) T {
	if a < b {
		return a
	}
	return b
}

func fmax[T Float](a, b T) T {
	if a > b {
		return a
	}
	return b
}
func isFinite[T Float](x T) bool { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }

//nolint:revive // This internal wrapper retains the Rust Float trait method name required by the port.
func exp_m1[T Float](x T) T { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T     { return T(math.Log(float64(x))) }

//nolint:revive // This internal wrapper retains the Rust Float trait method name required by the port.
func ln_1p[T Float](x T) T    { return T(math.Log1p(float64(x))) }
func powf[T Float](x, y T) T  { return T(math.Pow(float64(x), float64(y))) }
func lnGamma[T Float](x T) T  { v, _ := math.Lgamma(float64(x)); return T(v) }
func isNaN[T Float](x T) bool { return math.IsNaN(float64(x)) }
func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{name, "must be finite"}
	}
	return nil
}

func checkPositive[T Float](name string, v T) error {
	if !isFinite(v) || v <= 0 {
		return &InvalidInputError{name, "must be finite and greater than 0"}
	}
	return nil
}

func checkProbability[T Float](name string, v T) error {
	if !isFinite(v) || v < 0 || v > 1 {
		return &InvalidInputError{name, "must be finite, at least 0 and at most 1"}
	}
	return nil
}

func checkParams[T Float](loc, scale, shape T) error {
	if e := checkFinite("loc", loc); e != nil {
		return e
	}
	if e := checkPositive("scale", scale); e != nil {
		return e
	}
	return checkFinite("shape", shape)
}

func checkData[T Float](data []T, minLen int) error {
	if len(data) < minLen {
		return &InvalidInputError{"data", "has too few values"}
	}
	for _, v := range data {
		if !isFinite(v) {
			return &InvalidInputError{"data", "every value must be finite"}
		}
	}
	return nil
}

func checkSorted[T Float](data []T) error {
	for i := 1; i < len(data); i++ {
		if data[i-1] > data[i] || isNaN(data[i-1]) || isNaN(data[i]) {
			return &InvalidInputError{"data", "must be sorted ascending"}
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
