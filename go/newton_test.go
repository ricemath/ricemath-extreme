package extreme

import (
	"errors"
	"math"
	"testing"
)

func pt(v float64, g []float64, h [][]float64) newtonPoint[float64] {
	return newtonPoint[float64]{v, g, h}
}

func TestNewtonQuadraticOneStep(t *testing.T) {
	calls := 0
	eval := func(p []float64) (newtonPoint[float64], bool) {
		calls++
		x, y := p[0], p[1]
		return pt(-x*x-y*y, []float64{-2 * x, -2 * y}, [][]float64{{-2, 0}, {0, -2}}), true
	}
	r, err := newtonMax(eval, []float64{0x1p-52, -0x1p-52}, []float64{1, 1})
	require(t, err == nil && math.Float64bits(r[0]) == 0 && math.Float64bits(r[1]) == 0 && calls == 2, r, err, calls)
}

func TestNewtonFlatQuartic(t *testing.T) {
	eval := func(p []float64) (newtonPoint[float64], bool) {
		x, y := p[0], p[1]
		return pt(-x*x*x*x-(y-1)*(y-1), []float64{-4 * x * x * x, -2 * (y - 1)}, [][]float64{{-12 * x * x, 0}, {0, -2}}), true
	}
	r, err := newtonMax(eval, []float64{1, 0}, []float64{1, 1})
	require(t, err == nil, err)
	near(t, r[0], 16.0/81, 16*0x1p-52)
	near(t, r[1], 1, 1e-12)
}

func TestNewtonSingularHessianAndIterationLimit(t *testing.T) {
	eval := func(p []float64) (newtonPoint[float64], bool) {
		return pt(-0.5*p[1]*p[1], []float64{0, -p[1]}, [][]float64{{0, 0}, {0, -1}}), true
	}
	r, err := newtonMax(eval, []float64{0, 1}, []float64{1, 1})
	require(t, err == nil, err)
	near(t, r[1], 0, 1e-12)
	flat := func([]float64) (newtonPoint[float64], bool) { return pt(0, []float64{1}, [][]float64{{0}}), true }
	_, err = newtonMax(flat, []float64{0}, []float64{1})
	require(t, errors.Is(err, ErrNoConvergence), err)
}

func TestNewtonOutsideStart(t *testing.T) {
	_, err := newtonMax(func([]float32) (newtonPoint[float32], bool) { return newtonPoint[float32]{}, false }, []float32{0, 0}, []float32{1, 1})
	require(t, errors.Is(err, ErrNoValue), err)
}
