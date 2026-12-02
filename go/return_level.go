package extreme

func checkGevPeriod[T Float](period, loc, scale, shape T) error {
	return firstError(invalid(isFinite(period) && period > 1, "period", "must be finite and greater than 1"), checkParams(loc, scale, shape))
}

func checkRate[T Float](rate T) error {
	return invalid(isFinite(rate) && rate > 0 && rate <= 1, "rate", "must be finite, greater than 0 and at most 1")
}

func checkGpdPeriod[T Float](period, rate, threshold, scale, shape T) error {
	return firstError(checkPositive("period", period), checkRate(rate), checkFinite("threshold", threshold), checkPositive("scale", scale), checkFinite("shape", shape), choose[error](period*rate < 1, &NoValueError{"the level is below the threshold"}, nil))
}

// GevReturnLevel returns loc+scale*(-ly*exprel(-shape*ly)), ly=ln(-ln1p(-1/period)).
// Period counts blocks; loc, scale and result use data units. InvalidInputError
// checks period>1, loc, scale>0, shape (all finite); NoValueError reports overflow.
func GevReturnLevel[T Float](period, loc, scale, shape T) (T, error) {
	if e := checkGevPeriod(period, loc, scale, shape); e != nil {
		return 0, e
	}
	ly := ln(-ln1p(-1 / period))
	return value(loc + T(scale*T(-ly*exprel(-shape*ly))))
}

// GpdReturnLevel returns threshold+scale*l*exprel(shape*l), l=ln(period*rate).
// Period counts observations; rate and shape are unitless; others use data units.
// InvalidInputError checks finite period>0, rate in (0,1], threshold, scale>0, shape; NoValueError reports period*rate<1 or overflow.
func GpdReturnLevel[T Float](period, rate, threshold, scale, shape T) (T, error) {
	if e := checkGpdPeriod(period, rate, threshold, scale, shape); e != nil {
		return 0, e
	}
	m := period * rate
	l := ln(m)
	return value(threshold + T(scale*T(l*exprel(shape*l))))
}

func deltaH[T Float](u T) T {
	if abs(u) >= 0.5 {
		return (T(u*exp(u)) - expM1(u)) / (u * u)
	}
	term, sum := T(0.5), T(0.5)
	for k := 1; k < 18; k++ {
		kf := T(k)
		term = term * u * (kf + 1) / (kf * (kf + 2))
		sum += term
	}
	return sum
}

// GevReturnLevelGradient returns [1,-ly*exprel(u),scale*ly^2*h(u)], u=-shape*ly.
// h(u)=(u*exp(u)-expm1(u))/u^2, h(0)=1/2. Units for (loc,scale,shape): (1,1,data).
// InvalidInputError follows GevReturnLevel; NoValueError reports nonfinite components.
func GevReturnLevelGradient[T Float](period, loc, scale, shape T) ([3]T, error) {
	if e := checkGevPeriod(period, loc, scale, shape); e != nil {
		return [3]T{}, e
	}
	ly := ln(-ln1p(-1 / period))
	u := -shape * ly
	b, e1 := value(-ly * exprel(u))
	c, e2 := value(scale * ly * ly * deltaH(u))
	return [3]T{1, b, c}, firstError(e1, e2)
}

// GpdReturnLevelGradient returns [scale*exp(u)/rate,l*exprel(u),scale*l^2*h(u)],
// l=ln(period*rate), u=shape*l; h is as in GevReturnLevelGradient.
// Units for (rate,scale,shape): (data,1,data). Errors follow GpdReturnLevel, including nonfinite components.
func GpdReturnLevelGradient[T Float](period, rate, threshold, scale, shape T) ([3]T, error) {
	if e := checkGpdPeriod(period, rate, threshold, scale, shape); e != nil {
		return [3]T{}, e
	}
	m := period * rate
	l := ln(m)
	u := shape * l
	a, e1 := value(scale * exp(u) / rate)
	b, e2 := value(l * exprel(u))
	c, e3 := value(scale * l * l * deltaH(u))
	return [3]T{a, b, c}, firstError(e1, e2, e3)
}

func quadraticForm[T Float](g [3]T, cov [3][3]T, e error) (T, error) {
	if e != nil {
		return 0, e
	}
	for i, row := range cov {
		for j, c := range row {
			if !isFinite(c) || cov[j][i] != c {
				return 0, &InvalidInputError{"cov", "must be finite and symmetric"}
			}
		}
	}
	sum := T(0)
	for i, row := range cov {
		for j, c := range row {
			sum += T(g[i] * c * g[j])
		}
	}
	if sum < 0 {
		return 0, &NoValueError{"the covariance matrix is not positive semi-definite"}
	}
	return value(sum)
}

// GevReturnLevelVariance returns g'cov*g in squared data units for (loc,scale,shape).
// Errors follow GevReturnLevelGradient; InvalidInputError names nonfinite/asymmetric cov; NoValueError reports negative/nonfinite variance.
func GevReturnLevelVariance[T Float](period, loc, scale, shape T, cov [3][3]T) (T, error) {
	g, e := GevReturnLevelGradient(period, loc, scale, shape)
	return quadraticForm(g, cov, e)
}

// GpdReturnLevelVariance returns g'cov*g in squared data units for (rate,scale,shape).
// Errors follow GpdReturnLevelGradient; InvalidInputError names nonfinite/asymmetric cov; NoValueError reports negative/nonfinite variance.
func GpdReturnLevelVariance[T Float](period, rate, threshold, scale, shape T, cov [3][3]T) (T, error) {
	g, e := GpdReturnLevelGradient(period, rate, threshold, scale, shape)
	return quadraticForm(g, cov, e)
}

// GevReturnPeriod returns 1/P(X>level) in blocks; level, loc, scale use data units.
// InvalidInputError checks finite level, loc, scale>0, shape; NoValueError reports overflow or upper endpoints. Lower endpoints return one.
func GevReturnPeriod[T Float](level, loc, scale, shape T) (T, error) {
	if e := firstError(checkFinite("level", level), checkParams(loc, scale, shape)); e != nil {
		return 0, e
	}
	s, e := GevSf(level, loc, scale, shape)
	if e != nil {
		return 0, e
	}
	return value(1 / s)
}

// GpdReturnPeriod returns exp(z*log1pRatio(shape*z))/rate in observations, z=(level-threshold)/scale.
// Level, threshold and scale use data units. InvalidInputError checks finite level>=threshold,
// rate in (0,1], threshold, scale>0, shape; NoValueError reports nonfinite z, upper endpoints or overflow.
func GpdReturnPeriod[T Float](level, rate, threshold, scale, shape T) (T, error) {
	if e := checkFinite("level", level); e != nil {
		return 0, e
	}
	if isFinite(threshold) && level < threshold {
		return 0, &InvalidInputError{"level", "must be at least the threshold"}
	}
	if e := firstError(checkRate(rate), checkFinite("threshold", threshold), checkPositive("scale", scale), checkFinite("shape", shape)); e != nil {
		return 0, e
	}
	z, e := value((level - threshold) / scale)
	if e != nil {
		return 0, e
	}
	u := shape * z
	if u <= -1 {
		return 0, &NoValueError{"level is at or above the upper end"}
	}
	return value(exp(z*log1pRatio(u)) / rate)
}

func levelInterval[T Float](variance T, e error, z T, level func() (T, error)) ([2]T, error) {
	if e = firstError(e, checkPositive("z", z)); e != nil {
		return [2]T{}, e
	}
	l, e := level()
	if e != nil {
		return [2]T{}, e
	}
	width := z * sqrt(variance)
	lo, e1 := value(l - width)
	hi, e2 := value(l + width)
	return [2]T{lo, hi}, firstError(e1, e2)
}

// GevReturnLevelInterval returns level +/- z*sqrt(g'cov*g) in data units.
// Covariance uses (loc,scale,shape); z is unitless. Errors follow variance, then finite z>0, then level; nonfinite bounds give NoValueError.
func GevReturnLevelInterval[T Float](period, loc, scale, shape T, cov [3][3]T, z T) ([2]T, error) {
	v, e := GevReturnLevelVariance(period, loc, scale, shape, cov)
	return levelInterval(v, e, z, func() (T, error) { return GevReturnLevel(period, loc, scale, shape) })
}

// GpdReturnLevelInterval returns level +/- z*sqrt(g'cov*g) in data units.
// Covariance uses (rate,scale,shape); z is unitless. Errors follow variance, then finite z>0, then level; nonfinite bounds give NoValueError.
func GpdReturnLevelInterval[T Float](period, rate, threshold, scale, shape T, cov [3][3]T, z T) ([2]T, error) {
	v, e := GpdReturnLevelVariance(period, rate, threshold, scale, shape, cov)
	return levelInterval(v, e, z, func() (T, error) { return GpdReturnLevel(period, rate, threshold, scale, shape) })
}
