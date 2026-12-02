package extreme

func checkGevPeriod[T Float](period, loc, scale, shape T) error {
	return firstError(invalid(isFinite(period) && period > 1, "period", "must be finite and greater than 1"), checkParams(loc, scale, shape))
}

func checkRate[T Float](rate T) error {
	return invalid(isFinite(rate) && rate > 0 && rate <= 1, "rate", "must be finite, greater than 0 and at most 1")
}

func checkGpdPeriod[T Float](period, rate, threshold, scale, shape T) error {
	return firstError(checkPositive("period", period), checkRate(rate), checkFinite("threshold", threshold), checkPositive("scale", scale), checkFinite("shape", shape))
}

// GevReturnLevel returns loc+scale*(-ly*exprel(-shape*ly)), ly=ln(-ln1p(-1/period)).
// Period is in blocks; the level, loc and scale have data units; shape is unitless.
// InvalidInputError names the first bad argument: period must be finite and >1,
// loc and shape finite, scale finite and positive. NoValueError reports overflow.
func GevReturnLevel[T Float](period, loc, scale, shape T) (T, error) {
	if e := checkGevPeriod(period, loc, scale, shape); e != nil {
		return 0, e
	}
	ly := ln(-ln1p(-1 / period))
	return value(loc + T(scale*T(-ly*exprel(-shape*ly))))
}

// GpdReturnLevel returns threshold+scale*ln(m)*exprel(shape*ln(m)), m=period*rate.
// Period counts observations; rate and shape are unitless; other quantities use data units.
// InvalidInputError checks period>0, rate in (0,1], threshold, scale>0 and shape,
// all finite, in argument order. NoValueError reports m<1 or nonfinite results.
func GpdReturnLevel[T Float](period, rate, threshold, scale, shape T) (T, error) {
	if e := checkGpdPeriod(period, rate, threshold, scale, shape); e != nil {
		return 0, e
	}
	m := period * rate
	if m < 1 {
		return 0, &NoValueError{"the level is below the threshold"}
	}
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

// GevReturnLevelGradient returns [1,-ly*exprel(u),scale*ly^2*h(u)],
// u=-shape*ly, h(u)=(u*exp(u)-expm1(u))/u^2, h(0)=1/2.
// Components differentiate by (loc,scale,shape), with units (1,1,data).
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

// GpdReturnLevelGradient returns [scale*exp(shape*l)/rate,l*exprel(shape*l),
// scale*l^2*h(shape*l)], l=ln(period*rate), h(0)=1/2.
// Derivatives use (rate,scale,shape), units (data,1,data), threshold fixed.
// InvalidInputError follows GpdReturnLevel; NoValueError reports period*rate<1
// or a nonfinite component.
func GpdReturnLevelGradient[T Float](period, rate, threshold, scale, shape T) ([3]T, error) {
	if e := checkGpdPeriod(period, rate, threshold, scale, shape); e != nil {
		return [3]T{}, e
	}
	m := period * rate
	if m < 1 {
		return [3]T{}, &NoValueError{"the level is below the threshold"}
	}
	l := ln(m)
	u := shape * l
	a, e1 := value(scale * exp(u) / rate)
	b, e2 := value(l * exprel(u))
	c, e3 := value(scale * l * l * deltaH(u))
	return [3]T{a, b, c}, firstError(e1, e2, e3)
}

func quadraticForm[T Float](g [3]T, cov [3][3]T) (T, error) {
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

// GevReturnLevelVariance returns g'cov*g in squared data units, for the
// covariance of (loc,scale,shape). InvalidInputError follows the gradient then
// names cov for nonfinite or asymmetric matrices. NoValueError reports negative
// or nonfinite variance, or nonfinite gradient components.
func GevReturnLevelVariance[T Float](period, loc, scale, shape T, cov [3][3]T) (T, error) {
	g, e := GevReturnLevelGradient(period, loc, scale, shape)
	if e != nil {
		return 0, e
	}
	return quadraticForm(g, cov)
}

// GpdReturnLevelVariance returns g'cov*g in squared data units for the
// covariance of (rate,scale,shape), threshold fixed. InvalidInputError follows
// the gradient then names cov for nonfinite or asymmetric matrices.
// NoValueError reports invalid gradient results or negative/nonfinite variance.
func GpdReturnLevelVariance[T Float](period, rate, threshold, scale, shape T, cov [3][3]T) (T, error) {
	g, e := GpdReturnLevelGradient(period, rate, threshold, scale, shape)
	if e != nil {
		return 0, e
	}
	return quadraticForm(g, cov)
}

// GevReturnPeriod returns 1/P(X>level) in blocks. Level, loc and scale have
// data units; shape is dimensionless. InvalidInputError checks finite level,
// then loc, positive scale and shape. NoValueError reports overflow or an upper
// endpoint. At or below a lower endpoint the period is one.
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

// GpdReturnPeriod returns exp(z*log1pRatio(shape*z))/rate in observations,
// z=(level-threshold)/scale. Level, threshold and scale have data units.
// InvalidInputError checks finite level>=threshold, rate in (0,1], finite
// threshold, positive finite scale, finite shape, in that order.
// NoValueError reports a nonfinite z, an upper endpoint or overflow.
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

func levelInterval[T Float](level, variance, z T) ([2]T, error) {
	width := z * sqrt(variance)
	lo, e1 := value(level - width)
	hi, e2 := value(level + width)
	return [2]T{lo, hi}, firstError(e1, e2)
}

// GevReturnLevelInterval returns level +/- z*sqrt(g'cov*g) in data units.
// Checks variance first, then finite positive z, then level. It propagates
// InvalidInputError and NoValueError; nonfinite bounds give NoValueError.
// Covariance uses (loc,scale,shape); z is a dimensionless normal critical value.
func GevReturnLevelInterval[T Float](period, loc, scale, shape T, cov [3][3]T, z T) ([2]T, error) {
	v, e := GevReturnLevelVariance(period, loc, scale, shape, cov)
	if e != nil {
		return [2]T{}, e
	}
	if e := checkPositive("z", z); e != nil {
		return [2]T{}, e
	}
	l, e := GevReturnLevel(period, loc, scale, shape)
	if e != nil {
		return [2]T{}, e
	}
	return levelInterval(l, v, z)
}

// GpdReturnLevelInterval returns level +/- z*sqrt(g'cov*g) in data units.
// Covariance uses (rate,scale,shape), threshold fixed; z is dimensionless.
// Checks variance, finite positive z, then level, propagating InvalidInputError
// or NoValueError. Nonfinite bounds give NoValueError; bounds may cross support.
func GpdReturnLevelInterval[T Float](period, rate, threshold, scale, shape T, cov [3][3]T, z T) ([2]T, error) {
	v, e := GpdReturnLevelVariance(period, rate, threshold, scale, shape, cov)
	if e != nil {
		return [2]T{}, e
	}
	if e := checkPositive("z", z); e != nil {
		return [2]T{}, e
	}
	l, e := GpdReturnLevel(period, rate, threshold, scale, shape)
	if e != nil {
		return [2]T{}, e
	}
	return levelInterval(l, v, z)
}
