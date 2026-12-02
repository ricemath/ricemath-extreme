package extreme

import "math"

// gevMlePoint evaluates the analytic score and Hessian in (loc, ln(scale), shape).
func gevMlePoint[T Float](data []T) newtonEval[T] {
	return func(theta []T) (newtonPoint[T], bool) {
		m, s, xi := theta[0], theta[1], theta[2]
		q := exp(-s)
		p := newtonPoint[T]{g: make([]T, 3), h: [][]T{make([]T, 3), make([]T, 3), make([]T, 3)}}
		for _, x := range data {
			z := T((x - m) * q)
			u := T(xi * z)
			if !isFinite(u) || 1+u <= 0 {
				return p, false
			}
			r := log1pRatio(u)
			rp, rpp := mleRatioDerivatives(u, r)
			inv := 1 / (1 + u)
			inv2 := T(inv * inv)
			l := T(z * r)
			e := exp(-l)
			a := e - 1 - xi
			dl := [3]T{T(-q * inv), T(-z * inv), T(T(z*z) * rp)}
			ddl := [3][3]T{
				{T(T(T(-xi*q)*q) * inv2), T(q * inv2), T(T(q*z) * inv2)},
				{T(q * inv2), T(z * inv2), T(T(z*z) * inv2)},
				{T(T(q*z) * inv2), T(T(z*z) * inv2), T(T(T(z*z)*z) * rpp)},
			}
			p.v = p.v - s - T((1+xi)*l) - e
			for j, lj := range dl {
				p.g[j] += T(a * lj)
				for k, lk := range dl {
					cross := choose(j == 2, lk, T(0)) + choose(k == 2, lj, T(0))
					p.h[j][k] = p.h[j][k] + T(a*ddl[j][k]) - T(T(e*lj)*lk) - cross
				}
			}
			p.g[1]--
			p.g[2] -= l
		}
		return p, isFinite(p.v)
	}
}

func gevMleStart[T Float](data []T) (Params[T], error) {
	if checkSorted(data) == nil {
		p, e := GevFitPwm(data)
		bound := fromF64[T](0.4)
		p.Shape = fmin(fmax(p.Shape, -bound), bound)
		return p, e
	}
	sum, count := T(0), T(0)
	for _, x := range data {
		sum += x
		count++
	}
	mean := sum / count
	variance := T(0)
	for _, x := range data {
		d := x - mean
		variance += T(d * d)
	}
	variance /= count
	scale := sqrt(T(6*variance)) / fromF64[T](math.Pi)
	return Params[T]{Loc: mean - T(fromF64[T](euler)*scale), Scale: scale, Shape: fromF64[T](0.1)}, nil
}

// GevFitMle maximizes sum(-ln(scale)-(1+shape)*L-exp(-L)), with
// L=log1p(shape*z)/shape, z=(x-loc)/scale, continued at shape zero.
// Data, Loc and Scale share one unit; Shape is dimensionless. Sorted data use a
// PWM start, otherwise Gumbel moments. InvalidInputError names "data" for fewer
// than three or nonfinite values. NoValueError denotes constant data, an unusable
// start or nonfinite estimates; NoConvergenceError denotes a failed PWM/Newton solve.
func GevFitMle[T Float](data []T) (Params[T], error) {
	if e := checkData(data, 3); e != nil {
		return Params[T]{}, e
	}
	constant := true
	for _, x := range data {
		constant = constant && x == data[0]
	}
	if constant {
		return Params[T]{}, &NoValueError{"constant data"}
	}
	p, e := gevMleStart(data)
	if e != nil {
		return Params[T]{}, e
	}
	if !isFinite(p.Scale) || p.Scale <= 0 {
		return Params[T]{}, &NoValueError{"nonfinite starting scale"}
	}
	start := []T{p.Loc, ln(p.Scale), p.Shape}
	eval := gevMlePoint(data)
	if _, ok := eval(start); !ok {
		start[2] = 0
	}
	weights := []T{p.Scale / fmax(1, abs(p.Loc)), 1, 1}
	point, e := newtonMax(eval, start, weights)
	if e != nil {
		return Params[T]{}, e
	}
	p = Params[T]{Loc: point[0], Scale: exp(point[1]), Shape: point[2]}
	if !isFinite(p.Loc) || !isFinite(p.Scale) || p.Scale <= 0 || !isFinite(p.Shape) {
		return Params[T]{}, &NoValueError{"nonfinite estimate"}
	}
	return p, nil
}
