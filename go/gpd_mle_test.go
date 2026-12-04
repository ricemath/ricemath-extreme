// GPD maximum likelihood tests: fixture replays, ports of the Rust tests and input errors.
package extreme

import (
	"errors"
	"math"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-extreme-rust/go/internal/fixture"
)

func TestGpdFitMleReplay(t *testing.T) { replayFit[float64](t); replayFit[float32](t) }

func replayFit[T Float](t *testing.T) {
	t.Helper()
	r := replayData1[T, Params[T]](t, "gpd_fit_mle", GpdFitMle[T])
	t.Logf("gpd_fit_mle: %+v", r)
	require(t, r.rows == 36 && r.errorRows == 27, r)
}

func TestGpdProfileLogLikelihoodReplay(t *testing.T) {
	replayProfile[float64](t, "gpd_profile.tsv")
	replayProfile[float32](t, "gpd_profile_f32.tsv")
}

func TestGpdShapeProfileIntervalProperties(t *testing.T) {
	profileProperties[float64](t)
	profileProperties[float32](t)
}

func profileProperties[T Float](t *testing.T) {
	t.Helper()
	for _, sample := range []struct {
		name      string
		threshold T
	}{{"gpd_a", 5}, {"gpd_c", 2}} {
		data := profileData[T](sample.name)
		fit, err := GpdFitMle(data, sample.threshold)
		require(t, err == nil, err)
		lm, err := GpdLogLikelihood(data, sample.threshold, fit.Scale, fit.Shape)
		require(t, err == nil, err)
		tolerance := T(T(1024*epsilon[T]()) * (1 + abs(lm)))
		p, err := GpdProfileLogLikelihood(data, sample.threshold, fit.Shape)
		require(t, err == nil && abs(p[1]-lm) <= tolerance, sample.name, p, lm, err)
		previous := [2]T{fit.Shape, fit.Shape}
		for _, critical := range []T{2, 4} {
			ends, e := GpdShapeProfileInterval(data, sample.threshold, critical)
			require(t, e == nil && ends[0] < previous[0] && ends[1] > previous[1], sample.name, ends, previous, e)
			for _, end := range ends {
				p, e := GpdProfileLogLikelihood(data, sample.threshold, end)
				require(t, e == nil && abs(T(2*(lm-p[1]))-critical) <= tolerance, sample.name, end, critical, p, e)
			}
			previous = ends
		}
	}
	data := []T{0, 1, 2}
	p, err := GpdProfileLogLikelihood(data, 0, 0)
	require(t, err == nil && abs(p[0]-1) <= T(16*epsilon[T]()), p, err)
	_, err = GpdProfileLogLikelihood(data, 0, -1)
	require(t, errors.Is(err, ErrNoValue), err)
}

func profileData[T Float](name string) []T {
	switch name {
	case "empty":
		return nil
	case "nonfinite":
		return []T{T(math.NaN()), T(math.NaN()), T(math.NaN())}
	case "constant":
		return []T{1, 1, 1}
	}
	var out []T
	for _, v := range samples()[name] {
		out = append(out, T(v))
	}
	return out
}

func replayProfile[T Float](t *testing.T, file string) {
	t.Helper()
	table, err := fixture.Read("../tests/data/" + file)
	require(t, err == nil && len(table.Columns) == 9 && len(table.Rows) == 30, file, err)
	errorRows := 0
	for _, f := range table.Rows {
		data, threshold, arg := profileData[T](f[1]), T(num(f[2])), T(num(f[3]))
		fn := GpdProfileLogLikelihood[T]
		if f[0] == "gpd_shape_profile_interval" {
			fn = GpdShapeProfileInterval[T]
		}
		got, e := fn(data, threshold, arg)
		if f[4] != "-" {
			errorRows++
			require(t, errorOK(f[4], e), f, got, e)
			continue
		}
		require(t, e == nil, f, e)
		o, scale, k := fixtureList(f[5]), fixtureList(f[6]), num(f[7])
		require(t, k >= 1024 && math.Log2(k) == math.Floor(math.Log2(k)), f)
		for i, y := range got {
			require(t, math.Abs(float64(y)-o[i]) <= k*float64(epsilon[T]())*scale[i], "O", f, y)
			if f[8] != "-" {
				x := fixtureList(f[8])[i]
				require(t, math.Abs(float64(y)-x) <= 1e-4*math.Max(math.Abs(x), 1), "X", f, y)
			}
		}
	}
	t.Logf("%s: rows=%d errorRows=%d", file, len(table.Rows), errorRows)
	require(t, errorRows == 11, file, errorRows)
	replayFit[T](t)
}

func fixtureList(s string) []float64 {
	parts := strings.Split(s, ",")
	out := make([]float64, len(parts))
	for i, p := range parts {
		out[i] = num(p)
	}
	return out
}

func TestGpdFitMleOrderScaleLocationAndScore(t *testing.T) {
	names := samples()
	for _, r := range load[float64]() {
		if r[0] != "gpd_fit_mle" || r[7] != "-" || !strings.HasSuffix(r[1], "/scale") {
			continue
		}
		data, threshold := names[strings.TrimSuffix(r[1], "/scale")], num(r[2])
		p, err := GpdFitMle(data, threshold)
		require(t, err == nil && p.Loc == threshold, p, err)
		rev := slices.Clone(data)
		slices.Reverse(rev)
		q, err := GpdFitMle(rev, threshold)
		require(t, err == nil, err)
		near(t, p.Scale, q.Scale, 1e-12*math.Abs(p.Scale))
		near(t, p.Shape, q.Shape, 1e-12*math.Abs(p.Shape))
		scaled := make([]float64, len(data))
		for i, x := range data {
			scaled[i] = x * 3
		}
		q, err = GpdFitMle(scaled, threshold*3)
		require(t, err == nil, err)
		near(t, q.Scale, 3*p.Scale, 1e-11*3*p.Scale)
		near(t, q.Shape, p.Shape, 1e-11)
		like := func(s, xi float64) float64 {
			sum := 0.0
			for _, x := range data {
				z := (x - threshold) / math.Exp(s)
				sum += -s - (1+xi)*math.Log1p(xi*z)/xi
			}
			return sum
		}
		h, s, n := 1e-5, math.Log(p.Scale), float64(len(data))
		ds := like(s+h, p.Shape) - like(s-h, p.Shape)
		dx := like(s, p.Shape+h) - like(s, p.Shape-h)
		require(t, math.Abs(ds)/(2*h*n) < 1e-6 && math.Abs(dx)/(2*h*n) < 1e-6, r[1], ds, dx)
	}
}

func TestGpdFitMleInvalidAndConstantData(t *testing.T) {
	var bad *InvalidInputError
	_, e := GpdFitMle([]float64{0, 1, 2}, 1)
	require(t, errors.As(e, &bad) && bad.Name == "data", e)
	_, e = GpdFitMle([]float64{2, 2, 2, 2}, 1)
	require(t, errors.Is(e, ErrNoValue), e)
	_, e = GpdFitMle([]float64{2, 3, 4}, math.NaN())
	require(t, errors.As(e, &bad) && bad.Name == "threshold", e)
	_, e = GpdShapeProfileInterval([]float64{1, 2, 4}, 0, -1)
	require(t, errors.As(e, &bad) && bad.Name == "critical", e)
	_, e = GpdProfileLogLikelihood([]float64{1, 2, 4}, 0, math.NaN())
	require(t, errors.As(e, &bad) && bad.Name == "shape", e)
}
