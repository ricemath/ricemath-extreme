package extreme

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"testing"
)

func TestReplay(t *testing.T) { replayGev[float64](t); replayGev[float32](t) }
func replayGev[T Float](t *testing.T) {
	t.Helper()
	counts := choose(is32[T](), [5][2]int{{429, 14}, {452, 113}, {445, 14}, {435, 14}, {484, 121}}, [5][2]int{{443, 14}, {452, 104}, {443, 14}, {452, 14}, {484, 58}})
	for i, f := range []func(T, T, T, T) (T, error){GevPdf[T], GevLnPdf[T], GevCdf[T], GevSf[T], GevQuantile[T]} {
		r := replay4[T, T](t, []string{"gev_pdf", "gev_ln_pdf", "gev_cdf", "gev_sf", "gev_quantile"}[i], f)
		t.Logf("%+v", r)
		require(t, [2]int{r.rows, r.errorRows} == counts[i], r)
	}
}

func TestGevCdfPropertiesAndShapeZero(t *testing.T) {
	for _, k := range []float64{-1.5, -0.3, -1e-9, -1e-300, 0, 1e-300, 1e-9, 0.3, 2} {
		last := 0.0
		for i := 0; i < 40; i++ {
			x := -3 + 0.2*float64(i)
			c, d := must(t, GevCdf[float64], x, 0, 1, k), must(t, GevPdf[float64], x, 0, 1, k)
			near(t, c+must(t, GevSf[float64], x, 0, 1, k), 1, 4*0x1p-52)
			require(t, c >= last, "cdf decreases")
			last = c
			if c > 0 && c < 1 {
				near(t, must(t, GevQuantile[float64], c, 0, 1, k), x, 1e-9*(1+math.Abs(x)))
			}
			l, e := GevLnPdf(x, 0, 1, k)
			require(t, e == nil || errors.Is(e, ErrNoValue), e)
			near(t, choose(e == nil, math.Exp(l), 0), d, 1e-14*(d+1e-300))
		}
	}

	for _, x := range []float64{-1, 0.5, 4} {
		g := must(t, GevCdf[float64], x, 0, 1, 0)
		for _, k := range []float64{1e-12, -1e-12, 1e-300} {
			near(t, must(t, GevCdf[float64], x, 0, 1, k), g, 1e-11*g)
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
			c := choose(k < 0, 1.0, 0.0)
			for kind, want := range []float64{0, 0, c, 1 - c} {
				got, e := gev(x, 0, 1, k, kind)
				require(t, got == want && ((kind == 1 && errorOK("NoValue", e)) || (kind != 1 && e == nil)), kind, got, e)
			}
		}
		p := choose(k < 0, 1.0, 0.0)
		near(t, must(t, GevQuantile[float64], p, 0, 1, k), -1/k, 0)
	}
	for _, f := range []func(float64, float64, float64, float64) (float64, error){GevPdf[float64], GevLnPdf[float64], GevCdf[float64], GevSf[float64], GevQuantile[float64]} {
		for i, name := range []string{"x", "loc", "scale", "shape"} {
			a := [4]float64{choose(i <= 0, math.NaN(), 0.5), choose(i <= 1, math.NaN(), 0.0), choose(i <= 2, math.NaN(), 1.0), math.NaN()}
			_, e := f(a[0], a[1], a[2], a[3])
			require(t, errorOK("InvalidInput:"+name, e) || (i == 0 && errorOK("InvalidInput:p", e)), name, e)
		}
	}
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
		require(t, len(sink.m) == 1 && strings.HasPrefix(sink.m[0], "failed rows"), sink.m)
	}
}

func TestRatiosAtAndNearZeroAndLogGammaSeriesAndLibmAgree(t *testing.T) {
	for _, a := range [][3]float64{{log1pRatio(0.0), 1, 0}, {float64(exprel(float32(0))), 1, 0}, {log1pRatio(1e-20), 1, 1}, {exprel(-1e-20), 1, 1}, {log1pRatio(1.0), math.Ln2, 2}, {exprel(1.0), math.E - 1, 2}} {
		near(t, a[0], a[1], a[2]*0x1p-52*math.Abs(a[1]))
	}

	for _, x := range []float64{-0.25, -0.1, 0.1, 0.25} {
		v := lnGamma(1 + x)
		near(t, x*lnGamma1pRatio(x), v, 16*0x1p-52*math.Abs(v))
	}
	v := lnGamma(0.6) - 2*lnGamma(0.8)
	for _, a := range [][3]float64{{lnGamma1pRatio(0.0), -euler, 1}, {lnGamma1p(1.0), 0, 1}, {gammaVarianceRatio(0.2) * 0.04, v, 64}, {gammaVarianceRatio(0.0), math.Pi * math.Pi / 6, 2}} {
		near(t, a[0], a[1], a[2]*0x1p-52*choose(a[1] == 0, 1, math.Abs(a[1])))
	}
}

func TestParamsLMomentsAndFloatHelpers(t *testing.T) {
	p := Params[float32]{1, 2, 3}
	m := LMoments[float64]{1, 2, 3, 1.5}
	require(t, p.Scale == 2 && m.T3 == m.L3/m.L2, p, m)

	require(t, fmin(math.NaN(), 1) == 1 && fmax(math.NaN(), 1) == 1 && isNaN(fmin(1, math.NaN())) && isNaN(fmax(1, math.NaN())), "NaN")
	require(t, sqrt(4.0) == 2 && powf(2.0, 10.0) == 1024, "math")
	require(t, checkData([]float64{1, math.NaN()}, 3).Error() == "invalid input data: has too few values" && checkData([]float64{math.NaN()}, 1) != nil && checkSorted([]float64{2, 1}) != nil && checkSorted([]float64{1, 2}) == nil, "data")
}

// TestReplayValueFailuresKeepReport checks the Rust helper's early-error and NaN rules.
func TestReplayValueFailuresKeepReport(t *testing.T) {
	r := append([]string(nil), load[float64]()[0]...)
	p := report{worst: 1}
	require(t, !checkValue[float64](r, "", 0.0, &NoValueError{"test"}, &p), "unexpected error passed")
	require(t, p.worst == 1, "an error return must not contribute a numeric result", p)
	require(t, !checkValue[float64](r, "", math.NaN(), nil, &p), "NaN passed")
	require(t, p.worst == 1, "NaN must not poison the largest measured error", p)
}

func TestReplayMissingFunctionAndWrongErrors(t *testing.T) {
	sink := &replaySink{}
	r := replayArgs[float64, float64](sink, "missing_function", GevPdf[float64])
	require(t, r.rows == 0 && len(sink.m) == 1 && strings.HasPrefix(sink.m[0], "failed rows"), r, sink.m)
	sink = &replaySink{}
	replayArgs[float64, float64](sink, "gev_cdf", func(x, l, s, k float64) (float64, error) {
		v, e := GevCdf(x, l, s, k)
		if e != nil {
			e = &InvalidInputError{"wrong", "test"}
		}
		return v, e
	})
	require(t, len(sink.m) == 1 && strings.HasPrefix(sink.m[0], "failed rows"), sink.m)
}

// oracleCall verifies replay argument mapping and feeds independent fixture values
// back to the checker; it never calls a distribution or estimator under test.
func oracleCall[T Float, R any](t *testing.T, name string) func([]T, ...T) (R, error) {
	t.Helper()
	rows := [][]string{}
	for _, r := range load[T]() {
		if r[0] == name {
			rows = append(rows, r)
		}
	}
	index, data := 0, samples()
	return func(d []T, a ...T) (R, error) {
		t.Helper()
		r := rows[index]
		index++
		for i, v := range a {
			want := fromF64[T](num(r[2+i]))
			require(t, v == want || (isNaN(v) && isNaN(want)), name, i, v, want)
		}
		sample, field, split := strings.Cut(r[1], "/")
		wantData := data[sample]
		require(t, len(d) == len(wantData), name, len(d), len(wantData))
		for i, v := range d {
			want := fromF64[T](wantData[i])
			require(t, v == want || (isNaN(v) && isNaN(want)), name, i, v)
		}
		var out R
		if r[7] != "-" {
			if n, ok := strings.CutPrefix(r[7], "InvalidInput:"); ok {
				return out, &InvalidInputError{n, "oracle"}
			}
			return out, &NoValueError{"oracle"}
		}
		value := reflect.ValueOf(&out).Elem()
		if value.Kind() == reflect.Struct {
			if !split {
				field = r[1]
			}
			value = value.FieldByNameFunc(func(s string) bool { return strings.EqualFold(s, field) })
		}
		require(t, value.IsValid(), name, field)
		value.SetFloat(float64(fromF64[T](num(r[8]))))
		return out, nil
	}
}

func TestReplayArgumentShapesAndOracle(t *testing.T) {
	replayOracle[float64](t)
	replayOracle[float32](t)
}

func replayOracle[T Float](t *testing.T) {
	t.Helper()
	a := oracleCall[T, LMoments[T]](t, "gev_l_moments")
	t.Logf("%+v", replay3(t, "gev_l_moments", func(x, y, z T) (LMoments[T], error) { return a(nil, x, y, z) }))
	b := oracleCall[T, T](t, "gpd_return_level")
	t.Logf("%+v", replay5(t, "gpd_return_level", func(v, w, x, y, z T) (T, error) { return b(nil, v, w, x, y, z) }))
	c := oracleCall[T, LMoments[T]](t, "sample_l_moments")
	t.Logf("%+v", replayData(t, "sample_l_moments", func(d []T) (LMoments[T], error) { return c(d) }))
	d := oracleCall[T, Params[T]](t, "gpd_fit_pwm")
	t.Logf("%+v", replayData1(t, "gpd_fit_pwm", func(v []T, x T) (Params[T], error) { return d(v, x) }))
	e := oracleCall[T, T](t, "gev_log_likelihood")
	t.Logf("%+v", replayData3(t, "gev_log_likelihood", func(d []T, x, y, z T) (T, error) { return e(d, x, y, z) }))
}

func TestReplayExactZeroScaleAndRouteX(t *testing.T) {
	r := append([]string(nil), load[float64]()[0]...)
	o := num(r[8])
	r[10] = "0"
	p := report{}
	require(t, checkValue[float64](r, "", o, nil, &p), "exact oracle rejected")
	require(t, !checkValue[float64](r, "", math.Nextafter(o, math.Inf(1)), nil, &p), "zero scale allowed rounding error")
	require(t, !checkValue[float64](r, "loc", o, nil, &p), "scalar accepted a field")
	require(t, !checkValue[float64](r, "LOC", Params[float64]{Loc: o}, nil, &p), "field names must match Rust exactly")
	r[12] = "nan"
	require(t, !checkValue[float64](r, "", o, nil, &p), "route X NaN passed")
	require(t, p.xRows == 2 && p.worst == 0, p)
}

func TestGevCdfAndSfSumAndQuantileInvertsCdf(t *testing.T) {
	for _, k := range []float64{-1.5, -0.3, -1e-9, -1e-300, 0, 1e-300, 1e-9, 0.3, 2} {
		for _, z := range []float64{-0.4, 0, 0.7, 3} {
			x := 5 + 2*z
			c := must(t, GevCdf[float64], x, 5, 2, k)
			near(t, c+must(t, GevSf[float64], x, 5, 2, k), 1, 4*0x1p-52)
			if c > 0 && c < 1 {
				near(t, must(t, GevQuantile[float64], c, 5, 2, k), x, 1e-9*(1+math.Abs(x)))
			}
		}
	}
}
