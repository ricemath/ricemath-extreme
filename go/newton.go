package extreme

import "math"

// newtonPoint is the value, gradient and Hessian at a point.
type newtonPoint[T Float] struct {
	v T
	g []T
	h [][]T
}

// newtonEval gives the point data, or ok=false outside the parameter space.
type newtonEval[T Float] func(theta []T) (p newtonPoint[T], ok bool)

// direction solves H d = -g by partial pivoting on private copies.
func direction[T Float](hess [][]T, g []T) ([]T, bool) {
	n := len(g)
	h := make([][]T, n)
	b := make([]T, n)
	for i := range h {
		h[i] = append([]T(nil), hess[i]...)
		b[i] = -g[i]
	}
	for k := range n {
		pivot, largest := k, T(0)
		for i := k; i < n; i++ {
			if a := abs(h[i][k]); a > largest {
				largest, pivot = a, i
			}
		}
		if largest == 0 || !isFinite(largest) {
			return nil, false
		}
		h[k], h[pivot] = h[pivot], h[k]
		b[k], b[pivot] = b[pivot], b[k]
		row, rhs := h[k], b[k]
		for i := k + 1; i < n; i++ {
			factor := h[i][k] / row[k]
			for j := k; j < n; j++ {
				h[i][j] -= T(factor * row[j])
			}
			b[i] -= T(factor * rhs)
		}
	}
	d := make([]T, n)
	for i := n - 1; i >= 0; i-- {
		sum := T(0)
		for j := i + 1; j < n; j++ {
			sum += T(h[i][j] * d[j])
		}
		v := (b[i] - sum) / h[i][i]
		if !isFinite(v) {
			return nil, false
		}
		d[i] = v
	}
	return d, true
}

func dot[T Float](a, b []T) T {
	s := T(0)
	for i := range a {
		s += T(a[i] * b[i])
	}
	return s
}

// halve tries d, d/2, ... up to 60 halvings; it returns the accepted point and the step used.
func halve[T Float](eval newtonEval[T], theta, d []T, current T) (next []T, p newtonPoint[T], full, ok bool) {
	slack := T(T(8*epsilon[T]()) * (1 + abs(current)))
	for halves := 0; halves <= 60; halves++ {
		next = make([]T, len(theta))
		for i := range next {
			next[i] = theta[i] + d[i]
		}
		if trial, good := eval(next); good && isFinite(trial.v) && trial.v >= current-slack {
			return next, trial, halves == 0, true
		}
		for i := range d {
			d[i] *= 0.5
		}
	}
	return nil, p, false, false
}

// stepDirection gives the Newton step, or the gradient step when H is singular or d.g <= 0.
func stepDirection[T Float](p newtonPoint[T]) ([]T, bool) {
	if d, ok := direction(p.h, p.g); ok && dot(d, p.g) > 0 {
		return d, true
	}
	norm := sqrt(dot(p.g, p.g))
	d := make([]T, len(p.g))
	for i := range d {
		d[i] = p.g[i] / (1 + norm)
	}
	return d, false
}

// newtonMax maximizes a smooth function with damped Newton steps and a gradient fallback.
func newtonMax[T Float](eval newtonEval[T], start, weights []T) ([]T, error) {
	theta := append([]T(nil), start...)
	cur, ok := eval(theta)
	if !ok {
		return nil, &NoValueError{"start outside parameter space"}
	}
	previous, consecutive := T(math.Inf(1)), 0
	for range 100 {
		d, isNewton := stepDirection(cur)
		next, res, full, accepted := halve(eval, theta, d, cur.v)
		if !accepted {
			return nil, &NoConvergenceError{"no acceptable Newton step"}
		}
		size := T(0)
		for i := range d {
			size = fmax(size, abs(d[i])/T(weights[i]*fmax(1, abs(theta[i]))))
		}
		consecutive = choose(isNewton && full, consecutive+1, 0)
		if size <= T(4*epsilon[T]()) || (consecutive >= 4 && size >= T(0.5*previous)) {
			return next, nil
		}
		previous, theta, cur = size, next, res
	}
	return nil, &NoConvergenceError{"Newton iteration limit"}
}
