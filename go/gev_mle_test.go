// GEV maximum likelihood: fixture routes O/X and typed errors.
package extreme

import (
	"math"
	"testing"
)

func TestGevFitMleMeanExcessGpdMeanExcessRunsClusterCountIntervalsExtremalIndexHillEstimatorMomentEstimatorPickandsEstimatorReplay(t *testing.T) {
	replayGevMle[float64](t)
	replayGevMle[float32](t)
	replayExcess[float64](t)
	replayExcess[float32](t)
	replayIndices[float64](t)
	replayIndices[float32](t)
}

func replayGevMle[T Float](t *testing.T) {
	t.Helper()
	r := replayData[T, Params[T]](t, "gev_fit_mle", GevFitMle[T])
	t.Logf("gev_fit_mle: %+v", r)
	require(t, r.rows == 24 && r.errorRows == 9 && len(read("samples.tsv", 3).Rows) == 698, r)
	for _, data := range [][]T{nil, {1, 2}, {1, T(math.NaN()), 3}, {1, 2, T(math.Inf(1))}} {
		_, e := GevFitMle(data)
		require(t, errorOK("InvalidInput:data", e), data, e)
	}
	_, e := GevFitMle([]T{2, 2, 2, 2})
	require(t, errorOK("NoValue", e), e)
}
