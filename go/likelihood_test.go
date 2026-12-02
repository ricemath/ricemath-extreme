// Likelihood tests replay scalar, gradient and Hessian references in both widths.
package extreme

import (
	"math"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-extreme-rust/go/internal/fixture"
)

func TestGevLogLikelihoodReplay(t *testing.T) {
	replayLikelihood[float64](t)
	replayLikelihood[float32](t)
}

func replayLikelihood[T Float](t *testing.T) {
	t.Helper()
	for i, f := range []func([]T, T, T, T) (T, error){GevLogLikelihood[T], GpdLogLikelihood[T]} {
		r := replayData3[T, T](t, []string{"gev_log_likelihood", "gpd_log_likelihood"}[i], f)
		t.Logf("%+v", r)
		require(t, r.rows == []int{25, 21}[i] && r.errorRows == []int{6, 5}[i], r)
	}
}

func csv[T Float](s string) []T {
	if s == "" {
		return nil
	}
	out := []T{}
	for _, v := range strings.Split(s, ",") {
		out = append(out, T(num(v)))
	}
	return out
}

func derivativeCall[T Float](name string, d []T, p [3]T) ([]T, error) {
	switch name {
	case "gev_score":
		v, e := GevScore(d, p[0], p[1], p[2])
		return v[:], e
	case "gpd_score":
		v, e := GpdScore(d, p[0], p[1], p[2])
		return v[:], e
	case "gev_observed_information":
		v, e := GevObservedInformation(d, p[0], p[1], p[2])
		return append(append(v[0][:], v[1][:]...), v[2][:]...), e
	default:
		v, e := GpdObservedInformation(d, p[0], p[1], p[2])
		return append(v[0][:], v[1][:]...), e
	}
}

func TestGevObservedInformationReplay(t *testing.T) {
	replayInformation[float64](t)
	replayInformation[float32](t)
}

func replayInformation[T Float](t *testing.T) {
	t.Helper()
	table, e := fixture.Read("../tests/data/" + choose(is32[T](), "likelihood_info_f32.tsv", "likelihood_info.tsv"))
	require(t, e == nil, e)
	names := samples()
	counts, errs := [4]int{}, [4]int{}
	for _, r := range table.Rows {
		index := slices.Index([]string{"gev_score", "gev_observed_information", "gpd_score", "gpd_observed_information"}, r[0])
		require(t, index >= 0, r)
		counts[index]++
		d := []T{}
		for _, v := range names[r[1]] {
			d = append(d, T(v))
		}
		switch r[1] {
		case "unit":
			d = []T{1}
		case "nonfinite":
			d = []T{T(math.NaN())}
		}
		v, e := derivativeCall(r[0], d, [3]T{T(num(r[2])), T(num(r[3])), T(num(r[4]))})
		if r[5] != "-" {
			errs[index]++
			require(t, errorOK(r[5], e), r, e)
			continue
		}
		require(t, e == nil, r, e)
		o, scale, k, x := csv[float64](r[6]), csv[float64](r[7]), csv[float64](r[8]), csv[float64](r[9])
		require(t, len(v) == len(o), r)
		for i, y := range v {
			near(t, float64(y), o[i], k[i]*float64(epsilon[T]())*scale[i])
			near(t, float64(y), x[i], 1e-4*math.Max(1, scale[i]))
		}
	}
	require(t, counts == [4]int{49, 49, 42, 42} && errs == [4]int{8, 8, 9, 9}, counts, errs)
	t.Logf("information float32=%v rows=%v errors=%v", is32[T](), counts, errs)
}

func TestGevRLargestLogLikelihoodReplay(t *testing.T) {
	replayBlocks[float64](t)
	replayBlocks[float32](t)
}

func replayBlocks[T Float](t *testing.T) {
	t.Helper()
	table, e := fixture.Read("../tests/data/" + choose(is32[T](), "rlargest_pp_f32.tsv", "rlargest_pp.tsv"))
	require(t, e == nil, e)
	counts, errs := [2]int{}, [2]int{}
	for _, r := range table.Rows {
		d := csv[T](r[1])
		p := [3]T{T(num(r[4])), T(num(r[5])), T(num(r[6]))}
		var y T
		var e error
		index := 0
		if r[0] == "gev_r_largest_log_likelihood" {
			y, e = GevRLargestLogLikelihood(d, int(num(r[2])), p[0], p[1], p[2])
		} else {
			index = 1
			y, e = PointProcessLogLikelihood(d, T(num(r[2])), T(num(r[3])), p[0], p[1], p[2])
		}
		counts[index]++
		if r[7] != "-" {
			errs[index]++
			require(t, errorOK(r[7], e), r, e)
			continue
		}
		require(t, e == nil, r, e)
		bound := num(r[10]) * float64(epsilon[T]()) * num(r[9])
		near(t, float64(y), num(r[8]), bound)
		near(t, float64(y), num(r[11]), bound+1e-9*num(r[9]))
	}
	require(t, counts == [2]int{39, 30} && errs == [2]int{9, 10}, counts, errs)
	t.Logf("blocks float32=%v rows=%v errors=%v", is32[T](), counts, errs)
}

func TestGevLogLikelihoodProperties(t *testing.T) {
	data := []float64{0, 2, 0.25, 1, 3}
	for _, shape := range []float64{-0.25, -1e-12, 0, 1e-12, 0.5} {
		for _, gev := range []bool{true, false} {
			f, pdf := GpdLogLikelihood[float64], GpdLnPdf[float64]
			loc := 0.0
			if gev {
				f, pdf, loc = GevLogLikelihood[float64], GevLnPdf[float64], 0.5
			}
			got, e := f(data, loc, 2, shape)
			require(t, e == nil, e)
			sum := 0.0
			for _, x := range data {
				sum += must(t, pdf, x, loc, 2, shape)
			}
			near(t, got, sum, 1e-13*math.Abs(sum))
			reversed := slices.Clone(data)
			slices.Reverse(reversed)
			back, e := f(reversed, loc, 2, shape)
			require(t, e == nil, e)
			near(t, back, got, 1e-13*math.Abs(got))
			if math.Abs(shape) < 1e-11 {
				zero, e := f(data, loc, 2, 0)
				require(t, e == nil, e)
				near(t, got, zero, 1e-10*math.Abs(zero))
			}
		}
	}
}

func TestGpdLogLikelihoodBoundaries(t *testing.T) {
	for _, f := range []func([]float64, float64, float64, float64) (float64, error){GevLogLikelihood[float64], GpdLogLikelihood[float64]} {
		for _, data := range [][]float64{nil, {math.NaN()}, {math.Inf(1)}} {
			_, e := f(data, math.NaN(), 0, math.NaN())
			require(t, errorOK("InvalidInput:data", e), e)
		}
		for _, x := range []float64{1, 2} {
			_, e := f([]float64{x}, 0, 1, -1)
			require(t, errorOK("NoValue", e), e)
		}
	}
	for _, x := range []float64{-2, -1} {
		_, e := GevLogLikelihood([]float64{x}, 0, 1, 1)
		require(t, errorOK("NoValue", e), e)
	}
	_, e := GpdLogLikelihood([]float64{-0.5}, 0, 1, 0)
	require(t, errorOK("NoValue", e), e)
	v, e := GpdLogLikelihood([]float64{0}, 0, 1, 0.5)
	require(t, e == nil && v == 0, v, e)
}

func TestGevRLargestLogLikelihoodProperties(t *testing.T) {
	data := []float64{0.4, 1.7, -0.2, 0.9, 2.2}
	for _, shape := range []float64{-0.5, -1e-12, 0, 0.1, 0.5} {
		a, e := GevRLargestLogLikelihood(data, 1, 0.3, 1.1, shape)
		require(t, e == nil, e)
		b, e := GevLogLikelihood(data, 0.3, 1.1, shape)
		require(t, e == nil, e)
		require(t, math.Float64bits(a) == math.Float64bits(b), a, b)
	}
	block := []float64{2, 1.2, 0.5}
	expected := 0.0
	for _, x := range block {
		l := math.Log1p(0.1*((x-0.3)/1.1)) / 0.1
		expected += must(t, GevLnPdf[float64], x, 0.3, 1.1, 0.1) + math.Exp(-l)
	}
	expected -= math.Exp(-math.Log1p(0.1*((0.5-0.3)/1.1)) / 0.1)
	got, e := GevRLargestLogLikelihood(block, 3, 0.3, 1.1, 0.1)
	require(t, e == nil, e)
	near(t, got, expected, 1e-12)
	for _, shape := range []float64{-0.5, 0, 0.3} {
		a, e := PointProcessLogLikelihood([]float64{1.5, 2, 1.1, 1.8}, 1, 3, 0.5, 1.2, shape)
		require(t, e == nil, e)
		b, e := PointProcessLogLikelihood([]float64{9.5, 10, 9.1, 9.8}, 9, 3, 8.5, 1.2, shape)
		require(t, e == nil, e)
		near(t, a, b, 1e-12*math.Max(1, math.Abs(a)))
	}
}

func TestGevRLargestLogLikelihoodBoundaries(t *testing.T) {
	for _, tc := range []struct {
		data []float64
		r    int
		name string
	}{{[]float64{1}, 0, "r"}, {[]float64{1}, -1, "r"}, {nil, 1, "r"}, {[]float64{2, 1, 0}, 2, "r"}, {[]float64{0, 1}, 2, "data"}} {
		_, e := GevRLargestLogLikelihood(tc.data, tc.r, 0, 1, 0)
		require(t, errorOK("InvalidInput:"+tc.name, e), e)
	}
	_, e := PointProcessLogLikelihood([]float64{0.5}, 0.5, 1, 0, 1, 0)
	require(t, errorOK("InvalidInput:data", e), e)
	_, e = PointProcessLogLikelihood([]float64{1}, 0.5, 0, 0, 1, 0)
	require(t, errorOK("InvalidInput:blocks", e), e)
	v, e := PointProcessLogLikelihood([]float64{}, 0, 2, 0, 1, 0)
	require(t, e == nil && v == -2, v, e)
}

func TestGevScoreAndGpdObservedInformationSymmetry(t *testing.T) {
	for _, gev := range []bool{true, false} {
		prefix := choose(gev, "gev_", "gpd_")
		d := []float64{0.2, 0.7, 1.4, 2}
		for _, shape := range []float64{-0.2, -1e-12, 0, 1e-12, 0.3} {
			p := [3]float64{0, 2, shape}
			score, e := derivativeCall(prefix+"score", d, p)
			require(t, e == nil, e)
			info, e := derivativeCall(prefix+"observed_information", d, p)
			require(t, e == nil, e)
			n := len(score)
			for i := 0; i < n; i++ {
				for j := 0; j < n; j++ {
					require(t, math.Float64bits(info[i*n+j]) == math.Float64bits(info[j*n+i]), info)
				}
			}
			// Route P uses central differences of likelihood and score, independently of the analytic Hessian.
			for i := 0; i < n; i++ {
				coord := i + choose(gev, 0, 1)
				plus, minus := p, p
				h := 1e-5
				plus[coord] += h
				minus[coord] -= h
				f := choose(gev, GevLogLikelihood[float64], GpdLogLikelihood[float64])
				a, e := f(d, plus[0], plus[1], plus[2])
				require(t, e == nil, e)
				b, e := f(d, minus[0], minus[1], minus[2])
				require(t, e == nil, e)
				near(t, score[i], (a-b)/(2*h), 1e-7)
				sa, e := derivativeCall(prefix+"score", d, plus)
				require(t, e == nil, e)
				sb, e := derivativeCall(prefix+"score", d, minus)
				require(t, e == nil, e)
				for j := 0; j < n; j++ {
					near(t, info[j*n+i], -(sa[j]-sb[j])/(2*h), 1e-7)
				}
			}
		}
	}
}

func TestGevScoreFittedReferences(t *testing.T) {
	// The generated fit references supply parameters until the Go MLE functions exist.
	fitted := map[string][3]float64{}
	for _, r := range load[float64]() {
		if !strings.HasSuffix(r[0], "_fit_mle") || r[7] != "-" {
			continue
		}
		sample, field, _ := strings.Cut(r[1], "/")
		p := fitted[sample]
		index := slices.Index([]string{"loc", "scale", "shape"}, field)
		require(t, index >= 0, r)
		p[index] = num(r[8])
		fitted[sample] = p
	}
	require(t, len(fitted) == 8, len(fitted))
	for name, p := range fitted {
		prefix := choose(strings.HasPrefix(name, "gev"), "gev_", "gpd_")
		score, e := derivativeCall(prefix+"score", samples()[name], p)
		require(t, e == nil, name, e)
		for _, s := range score {
			require(t, math.Abs(s) < 1e-6, name, score)
		}
		info, e := derivativeCall(prefix+"observed_information", samples()[name], p)
		require(t, e == nil, name, e)
		n := len(score)
		for i := 0; i < n; i++ {
			for j := 0; j < n; j++ {
				require(t, math.Float64bits(info[i*n+j]) == math.Float64bits(info[j*n+i]), name, info)
			}
		}
	}
}
