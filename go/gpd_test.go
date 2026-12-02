// GPD tests replay independent references and check distribution identities.
package extreme

import (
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
