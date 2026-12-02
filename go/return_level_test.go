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

func TestGevReturnLevelGpdReturnLevelProperties(t *testing.T) {
	for _, shape := range []float64{-0.3, 0, 0.4} {
		for _, period := range []float64{2, 4, 1024} {
			l, e := GevReturnLevel(period, 2, 1.5, shape)
			q, eq := GevQuantile(1-1/period, 2, 1.5, shape)
			require(t, firstError(e, eq) == nil && abs(l-q) <= 1e-14*abs(q), l, q, e, eq)
		}
		for i, f := range []func(float64) (float64, error){
			func(p float64) (float64, error) { return GevReturnLevel(p, 2, 1.5, shape) },
			func(p float64) (float64, error) { return GpdReturnLevel(p, 0.05, 2, 1.5, shape) },
		} {
			previous := math.Inf(-1)
			periods := choose(i == 0, []float64{1.5, 10, 100, 1e4}, []float64{20, 100, 1e4})
			for _, p := range periods {
				l, e := f(p)
				require(t, e == nil && l > previous, l, previous, e)
				previous = l
			}
		}
		l, e := GpdReturnLevel(20.0, 0.05, 2, 1.5, shape)
		require(t, e == nil && math.Float64bits(l) == math.Float64bits(2), l, e)
	}
	for _, p := range []float64{20, 100, 1e4} {
		for _, f := range []func(float64) (float64, error){
			func(s float64) (float64, error) { return GevReturnLevel(p, 2, 1.5, s) },
			func(s float64) (float64, error) { return GpdReturnLevel(p, 0.05, 2, 1.5, s) },
		} {
			zero, e := f(0)
			for _, s := range []float64{-1e-12, 1e-12} {
				near, en := f(s)
				require(t, firstError(e, en) == nil && abs(near-zero) <= 1e-11*abs(zero), zero, near, e, en)
			}
		}
	}
}

func TestGevReturnPeriodGpdReturnLevelIntervalProperties(t *testing.T) {
	returnInverse[float64](t)
	returnInverse[float32](t)
}

func returnInverse[T Float](t *testing.T) {
	t.Helper()
	cov := [3][3]T{{0.01, 0, 0}, {0, 0.02, 0}, {0, 0, 0.001}}
	for _, s := range []T{-0.1, -1e-12, 0, 0.1, 1} {
		for _, p := range []T{2, 10, 100, 1e4, 1e6} {
			for _, gpd := range []bool{false, true} {
				level, e := GevReturnLevel(p, 0, 1, s)
				if gpd {
					level, e = GpdReturnLevel(p, 1, 0, 1, s)
				}
				back, eb := GevReturnPeriod(level, 0, 1, s)
				if gpd {
					back, eb = GpdReturnPeriod(level, 1, 0, 1, s)
				}
				require(t, firstError(e, eb) == nil && abs(back-p) <= T(64*epsilon[T]())*p, p, s, level, back, e, eb)
				for _, c := range [][3][3]T{cov, {}} {
					bounds, ei := GevReturnLevelInterval(p, 0, 1, s, c, T(1.96))
					if gpd {
						bounds, ei = GpdReturnLevelInterval(p, 1, 0, 1, s, c, T(2.576))
					}
					require(t, ei == nil && abs(T((bounds[0]+bounds[1])*0.5)-level) <= T(4*epsilon[T]())*fmax(abs(level), 1), bounds, level, ei)
					if c == ([3][3]T{}) {
						require(t, bounds == [2]T{level, level}, bounds, level)
					}
				}
			}
		}
	}
	largest := T(choose(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
	_, e := GevReturnPeriod(largest, 0, 1, 0)
	_, ep := GpdReturnPeriod(largest, 1, 0, 1, 0)
	c := [3][3]T{{1, 0, 0}, {}, {}}
	_, ei := GevReturnLevelInterval(2, largest, 1, 0, c, largest)
	_, eg := GpdReturnLevelInterval(2, 1, largest, 1, 0, c, largest)
	for _, err := range []error{e, ep, ei, eg} {
		require(t, errorOK("NoValue", err), err)
	}
}

func TestGevReturnLevelGradientGpdReturnLevelVarianceProperties(t *testing.T) {
	for _, p := range []float64{2, 10, 1e4} {
		ly, l := math.Log(-math.Log1p(-1/p)), math.Log(p*0.5)
		g, e := GevReturnLevelGradient(p, 0, 1.5, 0)
		require(t, e == nil && abs(g[0]-1) < 1e-15 && abs(g[1]+ly) <= 1e-14*math.Max(abs(ly), 1) && abs(g[2]-1.5*ly*ly/2) <= 1e-14*abs(g[2]), g, e)
		g, e = GpdReturnLevelGradient(p, 0.5, 0, 1.5, 0)
		require(t, e == nil && abs(g[0]-3) < 1e-14 && abs(g[1]-l) <= 1e-14*math.Max(abs(l), 1) && abs(g[2]-1.5*l*l/2) <= 1e-14*math.Max(abs(g[2]), 1e-300), g, e)
	}
	c := [3][3]float64{{0.3, 0, 0}, {0, 0.2, 0}, {0, 0, 0.1}}
	for _, s := range []float64{-0.3, 0, 0.4} {
		for _, gpd := range []bool{false, true} {
			g, e := GevReturnLevelGradient(50, 1, 2, s)
			v, ev := GevReturnLevelVariance(50, 1, 2, s, c)
			if gpd {
				g, e = GpdReturnLevelGradient(50, 0.2, 1, 2, s)
				v, ev = GpdReturnLevelVariance(50, 0.2, 1, 2, s, c)
			}
			want := g[0]*g[0]*0.3 + g[1]*g[1]*0.2 + g[2]*g[2]*0.1
			require(t, firstError(e, ev) == nil && abs(v-want) <= 1e-14*want, g, v, want, e, ev)
		}
	}
}

func TestGevReturnLevelGpdReturnLevelInputOrder(t *testing.T) {
	nan := math.NaN()
	for i, name := range []string{"period", "loc", "scale", "shape"} {
		a := [4]float64{2, 0, 1, 0}
		for j := i; j < len(a); j++ {
			a[j] = nan
		}
		_, e := GevReturnLevel(a[0], a[1], a[2], a[3])
		require(t, errorOK("InvalidInput:"+name, e), name, e)
	}
	for i, name := range []string{"period", "rate", "threshold", "scale", "shape"} {
		a := [5]float64{10, 0.05, 0, 1, 0}
		for j := i; j < len(a); j++ {
			a[j] = nan
		}
		_, e := GpdReturnLevel(a[0], a[1], a[2], a[3], a[4])
		require(t, errorOK("InvalidInput:"+name, e), name, e)
	}
	_, e1 := GevReturnLevel(1.0, 0, 1, 0)
	_, e2 := GpdReturnLevel(10.0, 0.05, 2, 1.5, 0)
	_, e3 := GpdReturnLevel(10.0, 1.5, 2, 1.5, 0)
	l, e4 := GevReturnPeriod(-2.0, 0, 1, 1)
	_, e5 := GevReturnPeriod(2.0, 0, 1, -0.5)
	_, e6 := GpdReturnPeriod(-1.0, 0.5, 0, 1, 0)
	_, e7 := GevReturnPeriod(nan, nan, 0, 0)
	require(t, errorOK("InvalidInput:period", e1) && errorOK("NoValue", e2) && errorOK("InvalidInput:rate", e3) && l == 1 && e4 == nil && errorOK("NoValue", e5) && errorOK("InvalidInput:level", e6) && errorOK("InvalidInput:level", e7), e1, e2, e3, e4, e5, e6, e7)
}
