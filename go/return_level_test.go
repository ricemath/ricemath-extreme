// Return-level tests replay routes O and X and verify inverse identities.
package extreme

import (
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-extreme-rust/go/internal/fixture"
)

func TestGevReturnLevelGpdReturnLevelReplay(t *testing.T) {
	returnReplay[float64](t)
	returnReplay[float32](t)
}

func returnReplay[T Float](t *testing.T) {
	t.Helper()
	g := replay4[T, T](t, "gev_return_level", GevReturnLevel[T])
	p := replay5[T, T](t, "gpd_return_level", GpdReturnLevel[T])
	t.Logf("return levels f32=%v: GEV=%+v GPD=%+v", is32[T](), g, p)
	require(t, g.rows == 280 && g.errorRows == 7 && p.rows == 598 && p.errorRows == 208, g, p)
	for _, name := range []string{"return_period", "rl_delta"} {
		table, err := fixture.Read("../tests/data/" + name + choose(is32[T](), "_f32", "") + ".tsv")
		require(t, err == nil, err)
		counts, errs, xs := map[string]int{}, map[string]int{}, map[string]int{}
		for _, r := range table.Rows {
			y, e := runReturnRow[T](r, name == "return_period")
			counts[r[0]]++
			offset := choose(name == "return_period", 1, 0)
			if r[8+offset] != "-" {
				errs[r[0]]++
				require(t, errorOK(r[8+offset], e), r, e)
				continue
			}
			o, scale, k, x := num(r[9+offset]), num(r[11+offset]), num(r[12+offset]), num(r[13+offset])
			bound := k * float64(epsilon[T]()) * scale
			require(t, e == nil && math.Abs(float64(y)-o) <= bound, r, y, e, bound)
			if r[13+offset] != "-" {
				xs[r[0]]++
				require(t, math.Abs(float64(y)-x) <= bound+1e-6*scale, r, y, x)
			}
		}
		want := map[string][2]int{"gev_return_period": {36, 6}, "gpd_return_period": {40, 10}, "gev_return_level_interval": {43, 13}, "gpd_return_level_interval": {46, 16}}
		if name == "rl_delta" {
			want = map[string][2]int{"gev_return_level_gradient": {49, 9}, "gev_return_level_variance": {52, 12}, "gpd_return_level_gradient": {51, 11}, "gpd_return_level_variance": {54, 14}}
		}
		for f, n := range want {
			t.Logf("%s f32=%v: rows=%d errors=%d X=%d", f, is32[T](), counts[f], errs[f], xs[f])
			require(t, counts[f] == n[0] && errs[f] == n[1] && xs[f] == n[0]-n[1], f, counts, errs, xs)
		}
	}
}

func runReturnRow[T Float](r []string, period bool) (T, error) {
	a := [5]T{}
	for i := range a {
		a[i] = T(num(r[i+2]))
	}
	comp, _ := strconv.Atoi(r[1])
	c := [3][3]T{}
	for i, s := range strings.Split(r[choose(period, 8, 7)], ",") {
		c[i/3][i%3] = T(num(s))
	}
	switch r[0] {
	case "gev_return_period":
		return GevReturnPeriod(a[0], a[1], a[2], a[3])
	case "gpd_return_period":
		return GpdReturnPeriod(a[0], a[1], a[2], a[3], a[4])
	case "gev_return_level_interval":
		v, e := GevReturnLevelInterval(a[0], a[1], a[2], a[3], c, T(num(r[7])))
		return v[comp], e
	case "gpd_return_level_interval":
		v, e := GpdReturnLevelInterval(a[0], a[1], a[2], a[3], a[4], c, T(num(r[7])))
		return v[comp], e
	case "gev_return_level_gradient":
		v, e := GevReturnLevelGradient(a[0], a[1], a[2], a[3])
		return v[comp], e
	case "gpd_return_level_gradient":
		v, e := GpdReturnLevelGradient(a[0], a[1], a[2], a[3], a[4])
		return v[comp], e
	case "gev_return_level_variance":
		return GevReturnLevelVariance(a[0], a[1], a[2], a[3], c)
	case "gpd_return_level_variance":
		return GpdReturnLevelVariance(a[0], a[1], a[2], a[3], a[4], c)
	default:
		panic("unknown return fixture function")
	}
}
