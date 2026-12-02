package extreme

func likelihoodParams[T Float](data []T, loc, scale, shape T, gev bool) error {
	return firstError(checkData(data, 1), checkFinite(choose(gev, "loc", "threshold"), loc), checkPositive("scale", scale), checkFinite("shape", shape))
}

func likelihoodLevel[T Float](x, loc, scale, shape T) (T, error) {
	z := (x - loc) / scale
	if !isFinite(z) {
		return 0, &NoValueError{"(x - loc) / scale is not finite"}
	}
	u := shape * z
	if u <= -1 {
		return 0, &NoValueError{"a value is outside the GEV support"}
	}
	return z * log1pRatio(u), nil
}

func logLikelihood[T Float](data []T, loc, scale, shape T, gev bool) (T, error) {
	if e := likelihoodParams(data, loc, scale, shape, gev); e != nil {
		return 0, e
	}
	logScale, sum := ln(scale), T(0)
	for _, x := range data {
		z := (x - loc) / scale
		if !isFinite(z) {
			return 0, &NoValueError{choose(gev, "(x - loc) / scale is not finite", "(x - threshold) / scale is not finite")}
		}
		u := shape * z
		if u <= -1 || (!gev && z < 0) {
			return 0, &NoValueError{choose(gev, "an observation is outside the GEV support", "an observation is outside the GPD support")}
		}
		l := z * log1pRatio(u)
		term := -logScale - T((1+shape)*l)
		if gev {
			term -= exp(-l)
		}
		sum += term
	}
	return value(sum)
}

// GevLogLikelihood returns sum(-ln(scale)-(1+shape)*L-exp(-L)), L=ln(1+shape*z)/shape with limit z at shape zero. It sums log densities in inverse data units. InvalidInputError names data, loc, scale or shape in order; NoValueError denotes outside support or nonfinite standardization or sum.
func GevLogLikelihood[T Float](data []T, loc, scale, shape T) (T, error) {
	return logLikelihood(data, loc, scale, shape, true)
}

// GpdLogLikelihood returns sum(-ln(scale)-(1+shape)*L), L as in GpdLnPdf, at a fixed threshold. It sums log densities in inverse data units. InvalidInputError names data, threshold, scale or shape in order; NoValueError denotes outside support or nonfinite standardization or sum.
func GpdLogLikelihood[T Float](data []T, threshold, scale, shape T) (T, error) {
	return logLikelihood(data, threshold, scale, shape, false)
}

// GevRLargestLogLikelihood returns sum over blocks of sum(-ln(scale)-(1+shape)*L)-exp(-L_last), in log density units for r observations. Blocks must be descending. InvalidInputError checks r, data, loc, scale and shape in that order; NoValueError denotes outside support or nonfinite standardization or sum.
func GevRLargestLogLikelihood[T Float](data []T, r int, loc, scale, shape T) (T, error) {
	if r <= 0 || len(data) == 0 || len(data)%r != 0 {
		return 0, &InvalidInputError{"r", "must be at least 1 and divide a nonzero length"}
	}
	if e := checkData(data, 1); e != nil {
		return 0, e
	}
	for i := range data {
		if i%r != 0 && data[i-1] < data[i] {
			return 0, &InvalidInputError{"data", "each block must be in descending order"}
		}
	}
	if e := checkParams(loc, scale, shape); e != nil {
		return 0, e
	}
	logScale, sum := ln(scale), T(0)
	for start := 0; start < len(data); start += r {
		term, last := T(0), T(0)
		for _, x := range data[start : start+r] {
			l, e := likelihoodLevel(x, loc, scale, shape)
			if e != nil {
				return 0, e
			}
			last = l
			term += -logScale - T((1+shape)*last)
		}
		sum += term - exp(-last)
	}
	return value(sum)
}

// PointProcessLogLikelihood returns -blocks*exp(-L_threshold)+sum(-ln(scale)-(1+shape)*L), the exceedance process log likelihood. Data, threshold, loc and scale share units; blocks and shape are unitless. InvalidInputError checks data, threshold, exceedances, blocks, loc, scale and shape in order; NoValueError denotes outside support or nonfinite standardization or sum. Empty data is valid.
func PointProcessLogLikelihood[T Float](data []T, threshold, blocks, loc, scale, shape T) (T, error) {
	if e := firstError(checkData(data, 0), checkFinite("threshold", threshold)); e != nil {
		return 0, e
	}
	for _, x := range data {
		if x <= threshold {
			return 0, &InvalidInputError{"data", "each value must be above the threshold"}
		}
	}
	if e := firstError(checkPositive("blocks", blocks), checkParams(loc, scale, shape)); e != nil {
		return 0, e
	}
	l, e := likelihoodLevel(threshold, loc, scale, shape)
	if e != nil {
		return 0, e
	}
	sum, logScale := -blocks*exp(-l), ln(scale)
	for _, x := range data {
		l, e := likelihoodLevel(x, loc, scale, shape)
		if e != nil {
			return 0, e
		}
		sum += -logScale - T((1+shape)*l)
	}
	return value(sum)
}

func ratioDerivatives[T Float](u, r T) (T, T) {
	if abs(u) < 0.5 {
		first, second, k := T(0), T(0), T(80)
		for n := 80; n >= 1; n-- {
			sign := choose(n%2 == 0, T(1), T(-1))
			first = T(first*u) + T(sign*k)/(k+1)
			if n >= 2 {
				second = T(second*u) + T(T(sign*k)*(k-1))/(k+1)
			}
			k--
		}
		return first, second
	}
	inv := 1 / (1 + u)
	first := (inv - r) / u
	return first, (-T(inv*inv) - T(2*first)) / u
}

func derivativeTerms[T Float](z, q, shape T, gev bool) ([3]T, [3][3]T) {
	u := shape * z
	inv := 1 / (1 + u)
	r := log1pRatio(u)
	rp, rpp := ratioDerivatives(u, r)
	l := z * r
	e := T(0)
	if gev {
		e = exp(-l)
	}
	a := e - 1 - shape
	dl := [3]T{T(-q * inv), T(-z*q) * inv, T(z*z) * rp}
	inv2 := inv * inv
	ms := T(q*q) * inv2
	mx := T(q*z) * inv2
	sx := T(T(q*z)*z) * inv2
	ddl := [3][3]T{{-shape * ms, ms, mx}, {ms, T(T(T(q*q)*z)*(2+u)) * inv2, sx}, {mx, sx, T(T(z*z)*z) * rpp}}
	score, info := [3]T{}, [3][3]T{}
	for i, li := range dl {
		score[i] = T(a*li) - choose(i == 1, q, T(0)) - choose(i == 2, l, T(0))
		for j, lj := range dl {
			cross := choose(i == 2, lj, T(0)) + choose(j == 2, li, T(0))
			if !gev && ((i == 1 && j == 2) || (i == 2 && j == 1)) {
				info[i][j] = T(T(q*z)*(z-1)) * inv2
			} else {
				info[i][j] = -(T(a*ddl[i][j]) - T(e*T(li*lj)) - cross + choose(i == 1 && j == 1, T(q*q), T(0)))
			}
		}
	}
	return score, info
}

func derivatives[T Float](data []T, loc, scale, shape T, gev bool) ([3]T, [3][3]T, error) {
	score, info := [3]T{}, [3][3]T{}
	if e := likelihoodParams(data, loc, scale, shape, gev); e != nil {
		return score, info, e
	}
	q := 1 / scale
	for _, x := range data {
		z := (x - loc) / scale
		u := shape * z
		if !isFinite(z) || !isFinite(u) || u <= -1 || (!gev && z < 0) {
			return score, info, &NoValueError{"an observation is outside the support or not finite"}
		}
		s, h := derivativeTerms(z, q, shape, gev)
		for i := range score {
			score[i] += s[i]
			for j := range info[i] {
				info[i][j] += h[i][j]
			}
		}
	}
	return score, info, nil
}

func finiteComponents[T Float](v []T) error {
	for _, x := range v {
		if _, e := value(x); e != nil {
			return e
		}
	}
	return nil
}

// GevScore returns the gradient of GevLogLikelihood in (loc, scale, shape) order, with inverse parameter units. InvalidInputError checks data then parameters in order; NoValueError denotes outside support or nonfinite requested components.
func GevScore[T Float](data []T, loc, scale, shape T) ([3]T, error) {
	s, _, e := derivatives(data, loc, scale, shape, true)
	if e == nil {
		e = finiteComponents(s[:])
	}
	return s, e
}

// GevObservedInformation returns the negative Hessian of GevLogLikelihood in (loc, scale, shape) order, with inverse products of parameter units. InvalidInputError checks data then parameters in order; NoValueError denotes outside support or nonfinite requested components.
func GevObservedInformation[T Float](data []T, loc, scale, shape T) ([3][3]T, error) {
	_, h, e := derivatives(data, loc, scale, shape, true)
	if e == nil {
		for _, row := range h {
			if e = finiteComponents(row[:]); e != nil {
				break
			}
		}
	}
	return h, e
}

// GpdScore returns the gradient of GpdLogLikelihood in (scale, shape) order at fixed threshold, with inverse parameter units. InvalidInputError checks data, threshold, scale and shape in order; NoValueError denotes outside support or nonfinite requested components.
func GpdScore[T Float](data []T, threshold, scale, shape T) ([2]T, error) {
	s, _, e := derivatives(data, threshold, scale, shape, false)
	v := [2]T{s[1], s[2]}
	if e == nil {
		e = finiteComponents(v[:])
	}
	return v, e
}

// GpdObservedInformation returns the negative Hessian of GpdLogLikelihood in (scale, shape) order at fixed threshold, with inverse products of parameter units. InvalidInputError checks data, threshold, scale and shape in order; NoValueError denotes outside support or nonfinite requested components.
func GpdObservedInformation[T Float](data []T, threshold, scale, shape T) ([2][2]T, error) {
	_, h, e := derivatives(data, threshold, scale, shape, false)
	v := [2][2]T{{h[1][1], h[1][2]}, {h[2][1], h[2][2]}}
	if e == nil {
		for _, row := range v {
			if e = finiteComponents(row[:]); e != nil {
				break
			}
		}
	}
	return v, e
}
