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
