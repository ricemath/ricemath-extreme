package extreme

// gev evaluates one of the four x-based functions after ordered input checks.
func gev[T Float](x, loc, scale, shape T, kind int) (T, error) {
	if e := firstError(checkFinite("x", x), checkParams(loc, scale, shape)); e != nil {
		return 0, e
	}
	z := (x - loc) / scale
	if !isFinite(z) {
		return 0, &NoValueError{"(x - loc) / scale is not a finite value of the type"}
	}
	u := T(shape * z)
	if u <= -1 {
		if kind == 1 {
			return 0, &NoValueError{"x is outside the support: the density is 0"}
		}
		return choose(kind == 0 || (shape > 0) != (kind == 3), T(0), T(1)), nil
	}
	l := z * log1pRatio(u)
	switch kind {
	case 0:
		return value(exp(T(-(1+shape)*l)-exp(-l)) / scale)
	case 1:
		return value(-ln(scale) - T((1+shape)*l) - exp(-l))
	case 2:
		return value(exp(-exp(-l)))
	default:
		return value(-expM1(-exp(-l)))
	}
}

// GevPdf returns exp(-(1+shape)*L-exp(-L))/scale, L=ln(1+shape*z)/shape,
// z=(x-loc)/scale, with L=z at shape=0. Its unit is inverse data units.
// It returns InvalidInputError for nonfinite inputs or scale<=0, in argument order,
// and NoValueError for nonfinite standardization or result. Outside support it is zero.
func GevPdf[T Float](x, loc, scale, shape T) (T, error) { return gev(x, loc, scale, shape, 0) }

// GevLnPdf returns -ln(scale)-(1+shape)*L-exp(-L), L as in GevPdf.
// It is the log of density in inverse data units. InvalidInputError follows argument
// order; NoValueError denotes outside support or nonfinite standardization or result.
func GevLnPdf[T Float](x, loc, scale, shape T) (T, error) { return gev(x, loc, scale, shape, 1) }

// GevCdf returns the unitless probability exp(-exp(-L)), L as in GevPdf.
// InvalidInputError follows argument order for nonfinite inputs or scale<=0;
// NoValueError denotes nonfinite standardization or result. Support ends give 0 or 1.
func GevCdf[T Float](x, loc, scale, shape T) (T, error) { return gev(x, loc, scale, shape, 2) }

// GevSf returns -expm1(-exp(-L)), unitless, with the errors and support of GevCdf.
func GevSf[T Float](x, loc, scale, shape T) (T, error) { return gev(x, loc, scale, shape, 3) }

// GevQuantile returns loc+scale*(-ln(-ln(p))*exprel(-shape*ln(-ln(p)))), in data units.
// InvalidInputError follows argument order for p outside [0,1], nonfinite inputs,
// or scale<=0. NoValueError denotes an unbounded endpoint or nonfinite result.
func GevQuantile[T Float](p, loc, scale, shape T) (T, error) {
	if e := firstError(checkProbability("p", p), checkParams(loc, scale, shape)); e != nil {
		return 0, e
	}
	if p == 0 || p == 1 {
		if (p == 0 && shape > 0) || (p == 1 && shape < 0) {
			return value(loc - scale/shape)
		}
		return 0, &NoValueError{choose(p == 0, "the support has no lower end", "the support has no upper end")}
	}
	ly := ln(-ln(p))
	return value(loc + T(scale*T(-ly*exprel(T(-shape*ly)))))
}
