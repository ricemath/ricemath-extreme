// PWM tests replay generated fits and check location, scale and skewness.
package extreme

import (
	"math"
	"testing"
)

func TestGevFitPwmGpdFitPwmReplay(t *testing.T) {
	pwmReplay[float64](t)
	pwmReplay[float32](t)
}

func pwmReplay[T Float](t *testing.T) {
	t.Helper()
	g := replayData[T, Params[T]](t, "gev_fit_pwm", GevFitPwm[T])
	p := replayData1[T, Params[T]](t, "gpd_fit_pwm", GpdFitPwm[T])
	t.Logf("PWM f32=%v: GEV=%+v GPD=%+v", is32[T](), g, p)
	require(t, g.rows == 27 && g.errorRows == 12 && p.rows == 30 && p.errorRows == 18, g, p)
}

func TestGevFitPwmGpdFitPwmProperties(t *testing.T) {
	data, moved := make([]float64, 40), make([]float64, 40)
	for i := range data {
		data[i] = 5 + 2*math.Pow(float64(i+1), 1.3)
		moved[i] = 100 + 3*data[i]
	}
	for _, f := range []func([]float64, float64) (Params[float64], error){func(d []float64, _ float64) (Params[float64], error) { return GevFitPwm(d) }, GpdFitPwm[float64]} {
		a, e := f(data, data[0])
		b, eb := f(moved, moved[0])
		require(t, firstError(e, eb) == nil && abs(b.Loc-(100+3*a.Loc)) <= 1e-12*abs(b.Loc) && abs(b.Scale-3*a.Scale) <= 1e-12*b.Scale && abs(b.Shape-a.Shape) <= 1e-12, a, b, e, eb)
		for _, d := range [][]float64{{1, 3, 2, 4}, {1, 2}} {
			_, err := f(d, 0)
			require(t, errorOK("InvalidInput:data", err), err)
		}
		_, err := f([]float64{2, 2, 2, 2}, 0)
		require(t, errorOK("NoValue", err), err)
	}
	for _, shape := range []float64{-0.4, -1e-9, 0, 0.2, 0.6} {
		for i := range data {
			v, e := GevQuantile(float64(i+1)/41, 5, 2, shape)
			require(t, e == nil, e)
			data[i] = v
		}
		fit, e := GevFitPwm(data)
		m, em := SampleLMoments(data)
		factor := func(c float64) float64 {
			u := fit.Shape * math.Log(c)
			if u == 0 {
				return math.Log(c)
			}
			return math.Log(c) * math.Expm1(u) / u
		}
		require(t, firstError(e, em) == nil && abs(2*factor(3)/factor(2)-3-m.T3) <= 1e-13, fit, m, e, em)
	}
	_, e := GpdFitPwm([]float64{1, 2, 3}, 1.5)
	require(t, errorOK("InvalidInput:data", e), e)
	p, e := GpdFitPwm([]float64{1, 2, 4}, 1)
	require(t, e == nil && p.Loc == 1, p, e)
}
