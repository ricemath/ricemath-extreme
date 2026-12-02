package extreme

// gammaMeanTerm evaluates (Gamma(1-xi)-1)/xi, including its Euler limit at zero.
func gammaMeanTerm[T Float](xi T) T {
	if abs(xi) <= T(seriesLimit) {
		r := lnGamma1pRatio(-xi)
		return -r * exprel(-xi*r)
	}
	return expM1(lnGamma1p(-xi)) / xi
}

// GevMean returns loc+scale*(Gamma(1-shape)-1)/shape in data units,
// with loc+scale*Euler at shape zero. InvalidInputError identifies nonfinite
// loc or shape, or nonfinite or nonpositive scale, with checks in loc, scale, shape order.
// NoValueError reports shape >= 1 or a nonfinite result.
func GevMean[T Float](loc, scale, shape T) (T, error) {
	if err := checkParams(loc, scale, shape); err != nil {
		return 0, err
	}
	if shape >= 1 {
		return 0, &NoValueError{"the mean is infinite for shape >= 1"}
	}
	return value(loc + T(scale*gammaMeanTerm(shape)))
}

// GevVariance returns scale^2*(Gamma(1-2*shape)-Gamma(1-shape)^2)/shape^2
// in squared data units, with scale^2*pi^2/6 at shape zero.
// InvalidInputError identifies nonfinite loc or shape, or nonfinite or
// nonpositive scale, with checks in loc, scale, shape order. NoValueError reports shape >= 1/2
// or a nonfinite result. The result is independent of loc.
func GevVariance[T Float](loc, scale, shape T) (T, error) {
	if err := checkParams(loc, scale, shape); err != nil {
		return 0, err
	}
	if shape >= 0.5 {
		return 0, &NoValueError{"the variance is infinite for shape >= 1/2"}
	}
	l := lnGamma1p(-shape)
	var ratio T
	if abs(shape) <= T(seriesLimit) {
		d2 := gammaVarianceRatio(shape)
		ratio = d2 * exprel(d2*shape*shape)
	} else {
		d := lnGamma1p(-(shape + shape)) - (l + l)
		ratio = expM1(d) / (shape * shape)
	}
	return value(scale * scale * exp(l+l) * ratio)
}

// GpdMean returns loc+scale/(1-shape) in data units, including the threshold loc.
// InvalidInputError identifies nonfinite loc or shape, or nonfinite or
// nonpositive scale, with checks in loc, scale, shape order. NoValueError reports shape >= 1
// or a nonfinite result.
func GpdMean[T Float](loc, scale, shape T) (T, error) {
	if err := checkParams(loc, scale, shape); err != nil {
		return 0, err
	}
	if shape >= 1 {
		return 0, &NoValueError{"the mean is infinite for shape >= 1"}
	}
	return value(loc + scale/(1-shape))
}

// GpdVariance returns (scale/(1-shape))^2/(1-2*shape) in squared data units.
// InvalidInputError identifies nonfinite loc or shape, or nonfinite or
// nonpositive scale, with checks in loc, scale, shape order. NoValueError reports shape >= 1/2
// or a nonfinite result. The result is independent of the threshold loc.
func GpdVariance[T Float](loc, scale, shape T) (T, error) {
	if err := checkParams(loc, scale, shape); err != nil {
		return 0, err
	}
	if shape >= 0.5 {
		return 0, &NoValueError{"the variance is infinite for shape >= 1/2"}
	}
	s := scale / (1 - shape)
	return value(s * s / (1 - (shape + shape)))
}
