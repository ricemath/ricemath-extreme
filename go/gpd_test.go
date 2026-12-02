// GPD tests replay independent references and check distribution identities.
package extreme

import (
	"math"
	"testing"
)

func TestGpdCdfReplay(t *testing.T) { replayGpd[float64](t); replayGpd[float32](t) }
func replayGpd[T Float](t *testing.T) {
	t.Helper()
	total := 0
	counts := choose(is32[T](), [5][2]int{{435, 14}, {467, 132}, {467, 14}, {435, 14}, {484, 79}}, [5][2]int{{452, 14}, {467, 128}, {467, 14}, {452, 14}, {484, 37}})
	for i, f := range []func(T, T, T, T) (T, error){GpdPdf[T], GpdLnPdf[T], GpdCdf[T], GpdSf[T], GpdQuantile[T]} {
		name := []string{"gpd_pdf", "gpd_ln_pdf", "gpd_cdf", "gpd_sf", "gpd_quantile"}[i]
		r := replay4[T, T](t, name, f)
		t.Logf("%s: %+v", name, r)
		require(t, [2]int{r.rows, r.errorRows} == counts[i], name, r)
		total += r.rows
	}
	require(t, total == choose(is32[T](), 2288, 2322), total)
}

func TestGpdCdfProperties(t *testing.T) {
	for _, k := range []float64{-2, -1.5, -0.5, -0.3, -1e-9, -1e-12, 0, 1e-12, 1e-9, 0.3, 0.5, 2} {
		previous := 0.0
		for _, z := range []float64{-1, 0, 0.01, 0.2, 1, 3, 10} {
			c := must(t, GpdCdf[float64], z, 0, 1, k)
			near(t, c+must(t, GpdSf[float64], z, 0, 1, k), 1, 4*0x1p-52)
			require(t, c >= previous, c, previous)
			previous = c
			if z >= 0 && k*z > -1 {
				near(t, must(t, GpdQuantile[float64], c, 0, 1, k), z, 1e-9*(1+z))
				l := must(t, GpdLnPdf[float64], z, 0, 1, k)
				near(t, must(t, GpdPdf[float64], z, 0, 1, k), math.Exp(l), 1e-14)
			} else {
				_, e := GpdLnPdf(z, 0, 1, k)
				require(t, errorOK("NoValue", e), e)
			}
		}
		for i, loc := range []float64{0, 10, 20} {
			scale := []float64{1, 2.5, 4}[i]
			near(t, must(t, GpdPdf[float64], loc, loc, scale, k), 1/scale, 4*0x1p-52/scale)
		}
		d32, e := GpdPdf(float32(10), 10, 2.5, float32(k))
		require(t, e == nil, e)
		near(t, float64(d32), 0.4, 4*0x1p-23)
		near(t, must(t, GpdQuantile[float64], 0, 4, 2, k), 4, 0)
		q, e := GpdQuantile(1.0, 4, 2, k)
		require(t, (k < 0 && e == nil && q == 4-2/k) || (k >= 0 && errorOK("NoValue", e)), q, e)
	}
	for _, z := range []float64{0, 0.1, 1, 5} {
		want := -math.Expm1(-z)
		near(t, must(t, GpdSf[float64], z, 0, 2, 0), math.Exp(-z/2), 4*0x1p-52)
		for _, k := range []float64{-1e-12, 0, 1e-12} {
			near(t, must(t, GpdCdf[float64], z, 0, 1, k), want, 1e-11)
		}
	}
}

func TestGpdLnPdfErrors(t *testing.T) {
	for _, f := range []func(float64, float64, float64, float64) (float64, error){GpdPdf[float64], GpdLnPdf[float64], GpdCdf[float64], GpdSf[float64], GpdQuantile[float64]} {
		for i, name := range []string{"x", "loc", "scale", "shape"} {
			a := [4]float64{0.5, 0, 1, 0}
			for j := i; j < 4; j++ {
				a[j] = math.NaN()
			}
			_, e := f(a[0], a[1], a[2], a[3])
			require(t, errorOK("InvalidInput:"+name, e) || (i == 0 && errorOK("InvalidInput:p", e)), e)
		}
		_, e := f(math.MaxFloat64, -math.MaxFloat64, 1, 0)
		require(t, errorOK("NoValue", e) || errorOK("InvalidInput:p", e), e)
	}
}
