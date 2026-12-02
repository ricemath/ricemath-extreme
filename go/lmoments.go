package extreme

import "math"

// aTerm evaluates (c^xi-1)/xi, including ln(c) at zero, for c > 1.
func aTerm[T Float](xi, c T) T {
	lnC := ln(c)
	return lnC * exprel(xi*lnC)
}

func gevLKurtosisNearZero[T Float](shape T) T {
	ln2, ln3, ln4 := ln(T(2)), ln(T(3)), ln(T(4))
	numerator := T(float64(6*math.Log(2)) - float64(10*math.Log(1.5)))
	shapePower, factorial := T(1), T(1)
	ln2Power, ln3Power, ln4Power := ln2, ln3, ln4
	n := T(2)
	for range 5 {
		shapePower *= shape
		factorial *= n
		ln2Power *= ln2
		ln3Power *= ln3
		ln4Power *= ln4
		coefficient := T(5*ln4Power) - T(10*ln3Power) + T(6*ln2Power)
		numerator += T(shapePower * coefficient / factorial)
		n++
	}
	return numerator / aTerm(shape, T(2))
}

// momentsOf checks fields in Rust order: l2, t3, l1, l3.
func momentsOf[T Float](l1, l2, t3 T) (LMoments[T], error) {
	l2, e2 := value(l2)
	t3, e3 := value(t3)
	l1, e1 := value(l1)
	l3, eProduct := value(t3 * l2)
	if err := firstError(e2, e3, e1, eProduct); err != nil {
		return LMoments[T]{}, err
	}
	return LMoments[T]{L1: l1, L2: l2, L3: l3, T3: t3}, nil
}

// GevLMoments returns L1=loc+scale*(Gamma(1-shape)-1)/shape,
// L2=scale*Gamma(1-shape)*a(2), T3=2*a(3)/a(2)-3, and L3=T3*L2,
// where a(c)=(c^shape-1)/shape and a(c)=ln(c) at zero.
// L1, L2 and L3 have data units; T3 is dimensionless.
// InvalidInputError identifies nonfinite loc or shape, or nonfinite or
// nonpositive scale, with checks in loc, scale, shape order. NoValueError reports shape >= 1
// or any nonfinite computed field. All formulas use their continuous zero limit.
func GevLMoments[T Float](loc, scale, shape T) (LMoments[T], error) {
	if err := checkParams(loc, scale, shape); err != nil {
		return LMoments[T]{}, err
	}
	if shape >= 1 {
		return LMoments[T]{}, &NoValueError{"the L-moments are infinite for shape >= 1"}
	}
	a2, a3 := aTerm(shape, T(2)), aTerm(shape, T(3))
	l1 := loc + T(scale*gammaMeanTerm(shape))
	l2 := scale * exp(lnGamma1p(-shape)) * a2
	t3 := 2*a3/a2 - 3
	return momentsOf(l1, l2, t3)
}

// GpdLMoments returns L1=loc+scale/(1-shape), L2=scale/((1-shape)*(2-shape)),
// T3=(1+shape)/(3-shape), and L3=T3*L2. L1, L2 and L3 have data units;
// T3 is dimensionless. InvalidInputError identifies nonfinite loc or shape,
// or nonfinite or nonpositive scale, with checks in loc, scale, shape order.
// NoValueError reports shape >= 1 or any nonfinite computed field.
func GpdLMoments[T Float](loc, scale, shape T) (LMoments[T], error) {
	if err := checkParams(loc, scale, shape); err != nil {
		return LMoments[T]{}, err
	}
	if shape >= 1 {
		return LMoments[T]{}, &NoValueError{"the L-moments are infinite for shape >= 1"}
	}
	l1 := loc + scale/(1-shape)
	l2 := scale / ((1 - shape) * (2 - shape))
	t3 := (1 + shape) / (3 - shape)
	return momentsOf(l1, l2, t3)
}

// GevLKurtosis returns dimensionless (5*a(4)-10*a(3)+6*a(2))/a(2),
// where a(c)=(c^shape-1)/shape. Its zero limit is 16-10*log2(3).
// InvalidInputError identifies nonfinite shape; NoValueError reports shape >= 1
// or a nonfinite computed result.
func GevLKurtosis[T Float](shape T) (T, error) {
	if err := checkFinite("shape", shape); err != nil {
		return 0, err
	}
	if shape >= 1 {
		return 0, &NoValueError{"the L-kurtosis is undefined for shape >= 1"}
	}
	// Go math rounds differently from libm's float32 functions. Wider
	// intermediates protect the cancelling numerator within fixture bounds.
	if is32[T]() {
		y, err := GevLKurtosis(float64(shape))
		if err != nil {
			return 0, err
		}
		return value(T(y))
	}
	if abs(shape) <= T(0.001) {
		return value(gevLKurtosisNearZero(shape))
	}
	a2, a3, a4 := aTerm(shape, T(2)), aTerm(shape, T(3)), aTerm(shape, T(4))
	return value((T(5*a4) - T(10*a3) + T(6*a2)) / a2)
}

// GpdLKurtosis returns dimensionless (1+shape)*(2+shape)/((3-shape)*(4-shape)).
// InvalidInputError identifies nonfinite shape; NoValueError reports shape >= 1
// or a nonfinite computed result.
func GpdLKurtosis[T Float](shape T) (T, error) {
	if err := checkFinite("shape", shape); err != nil {
		return 0, err
	}
	if shape >= 1 {
		return 0, &NoValueError{"the L-kurtosis is undefined for shape >= 1"}
	}
	return value((1 + shape) * (2 + shape) / ((3 - shape) * (4 - shape)))
}
