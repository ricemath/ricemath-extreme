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
		r := replay4(t, []string{"gev_pdf", "gev_ln_pdf", "gev_cdf", "gev_sf", "gev_quantile"}[i], f)
		t.Logf("%+v", r)
		if [2]int{r.rows, r.errorRows} != counts[i] {
			t.Errorf("counts: %+v", r)
		}
	}
}

func TestGevCdfProperties(t *testing.T) {
	for _, k := range []float64{-1.5, -0.3, -1e-9, -1e-300, 0, 1e-300, 1e-9, 0.3, 2} {
		for _, z := range []float64{-0.4, 0, 0.7, 3} {
			x := 5 + 2*z
			c := must(t, GevCdf[float64], x, 5, 2, k)
			s := must(t, GevSf[float64], x, 5, 2, k)
			near(t, c+s, 1, 4*math.Ldexp(1, -52))
			if c > 0 && c < 1 {
				near(t, must(t, GevQuantile[float64], c, 5, 2, k), x, 1e-9*(1+math.Abs(x)))
			}
		}
		last := 0.0
		for i := 0; i < 40; i++ {
			x := -3 + 0.2*float64(i)
			c := must(t, GevCdf[float64], x, 0, 1, k)
			d := must(t, GevPdf[float64], x, 0, 1, k)
			if c < last {
				t.Fatal("cdf decreases")
			}
			last = c
			l, e := GevLnPdf(x, 0, 1, k)
			if e == nil {
				near(t, math.Exp(l), d, 1e-14*(d+1e-300))
			} else if !errors.Is(e, ErrNoValue) || d != 0 {
				t.Fatal(e, d)
			}
		}
	}
}

func TestGevCdfShapeZero(t *testing.T) {
	for _, x := range []float64{-1, 0.5, 4} {
		g := must(t, GevCdf[float64], x, 0, 1, 0)
		for _, k := range []float64{1e-12, -1e-12, 1e-300} {
			near(t, must(t, GevCdf[float64], x, 0, 1, k), g, 1e-11*g)
		}
		g32, e := GevCdf(float32(x), 0, 1, 0)
		if e != nil {
			t.Fatal(e)
		}
		near(t, float64(g32), g, 4*math.Ldexp(1, -23)*g)
	}
	near(t, must(t, GevQuantile[float64], 0.9, 0, 1, -1e-300), must(t, GevQuantile[float64], 0.9, 0, 1, 0), math.Ldexp(1, -51))
}

func TestGevPdfSupportAndErrors(t *testing.T) {
	for _, k := range []float64{-0.5, 0.5} {
		for _, x := range []float64{-1 / k, -3 / k} {
			near(t, must(t, GevPdf[float64], x, 0, 1, k), 0, 0)
			c, s := 0.0, 1.0
			if k < 0 {
				c, s = s, c
			}
			near(t, must(t, GevCdf[float64], x, 0, 1, k), c, 0)
			near(t, must(t, GevSf[float64], x, 0, 1, k), s, 0)
			_, e := GevLnPdf(x, 0, 1, k)
			if !errors.Is(e, ErrNoValue) {
				t.Fatal(e)
			}
		}
		p := 0.0
		if k < 0 {
			p = 1
		}
		near(t, must(t, GevQuantile[float64], p, 0, 1, k), -1/k, 0)
	}
	for _, f := range []func(float64, float64, float64, float64) (float64, error){GevPdf[float64], GevLnPdf[float64], GevCdf[float64], GevSf[float64], GevQuantile[float64]} {
		for i, name := range []string{"x", "loc", "scale", "shape"} {
			a := [4]float64{0.5, 0, 1, 0}
			for j := i; j < 4; j++ {
				a[j] = math.NaN()
			}
			_, e := f(a[0], a[1], a[2], a[3])
			var bad *InvalidInputError
			if !errors.As(e, &bad) || (bad.Name != name && (i != 0 || bad.Name != "p")) {
				t.Fatal(name, e)
			}
		}
	}
}

func TestParamsLMoments(t *testing.T) {
	p := Params[float32]{Loc: 1, Scale: 2, Shape: 3}
	m := LMoments[float64]{L1: 1, L2: 2, L3: 3, T3: 1.5}
	if p.Loc != 1 || p.Scale != 2 || p.Shape != 3 || m.T3 != m.L3/m.L2 {
		t.Fatal(p, m)
	}
}

func must(t *testing.T, f func(float64, float64, float64, float64) (float64, error), a, b, c, d float64) float64 {
	t.Helper()
	v, e := f(a, b, c, d)
	if e != nil {
		t.Fatal(e)
	}
	return v
}

func near(t *testing.T, a, b, tol float64) {
	t.Helper()
	if !(math.Abs(a-b) <= tol) {
		t.Fatalf("%g != %g (bound %g)", a, b, tol)
	}
}

func TestReplayRejectsWrongValues(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + math.Ldexp(1, -40)} {
		sink := &replaySink{}
		replay4(sink, "gev_pdf", func(x, l, s, k float64) (float64, error) { v, e := GevPdf(x, l, s, k); return v * factor, e })
		if len(sink.messages) != 1 || !strings.HasPrefix(sink.messages[0], "failed rows") {
			t.Fatal(sink.messages)
		}
	}
}

func TestRatiosAtAndNearZero(t *testing.T) {
	near(t, log1pRatio(0.0), 1, 0)
	near(t, float64(exprel(float32(0))), 1, 0)
	near(t, log1pRatio(1e-20), 1, math.Ldexp(1, -52))
	near(t, exprel(-1e-20), 1, math.Ldexp(1, -52))
	near(t, log1pRatio(1.0), math.Ln2, 2*math.Ldexp(1, -52)*math.Ln2)
	near(t, exprel(1.0), math.E-1, 2*math.Ldexp(1, -52)*(math.E-1))
}

func TestLogGammaSeriesAndLibmAgree(t *testing.T) {
	for _, x := range []float64{-0.25, -0.1, 0.1, 0.25} {
		v := lnGamma(1 + x)
		near(t, x*lnGamma1pRatio(x), v, 16*math.Ldexp(1, -52)*math.Abs(v))
	}
	near(t, lnGamma1pRatio(0.0), -euler, math.Ldexp(1, -52)*euler)
	near(t, lnGamma1p(1.0), 0, math.Ldexp(1, -52))
	v := lnGamma(0.6) - 2*lnGamma(0.8)
	near(t, gammaVarianceRatio(0.2)*0.04, v, 64*math.Ldexp(1, -52)*math.Abs(v))
	near(t, gammaVarianceRatio(0.0), math.Pi*math.Pi/6, 2*math.Ldexp(1, -52)*math.Pi*math.Pi/6)
}

func TestFloatHelpers(t *testing.T) {
	type single float32
	if !is32[single]() || is32[float64]() || epsilon[single]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("float identification")
	}
	for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		if isFinite(x) {
			t.Fatal(x)
		}
	}
	if fmin(math.NaN(), 1) != 1 || fmax(math.NaN(), 1) != 1 || !isNaN(fmin(1, math.NaN())) || !isNaN(fmax(1, math.NaN())) {
		t.Fatal("NaN order")
	}
	near(t, sqrt(4.0), 2, 0)
	near(t, powf(2.0, 10.0), 1024, 0)
	near(t, abs(-2.5), 2.5, 0)
	if checkData([]float64{1, math.NaN()}, 3).Error() != "invalid input data: has too few values" || checkData([]float64{1, math.NaN()}, 1) == nil || checkSorted([]float64{2, 1}) == nil || checkSorted([]float64{1, 1, 2}) != nil {
		t.Fatal("data checks")
	}
}

func TestReplayAdaptersAndFields(t *testing.T) {
	sink := &replaySink{}
	replay1(sink, "absent", func(float64) (float64, error) { return 0, nil })
	replay2(sink, "absent", func(float64, float64) (float64, error) { return 0, nil })
	replay3(sink, "absent", func(float64, float64, float64) (float64, error) { return 0, nil })
	replay5(sink, "absent", func(float64, float64, float64, float64, float64) (float64, error) { return 0, nil })
	replayData(sink, "absent", func([]float64) (Params[float64], error) { return Params[float64]{}, nil })
	replayData1(sink, "absent", func([]float64, float64) (Params[float64], error) { return Params[float64]{}, nil })
	replayData3(sink, "absent", func([]float64, float64, float64, float64) (LMoments[float64], error) { return LMoments[float64]{}, nil })
	if len(sink.messages) != 7 {
		t.Fatal(sink.messages)
	}
	for _, msg := range sink.messages {
		if !strings.Contains(msg, "no rows of absent") {
			t.Fatal(msg)
		}
	}
	for _, c := range []struct {
		v     any
		field string
		want  float64
		ok    bool
	}{{0.5, "", 0.5, true}, {0.5, "loc", 0.5, false}, {Params[float64]{1, 2, 3}, "scale", 2, true}, {Params[float64]{1, 2, 3}, "loc", 1, true}, {Params[float64]{1, 2, 3}, "shape", 3, true}, {LMoments[float64]{1, 2, 3, 4}, "l1", 1, true}, {LMoments[float64]{1, 2, 3, 4}, "l2", 2, true}, {LMoments[float64]{1, 2, 3, 4}, "l3", 3, true}, {LMoments[float64]{1, 2, 3, 4}, "t3", 4, true}, {nil, "", 0, false}} {
		y, ok := output[float64](c.v, c.field)
		if y != c.want || ok != c.ok {
			t.Fatal(c, y, ok)
		}
	}
}

func TestReplayBounds(t *testing.T) {
	r := row{o: 1, scale: 0, k: 16}
	p := report{}
	if checkValue[float64](r, 1.0, nil, &p) != "" || checkValue[float64](r, 1+math.Ldexp(1, -52), nil, &p) == "" || checkValue[float64](r, math.NaN(), nil, &p) == "" {
		t.Fatal("exact or NaN bound")
	}
	r.scale, r.x, r.hasX = 1, 2, true
	if checkValue[float64](r, 1.0, nil, &p) != "" || p.xRows != 1 {
		t.Fatal("route X allowance")
	}
	if errorOK("InvalidInput:x", &InvalidInputError{"p", "wrong"}) || errorOK("NoValue", &NoConvergenceError{"wrong"}) {
		t.Fatal("error match")
	}
}
