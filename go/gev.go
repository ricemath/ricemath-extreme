package extreme

func checked[T Float](x, loc, scale, shape T) (T, bool, error) {
	if e := checkFinite("x", x); e != nil {
		return 0, false, e
	}
	if e := checkParams(loc, scale, shape); e != nil {
		return 0, false, e
	}
	z := (x - loc) / scale
	if !isFinite(z) {
		return 0, false, &NoValueError{"(x - loc) / scale is not a finite value of the type"}
	}
	u := T(shape * z)
	if u <= -1 {
		return 0, false, nil
	}
	return z * log1pRatio(u), true, nil
}

// GevPdf returns exp(-(1+shape)*L-exp(-L))/scale, L=ln(1+shape*z)/shape,
// z=(x-loc)/scale, with L=z at shape=0. Its unit is inverse data units.
// It returns InvalidInputError for nonfinite inputs or scale<=0, in argument order,
// and NoValueError for nonfinite standardization or result. Outside support it is zero.
func GevPdf[T Float](x, loc, scale, shape T) (T, error) {
	l, ok, e := checked(x, loc, scale, shape)
	if e != nil || !ok {
		return 0, e
	}
	return value(exp(T(-(1+shape)*l)-exp(-l)) / scale)
}

// GevLnPdf returns -ln(scale)-(1+shape)*L-exp(-L), L as in GevPdf.
// It is the log of density in inverse data units. InvalidInputError follows argument
// order; NoValueError denotes outside support or nonfinite standardization or result.
func GevLnPdf[T Float](x, loc, scale, shape T) (T, error) {
	l, ok, e := checked(x, loc, scale, shape)
	if e != nil {
		return 0, e
	}
	if !ok {
		return 0, &NoValueError{"x is outside the support: the density is 0"}
	}
	return value(-ln(scale) - T((1+shape)*l) - exp(-l))
}

// GevCdf returns the unitless probability exp(-exp(-L)), L as in GevPdf.
// InvalidInputError follows argument order for nonfinite inputs or scale<=0;
// NoValueError denotes nonfinite standardization or result. Support ends give 0 or 1.
func GevCdf[T Float](x, loc, scale, shape T) (T, error) {
	l, ok, e := checked(x, loc, scale, shape)
	if e != nil {
		return 0, e
	}
	if !ok {
		if shape > 0 {
			return 0, nil
		}
		return 1, nil
	}
	return value(exp(-exp(-l)))
}

// GevSf returns the unitless probability -expm1(-exp(-L)), L as in GevPdf.
// InvalidInputError follows argument order for nonfinite inputs or scale<=0;
// NoValueError denotes nonfinite standardization or result. Support ends give 1 or 0.
func GevSf[T Float](x, loc, scale, shape T) (T, error) {
	l, ok, e := checked(x, loc, scale, shape)
	if e != nil {
		return 0, e
	}
	if !ok {
		if shape > 0 {
			return 1, nil
		}
		return 0, nil
	}
	return value(-exp_m1(-exp(-l)))
}

// GevQuantile returns loc+scale*(-ln(-ln(p))*exprel(-shape*ln(-ln(p)))), in data units.
// InvalidInputError follows argument order for p outside [0,1], nonfinite inputs,
// or scale<=0. NoValueError denotes an unbounded endpoint or nonfinite result.
func GevQuantile[T Float](p, loc, scale, shape T) (T, error) {
	if e := checkProbability("p", p); e != nil {
		return 0, e
	}
	if e := checkParams(loc, scale, shape); e != nil {
		return 0, e
	}
	if p == 0 {
		if shape > 0 {
			return value(loc - scale/shape)
		}
		return 0, &NoValueError{"the support has no lower end"}
	}
	if p == 1 {
		if shape < 0 {
			return value(loc - scale/shape)
		}
		return 0, &NoValueError{"the support has no upper end"}
	}
	ly := ln(-ln(p))
	return value(loc + T(scale*T(-ly*exprel(T(-shape*ly)))))
}
