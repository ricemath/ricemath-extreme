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
	out := []T{}
	for _, v := range strings.FieldsFunc(s, func(r rune) bool { return r == ',' }) {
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

// Each custom fixture uses the shared scalar checker for route O; route X follows its Rust test.
func TestGevObservedInformationAndGevRLargestLogLikelihoodReplay(t *testing.T) {
	replayCustom[float64](t)
	replayCustom[float32](t)
}
func replayCustom[T Float](t *testing.T) {
	t.Helper()
	names := samples()
	for _, info := range []bool{true, false} {
		file := choose(info, "likelihood_info", "rlargest_pp") + choose(is32[T](), "_f32.tsv", ".tsv")
		table, err := fixture.Read("../tests/data/" + file)
		require(t, err == nil, err)
		counts, errs := make([]int, choose(info, 4, 2)), make([]int, choose(info, 4, 2))
		for _, r := range table.Rows {
			var v []T
			var e error
			index, offset := 0, 7
			if info {
				index = slices.Index([]string{"gev_score", "gev_observed_information", "gpd_score", "gpd_observed_information"}, r[0])
				require(t, index >= 0, r)
				d := []T{}
				for _, x := range names[r[1]] {
					d = append(d, T(x))
				}
				if r[1] == "unit" {
					d = []T{1}
				}
				if r[1] == "nonfinite" {
					d = []T{T(math.NaN())}
				}
				v, e = derivativeCall(r[0], d, [3]T{T(num(r[2])), T(num(r[3])), T(num(r[4]))})
				offset = 5
			} else {
				var y T
				d, p := csv[T](r[1]), csv[T](strings.Join(r[4:7], ","))
				if r[0] == "gev_r_largest_log_likelihood" {
					y, e = GevRLargestLogLikelihood(d, int(num(r[2])), p[0], p[1], p[2])
				} else {
					index = 1
					y, e = PointProcessLogLikelihood(d, T(num(r[2])), T(num(r[3])), p[0], p[1], p[2])
				}
				v = []T{y}
			}
			counts[index]++
			if r[offset] != "-" {
				errs[index]++
				require(t, errorOK(r[offset], e), r, e)
				continue
			}
			require(t, e == nil, r, e)
			o, scale, k, x := csv[float64](r[offset+1]), csv[float64](r[offset+2]), csv[float64](r[offset+3]), csv[float64](r[offset+4])
			require(t, len(v) == len(o), r)
			for i, y := range v {
				bound := k[i] * float64(epsilon[T]()) * scale[i]
				near(t, float64(y), o[i], bound)
				near(t, float64(y), x[i], choose(info, 1e-4*math.Max(1, scale[i]), bound+1e-9*scale[i]))
			}
		}
		require(t, slices.Equal(counts, choose(info, []int{49, 49, 42, 42}, []int{39, 30})), file, counts)
		require(t, slices.Equal(errs, choose(info, []int{8, 8, 9, 9}, []int{9, 10})), file, errs)
		t.Logf("%s rows=%v errors=%v", file, counts, errs)
	}
}
