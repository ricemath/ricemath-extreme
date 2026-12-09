package extreme

import "math"

// mleRatioDerivatives gives the first two derivatives of ln(1+u)/u, with the series for |u| < 1/8.
func mleRatioDerivatives[T Float](u, r T) (first, second T) {
	if abs(u) < 0.125 {
		first, second = T(0), T(0)
		k := T(29)
		for n := 29; n >= 1; n-- {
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

func mleProfileData[T Float](data []T, threshold T) error {
	if e := firstError(checkFinite("threshold", threshold), checkData(data, 3)); e != nil {
		return e
	}
	for _, x := range data {
		if x < threshold {
			return &InvalidInputError{"data", "must be at least the threshold"}
		}
	}
	for _, x := range data {
		if x != data[0] {
			return nil
		}
	}
	return &NoValueError{"constant exceedances"}
}

// mleFitPoint evaluates the GPD log-likelihood in (ln scale, shape) with gradient and Hessian.
func mleFitPoint[T Float](data []T, threshold T) newtonEval[T] {
	return func(theta []T) (newtonPoint[T], bool) {
		s, xi := theta[0], theta[1]
		inverseScale := exp(-s)
		p := newtonPoint[T]{g: make([]T, 2), h: [][]T{make([]T, 2), make([]T, 2)}}
		for _, x := range data {
			v := T((x - threshold) * inverseScale)
			u := T(xi * v)
			if !isFinite(u) || 1+u <= 0 {
				return p, false
			}
			r := log1pRatio(u)
			rp, rpp := mleRatioDerivatives(u, r)
			t := 1 / (1 + u)
			a := 1 + xi
			av := T(a * v)
			p.v = p.v - s - T(av*r)
			p.g[0] = p.g[0] - 1 + T(av*t)
			p.g[1] = p.g[1] - T(v*r) - T(T(av*v)*rp)
			p.h[0][0] -= T(T(av*t) * t)
			p.h[0][1] = p.h[0][1] + T(v*t) - T(T(T(av*v)*t)*t)
			p.h[1][1] = p.h[1][1] - T(T(T(2*v)*v)*rp) - T(T(T(av*v)*v)*rpp)
		}
		p.h[1][0] = p.h[0][1]
		return p, isFinite(p.v)
	}
}

// GpdFitMle fits a GPD to the exceedances of data over a known threshold by maximizing
// sum(-ln(scale) - (1+shape)*z*log1pRatio(shape*z)), z=(x-threshold)/scale, in (ln scale, shape)
// with Newton steps from a method-of-moments start. Data and threshold share one unit; Loc is
// the threshold exactly, Scale has the data unit, Shape is unitless. InvalidInputError names
// "threshold", then "data" (fewer than three values, nonfinite values, or a value below the
// threshold). NoValueError denotes constant exceedances, an unusable start or a nonfinite
// estimate. NoConvergenceError denotes a failed Newton step or the iteration limit.
func GpdFitMle[T Float](data []T, threshold T) (Params[T], error) {
	if e := mleProfileData(data, threshold); e != nil {
		return Params[T]{}, e
	}
	sum, count := T(0), T(0)
	for _, x := range data {
		sum, count = sum+(x-threshold), count+1
	}
	mean := sum / count
	variance := T(0)
	for _, x := range data {
		d := (x - threshold) - mean
		variance += T(d * d)
	}
	variance /= count
	bound := fromF64[T](0.4)
	shape := fmin(fmax(T((1-T(T(mean*mean)/variance))*0.5), -bound), bound)
	start := []T{ln(T(mean * (1 - shape))), shape}
	point, err := newtonMax(mleFitPoint(data, threshold), start, []T{1, 1})
	if err != nil {
		return Params[T]{}, err
	}
	scale, shape := exp(point[0]), point[1]
	if !isFinite(scale) || scale <= 0 || !isFinite(shape) {
		return Params[T]{}, &NoValueError{"nonfinite estimate"}
	}
	return Params[T]{Loc: threshold, Scale: scale, Shape: shape}, nil
}

// GpdProfileLogLikelihood maximizes the fixed-shape GPD log-likelihood over ln(scale) and returns
// [scaleHat, lp]: scaleHat has the data unit, lp is the unitless maximum. The start is
// max(mean*(1-shape), -2*shape*maxExcess). InvalidInputError names "threshold", "data", then
// "shape". NoValueError denotes constant data, shape <= -1, an unusable start or a nonfinite
// profile. NoConvergenceError denotes a failed Newton iteration.
func GpdProfileLogLikelihood[T Float](data []T, threshold, shape T) ([2]T, error) {
	if e := firstError(mleProfileData(data, threshold), checkFinite("shape", shape)); e != nil {
		return [2]T{}, e
	}
	if shape <= -1 {
		return [2]T{}, &NoValueError{"no interior scale maximum for shape <= -1"}
	}
	sum, count, largest := T(0), T(0), T(0)
	for _, x := range data {
		y := x - threshold
		sum, count, largest = sum+y, count+1, fmax(largest, y)
	}
	start := fmax(T(T(sum/count)*(1-shape)), T(T(-2*shape)*largest))
	eval := func(theta []T) (newtonPoint[T], bool) {
		scale := exp(theta[0])
		v, e1 := GpdLogLikelihood(data, threshold, scale, shape)
		g, e2 := GpdScore(data, threshold, scale, shape)
		h, e3 := GpdObservedInformation(data, threshold, scale, shape)
		score := T(scale * g[0])
		return newtonPoint[T]{v, []T{score}, [][]T{{score - T(T(scale*scale)*h[0][0])}}}, e1 == nil && e2 == nil && e3 == nil
	}
	point, err := newtonMax(eval, []T{ln(start)}, []T{1})
	if err != nil {
		return [2]T{}, err
	}
	scale := exp(point[0])
	res, ok := eval(point)
	if !ok {
		return [2]T{}, &NoValueError{"nonfinite profile"}
	}
	if !isFinite(scale) || scale <= 0 {
		return [2]T{}, &NoValueError{"nonfinite profile scale"}
	}
	return [2]T{scale, res.v}, nil
}

// profileEnd walks from the fitted shape toward boundary in steps of 0.1 until the deviance
// exceeds critical, then solves for the crossing.
func profileEnd[T Float](deviance func(T) (T, error), fitShape, boundary, critical T) (T, error) {
	lowest, highest := fromF64[T](-0.99), fromF64[T](3)
	if fitShape <= lowest || fitShape >= highest {
		return 0, &NoValueError{"fitted shape outside profile search range"}
	}
	dir := choose(boundary < fitShape, T(-1), T(1))
	inner := fitShape
	for {
		outer := fmin(fmax(inner+T(dir*0.1), lowest), highest)
		d, err := deviance(outer)
		if err != nil {
			return 0, err
		}
		if d > critical {
			var failure error
			root, err := solveMonotone(func(xi T) T {
				v, e := deviance(xi)
				if e != nil {
					failure = e
					return T(math.NaN())
				}
				return v
			}, fmin(inner, outer), fmax(inner, outer), critical)
			return root, firstError(failure, err)
		}
		if outer == boundary {
			return 0, &NoValueError{"profile endpoint outside search range"}
		}
		inner = outer
	}
}

// GpdShapeProfileInterval returns the two shape values, unitless, where the profile
// likelihood-ratio deviance 2*(lmax - lp(shape)) equals critical (for example a chi-squared
// quantile with one degree of freedom). It steps by 0.1 from the fitted shape toward each
// boundary of [-0.99, 3], then solves the bracketed equation. InvalidInputError names "threshold",
// "data", then "critical" (must be finite and positive). NoValueError denotes constant data, an
// unavailable fit or no crossing in the range. NoConvergenceError denotes a failed solve.
func GpdShapeProfileInterval[T Float](data []T, threshold, critical T) ([2]T, error) {
	if e := firstError(mleProfileData(data, threshold), checkPositive("critical", critical)); e != nil {
		return [2]T{}, e
	}
	fit, err := GpdFitMle(data, threshold)
	if err != nil {
		return [2]T{}, err
	}
	lm, err := GpdLogLikelihood(data, threshold, fit.Scale, fit.Shape)
	if err != nil {
		return [2]T{}, err
	}
	deviance := func(xi T) (T, error) {
		p, e := GpdProfileLogLikelihood(data, threshold, xi)
		return T(2 * (lm - p[1])), e
	}
	ends := [2]T{fit.Shape, fit.Shape}
	for i, boundary := range []T{fromF64[T](-0.99), fromF64[T](3)} {
		if ends[i], err = profileEnd(deviance, fit.Shape, boundary, critical); err != nil {
			return [2]T{}, err
		}
	}
	return ends, nil
}
