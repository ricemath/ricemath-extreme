package extreme

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestReplayF64(t *testing.T) {
	replayGev[float64](t, [][2]int{{443, 14}, {452, 104}, {443, 14}, {452, 14}, {484, 58}})
}

func TestReplayF32(t *testing.T) {
	replayGev[float32](t, [][2]int{{429, 14}, {452, 113}, {445, 14}, {435, 14}, {484, 121}})
}

func replayGev[T Float](t *testing.T, counts [][2]int) {
	t.Helper()
	for i, f := range []func(T, T, T, T) (T, error){GevPdf[T], GevLnPdf[T], GevCdf[T], GevSf[T], GevQuantile[T]} {
		r := replayArgs[T, T](t, []string{"gev_pdf", "gev_ln_pdf", "gev_cdf", "gev_sf", "gev_quantile"}[i], f)
		t.Logf("%+v", r)
		require(t, [2]int{r.rows, r.errorRows} == counts[i], r)
	}
}

func TestGevCdfProperties(t *testing.T) {
	for _, k := range []float64{-1.5, -0.3, -1e-9, -1e-300, 0, 1e-300, 1e-9, 0.3, 2} {
		last := 0.0
		for i := 0; i < 40; i++ {
			x := 5 + 2*(-3+0.2*float64(i))
			c, d := must(t, GevCdf[float64], x, 5, 2, k), must(t, GevPdf[float64], x, 5, 2, k)
			near(t, c+must(t, GevSf[float64], x, 5, 2, k), 1, 4*0x1p-52)
			require(t, c >= last, "cdf decreases")
			last = c
			if c > 0 && c < 1 {
				near(t, must(t, GevQuantile[float64], c, 5, 2, k), x, 1e-9*(1+math.Abs(x)))
			}
			l, e := GevLnPdf(x, 5, 2, k)
			if e == nil {
				near(t, math.Exp(l), d, 1e-14*(d+1e-300))
			} else {
				require(t, errors.Is(e, ErrNoValue) && d == 0, e, d)
			}
		}
	}
}

func TestGevCdfShapeZero(t *testing.T) {
	for _, x := range []float64{-1, 0.5, 4} {
		g := must(t, GevCdf[float64], x, 0, 1, 0)
		for _, k := range []float64{1e-12, -1e-12, 1e-300} {
			near(t, must(t, GevCdf[float64], x, 5, 2, k), g, 1e-11*g)
		}
		g32, e := GevCdf(float32(x), 0, 1, 0)
		require(t, e == nil, e)
		near(t, float64(g32), g, 4*math.Ldexp(1, -23)*g)
	}
	near(t, must(t, GevQuantile[float64], 0.9, 0, 1, -1e-300), must(t, GevQuantile[float64], 0.9, 0, 1, 0), math.Ldexp(1, -51))
}

func TestGevPdfSupportAndErrors(t *testing.T) {
	for _, k := range []float64{-0.5, 0.5} {
		for _, x := range []float64{-1 / k, -3 / k} {
			near(t, must(t, GevPdf[float64], x, 0, 1, k), 0, 0)
			c := choose(k < 0, 1.0, 0.0)
			near(t, must(t, GevCdf[float64], x, 0, 1, k), c, 0)
			near(t, must(t, GevSf[float64], x, 0, 1, k), 1-c, 0)
			_, e := GevLnPdf(x, 0, 1, k)
			require(t, errors.Is(e, ErrNoValue), e)
		}
		p := choose(k < 0, 1.0, 0.0)
		near(t, must(t, GevQuantile[float64], p, 0, 1, k), -1/k, 0)
	}
	for _, f := range []func(float64, float64, float64, float64) (float64, error){GevPdf[float64], GevLnPdf[float64], GevCdf[float64], GevSf[float64], GevQuantile[float64]} {
		for i, name := range []string{"x", "loc", "scale", "shape"} {
			a := [4]float64{choose(i <= 0, math.NaN(), 0.5), choose(i <= 1, math.NaN(), 0.0), choose(i <= 2, math.NaN(), 1.0), math.NaN()}
			_, e := f(a[0], a[1], a[2], a[3])
			var bad *InvalidInputError
			require(t, errors.As(e, &bad) && (bad.Name == name || (i == 0 && bad.Name == "p")), name, e)
		}
	}
}

func TestParamsLMoments(t *testing.T) {
	p := Params[float32]{1, 2, 3}
	m := LMoments[float64]{1, 2, 3, 1.5}
	require(t, p.Scale == 2 && m.T3 == m.L3/m.L2, p, m)
}

func must(t *testing.T, f func(float64, float64, float64, float64) (float64, error), a, b, c, d float64) float64 {
	t.Helper()
	v, e := f(a, b, c, d)
	require(t, e == nil, e)
	return v
}

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func near(t *testing.T, a, b, tol float64) { t.Helper(); require(t, math.Abs(a-b) <= tol, a, b, tol) }

func TestReplayRejectsWrongValues(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + math.Ldexp(1, -40)} {
		sink := &replaySink{}
		replayArgs[float64, float64](sink, "gev_pdf", func(x, l, s, k float64) (float64, error) { v, e := GevPdf(x, l, s, k); return v * factor, e })
		require(t, len(sink.messages) == 1 && strings.HasPrefix(sink.messages[0], "failed rows"), sink.messages)
	}
}

func TestRatiosAtAndNearZero(t *testing.T) {
	for _, a := range [][3]float64{{log1pRatio(0.0), 1, 0}, {float64(exprel(float32(0))), 1, 0}, {log1pRatio(1e-20), 1, 1}, {exprel(-1e-20), 1, 1}, {log1pRatio(1.0), math.Ln2, 2}, {exprel(1.0), math.E - 1, 2}} {
		near(t, a[0], a[1], a[2]*0x1p-52*math.Abs(a[1]))
	}
}

func TestLogGammaSeriesAndLibmAgree(t *testing.T) {
	for _, x := range []float64{-0.25, -0.1, 0.1, 0.25} {
		v := lnGamma(1 + x)
		near(t, x*lnGamma1pRatio(x), v, 16*0x1p-52*math.Abs(v))
	}
	v := lnGamma(0.6) - 2*lnGamma(0.8)
	for _, a := range [][3]float64{{lnGamma1pRatio(0.0), -euler, 1}, {lnGamma1p(1.0), 0, 1}, {gammaVarianceRatio(0.2) * 0.04, v, 64}, {gammaVarianceRatio(0.0), math.Pi * math.Pi / 6, 2}} {
		near(t, a[0], a[1], a[2]*0x1p-52*choose(a[1] == 0, 1, math.Abs(a[1])))
	}
}

func TestFloatHelpers(t *testing.T) {
	require(t, fmin(math.NaN(), 1) == 1 && fmax(math.NaN(), 1) == 1 && isNaN(fmin(1, math.NaN())) && isNaN(fmax(1, math.NaN())), "NaN")
	near(t, sqrt(4.0), 2, 0)
	near(t, powf(2.0, 10.0), 1024, 0)
	require(t, checkData([]float64{1, math.NaN()}, 3).Error() == "invalid input data: has too few values" && checkData([]float64{math.NaN()}, 1) != nil && checkSorted([]float64{2, 1}) != nil && checkSorted([]float64{1, 2}) == nil, "data")
}
