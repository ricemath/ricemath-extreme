package extreme

func gpd[T Float](x, loc, scale, shape T, kind int) (T, error) {
	if e := firstError(checkFinite("x", x), checkParams(loc, scale, shape)); e != nil {
		return 0, e
	}
	z := (x - loc) / scale
	if !isFinite(z) {
		return 0, &NoValueError{"(x - loc) / scale is not a finite value of the type"}
	}
	u := T(shape * z)
	if z < 0 || u <= -1 {
		if kind == 1 {
			return 0, &NoValueError{"x is outside the support: the density is 0"}
		}
		return choose((kind == 2 && z >= 0) || (kind == 3 && z < 0), T(1), T(0)), nil
	}
	l := z * log1pRatio(u)
	switch kind {
	case 0:
		return value(exp(T(-(1+shape)*l)) / scale)
	case 1:
		return value(-ln(scale) - T((1+shape)*l))
	case 2:
		return value(-expM1(-l))
	default:
		return value(exp(-l))
	}
}

// GpdPdf returns exp(-(1+shape)*L)/scale, L=z*log1pRatio(shape*z), z=(x-loc)/scale, in inverse data units. InvalidInputError names nonfinite arguments or nonpositive scale in argument order; NoValueError denotes nonfinite standardization or result. Outside support the result is zero.
func GpdPdf[T Float](x, loc, scale, shape T) (T, error) { return gpd(x, loc, scale, shape, 0) }

// GpdLnPdf returns -ln(scale)-(1+shape)*L, with L as in GpdPdf, the log of density in inverse data units. InvalidInputError follows argument order; NoValueError denotes outside support or nonfinite standardization or result.
func GpdLnPdf[T Float](x, loc, scale, shape T) (T, error) { return gpd(x, loc, scale, shape, 1) }

// GpdCdf returns the unitless probability -expm1(-L), with L as in GpdPdf. InvalidInputError follows argument order for nonfinite arguments or nonpositive scale; NoValueError denotes nonfinite standardization or result. Support ends give zero or one.
func GpdCdf[T Float](x, loc, scale, shape T) (T, error) { return gpd(x, loc, scale, shape, 2) }

// GpdSf returns exp(-L), with L as in GpdPdf, a unitless upper-tail probability. Its errors and support follow GpdCdf.
func GpdSf[T Float](x, loc, scale, shape T) (T, error) { return gpd(x, loc, scale, shape, 3) }

// GpdQuantile returns loc+scale*y*exprel(shape*y), y=-ln1p(-p), in data units. InvalidInputError follows argument order for p outside [0,1], nonfinite arguments or nonpositive scale. NoValueError denotes an unbounded upper endpoint or nonfinite result.
func GpdQuantile[T Float](p, loc, scale, shape T) (T, error) {
	if e := firstError(checkProbability("p", p), checkParams(loc, scale, shape)); e != nil {
		return 0, e
	}
	if p == 1 {
		if shape < 0 {
			return value(loc - scale/shape)
		}
		return 0, &NoValueError{"the support has no upper end"}
	}
	y := -ln1p(-p)
	return value(loc + T(scale*T(y*exprel(T(shape*y)))))
}
