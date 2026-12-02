// Moment tests replay independent references and check affine rules and limits.
package extreme

import (
	"errors"
	"math"
	"testing"
)

func TestGevMeanGevVarianceGpdMeanGpdVarianceReplay(t *testing.T) {
	replayMoments[float64](t)
	replayMoments[float32](t)
}

func replayMoments[T Float](t *testing.T) {
	t.Helper()
	for i, f := range []func(T, T, T) (T, error){GevMean[T], GevVariance[T], GpdMean[T], GpdVariance[T]} {
		name := []string{"gev_mean", "gev_variance", "gpd_mean", "gpd_variance"}[i]
		r := replay3[T, T](t, name, f)
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
		require(t, r.rows == 86 && r.errorRows == []int{14, 23, 14, 23}[i], name, r)
	}
}

func TestGevMeanGevVarianceLocationAndScaleRules(t *testing.T) {
	for _, k := range []float64{-0.6, -1e-10, 0, 0.2, 0.45} {
		m, e1 := GevMean(0.0, 1.0, k)
		v, e2 := GevVariance(0.0, 1.0, k)
		m2, e3 := GevMean(7.0, 3.0, k)
		v2, e4 := GevVariance(7.0, 3.0, k)
		require(t, firstError(e1, e2, e3, e4) == nil && v > 0 && math.Abs(m2-(7+float64(3*m))) <= 1e-14*(1+math.Abs(m2)) && math.Abs(v2-float64(9*v)) <= 1e-14*v2, k)
	}
}

func TestGevMeanGevVarianceContinuousAtShapeZero(t *testing.T) {
	m, e1 := GevMean(0.0, 1.0, 0.0)
	v, e2 := GevVariance(0.0, 1.0, 0.0)
	require(t, firstError(e1, e2) == nil, e1, e2)
	for _, k := range []float64{1e-12, -1e-12} {
		nearM, em := GevMean(0.0, 1.0, k)
		nearV, ev := GevVariance(0.0, 1.0, k)
		require(t, firstError(em, ev) == nil && math.Abs(nearM-m) <= 1e-11 && math.Abs(nearV-v) <= 1e-11, k)
	}
	m, e1 = GpdMean(2.0, 3.0, 0.0)
	v, e2 = GpdVariance(2.0, 3.0, 0.0)
	require(t, firstError(e1, e2) == nil && math.Abs(m-5) <= 1e-15 && math.Abs(v-9) <= 1e-14, m, v)
}

func TestGevMeanGevVarianceMethodsMeetAtSwitch(t *testing.T) {
	for i, f := range []func(float64, float64, float64) (float64, error){GevMean[float64], GevVariance[float64]} {
		k := []float64{0.25, -0.25}[i]
		below, e1 := f(0, 1, k)
		above, e2 := f(0, 1, k+math.Copysign(1e-15, k))
		bound := 1e-13 * choose(i == 0, 1.0, below)
		require(t, firstError(e1, e2) == nil && math.Abs(below-above) <= bound, below, above)
	}
}

func TestGevMeanGevVarianceGpdMeanGpdVarianceErrors(t *testing.T) {
	momentErrors[float64](t)
	momentErrors[float32](t)
}

func momentErrors[T Float](t *testing.T) {
	t.Helper()
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for i, f := range []func(T, T, T) (T, error){GevMean[T], GevVariance[T], GpdMean[T], GpdVariance[T]} {
		for _, c := range []struct {
			loc, scale, shape T
			name              string
		}{
			{nan, 0, nan, "loc"},
			{inf, 1, 0, "loc"},
			{0, 0, nan, "scale"},
			{0, -1, 0, "scale"},
			{0, inf, 0, "scale"},
			{0, nan, 0, "scale"},
			{0, 1, nan, "shape"},
			{0, 1, inf, "shape"},
		} {
			_, err := f(c.loc, c.scale, c.shape)
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == c.name, c, err)
		}
		limit := choose(i%2 == 0, T(1), T(0.5))
		for _, shape := range []T{limit, 2} {
			_, err := f(0, 1, shape)
			var noValue *NoValueError
			require(t, errors.As(err, &noValue), i, shape, err)
		}
		maxFinite := choose(is32[T](), math.MaxFloat32, math.MaxFloat64)
		_, err := f(T(maxFinite), T(maxFinite), choose(i%2 == 0, T(0.4), T(0)))
		require(t, errors.Is(err, ErrNoValue), i, err)
	}
}
