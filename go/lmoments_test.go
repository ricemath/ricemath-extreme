// L-moment tests check reference values, mean agreement, shape rules and limits.
package extreme

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-extreme-rust/go/internal/fixture"
)

func TestGevLMomentsGpdLMomentsReplay(t *testing.T) {
	replayLMoments[float64](t)
	replayLMoments[float32](t)
}

func replayLMoments[T Float](t *testing.T) {
	t.Helper()
	for i, f := range []func(T, T, T) (LMoments[T], error){GevLMoments[T], GpdLMoments[T]} {
		name := []string{"gev_l_moments", "gpd_l_moments"}[i]
		r := replay3[T, LMoments[T]](t, name, f)
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
		require(t, r.rows == 344 && r.errorRows == 56, name, r)
	}
}

func TestGevLKurtosisGpdLKurtosisRouteOX(t *testing.T) {
	replayLKurtosis[float64](t)
	replayLKurtosis[float32](t)
}

func replayLKurtosis[T Float](t *testing.T) {
	t.Helper()
	path := "../tests/data/l_kurtosis" + choose(is32[T](), "_f32", "") + ".tsv"
	table, err := fixture.Read(path)
	if err != nil {
		t.Fatal(err)
	}
	values, errorRows := 0, 0
	// This generated table has no header; Read exposes its first row as Columns.
	for _, r := range append([][]string{table.Columns}, table.Rows...) {
		f := choose(r[0] == "gev_l_kurtosis", GevLKurtosis[T], GpdLKurtosis[T])
		y, e := f(T(num(r[1])))
		if r[2] != "-" {
			errorRows++
			require(t, errorOK(r[2], e), r, e)
			continue
		}
		values++
		o, scale, k, x := num(r[3]), num(r[4]), num(r[5]), num(r[6])
		bound := k * float64(epsilon[T]()) * scale
		require(t, e == nil && math.Abs(float64(y)-o) <= bound && math.Abs(float64(y)-x) <= bound, r, y, e)
	}
	t.Logf("L-kurtosis f32=%v: values=%d errors=%d", is32[T](), values, errorRows)
	require(t, values == 26 && errorRows == 8, values, errorRows)
}

func TestGevLMomentsGpdLMomentsMeanAndProduct(t *testing.T) {
	lMomentMeanAndProduct[float64](t)
	lMomentMeanAndProduct[float32](t)
}

func lMomentMeanAndProduct[T Float](t *testing.T) {
	t.Helper()
	for _, k := range []T{-1, -0.2, 0, 0.3, 0.9} {
		for _, p := range [][2]T{{0, 1}, {10, 2.5}} {
			for i, f := range []func(T, T, T) (LMoments[T], error){GevLMoments[T], GpdLMoments[T]} {
				m, err := f(p[0], p[1], k)
				mean, e := choose(i == 0, GevMean[T], GpdMean[T])(p[0], p[1], k)
				product := m.T3 * m.L2
				require(t, firstError(err, e) == nil && m.L1 == mean && m.L2 > 0 && abs(m.L3-product) <= epsilon[T]()*fmax(abs(product), m.L2), k, p, m, err, e)
			}
		}
	}
}

func TestGevLMomentsGpdLMomentsT3Rises(t *testing.T) {
	lMomentT3Rises[float64](t)
	lMomentT3Rises[float32](t)
}

func lMomentT3Rises[T Float](t *testing.T) {
	t.Helper()
	for _, f := range []func(T, T, T) (LMoments[T], error){GevLMoments[T], GpdLMoments[T]} {
		previous := T(math.Inf(-1))
		for _, shape := range []T{-2, -0.5, 0, 0.5, 0.9} {
			m, err := f(0, 1, shape)
			require(t, err == nil && m.T3 > previous, shape, m, err)
			previous = m.T3
		}
	}
}

func TestGevLMomentsGumbelLimit(t *testing.T) {
	m, err := GevLMoments(10.0, 2.5, 0.0)
	l2, t3 := 2.5*math.Ln2, 2*math.Log(3)/math.Ln2-3
	require(t, err == nil && math.Abs(m.L2-l2) <= 8*epsilon[float64]() && math.Abs(m.T3-t3) <= 8*epsilon[float64](), m, err)
	for _, k := range []float64{1e-12, -1e-12} {
		near, e := GevLMoments(10.0, 2.5, k)
		require(t, e == nil && math.Abs(near.L2-m.L2) <= 1e-11*(1+math.Abs(m.L2)) && math.Abs(near.T3-m.T3) <= 1e-11*(1+math.Abs(m.T3)), k, near, e)
	}
}

func TestGevLMomentsGpdLMomentsErrors(t *testing.T) {
	lMomentErrors[float64](t)
	lMomentErrors[float32](t)
}

func lMomentErrors[T Float](t *testing.T) {
	t.Helper()
	for _, f := range []func(T, T, T) (LMoments[T], error){GevLMoments[T], GpdLMoments[T]} {
		for _, c := range []struct {
			loc, scale, shape T
			want              string
		}{{0, 1, 1, "NoValue"}, {0, 0, 0.1, "InvalidInput:scale"}, {T(math.NaN()), 0, 1, "InvalidInput:loc"}, {0, 1, T(math.Inf(1)), "InvalidInput:shape"}} {
			_, e := f(c.loc, c.scale, c.shape)
			require(t, errorOK(c.want, e), c, e)
		}
	}
}

func TestGevLKurtosisGpdLKurtosisProperties(t *testing.T) {
	lKurtosisProperties[float64](t)
	lKurtosisProperties[float32](t)
}

func lKurtosisProperties[T Float](t *testing.T) {
	t.Helper()
	for i, f := range []func(T) (T, error){GevLKurtosis[T], GpdLKurtosis[T]} {
		zero, e := f(0)
		expected := T(choose(i == 0, 16-float64(10*math.Log2(3)), 1.0/6))
		require(t, e == nil && abs(zero-expected) <= choose(i == 0, T(32), T(2))*epsilon[T](), zero, expected, e)
		for _, shape := range []T{-0.9, -0.5, -0.1, 0, 0.1, 0.5, 0.9} {
			t4, err := f(shape)
			m, em := choose(i == 0, GevLMoments[T], GpdLMoments[T])(0, 1, shape)
			lower := (T(T(5*m.T3)*m.T3) - 1) / 4
			require(t, firstError(err, em) == nil && t4+T(16*epsilon[T]()) >= lower, shape, t4, lower, err, em)
		}
		near, en := f(T(1e-8))
		require(t, en == nil && abs(zero-near) <= T(1e-6), zero, near, en)
	}
}
