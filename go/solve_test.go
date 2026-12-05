package extreme

import (
	"errors"
	"math"
	"testing"
)

func checkRoots(t *testing.T, f func(float64) float64, lo, hi, root, outside float64) {
	t.Helper()
	found, err := solveMonotone(f, lo, hi, f(root))
	require(t, err == nil, err)
	near(t, found, root, 16*0x1p-52)
	end, err := solveMonotone(f, lo, hi, f(lo))
	require(t, err == nil && math.Float64bits(end) == math.Float64bits(lo), end, err)
	_, err = solveMonotone(f, lo, hi, outside)
	require(t, errors.Is(err, ErrNoValue), err)
}

func TestSolveRootEndAndNoRootOnCubeAndExp(t *testing.T) {
	checkRoots(t, func(x float64) float64 { return x * x * x }, -2, 4, 2, 100)
	checkRoots(t, math.Exp, 0.5, 2, 1, 0.1)
	end, err := solveMonotone(func(x float32) float32 { return x * x * x }, -2, 3, -8)
	require(t, err == nil && end == -2, end, err)
}
