// GEV maximum likelihood: fixture routes O/X, errors and independent properties.
package extreme

import (
	"errors"
	"math"
	"testing"
)

func TestGevFitMleReplay(t *testing.T) { replayGevMle[float64](t); replayGevMle[float32](t) }
func replayGevMle[T Float](t *testing.T) {
	t.Helper()
	r := replayData[T, Params[T]](t, "gev_fit_mle", GevFitMle[T])
	t.Logf("gev_fit_mle: %+v", r)
	require(t, r.rows == 24 && r.errorRows == 9, r)
	require(t, len(read("samples.tsv", 3).Rows) == 698, "sample count")
}

func TestGevFitMleInvalidAndConstantData(t *testing.T) {
	gevMleInvalid[float64](t)
	gevMleInvalid[float32](t)
}

func gevMleInvalid[T Float](t *testing.T) {
	t.Helper()
	for _, data := range [][]T{nil, {1, 2}, {1, T(math.NaN()), 3}, {1, 2, T(math.Inf(1))}} {
		_, e := GevFitMle(data)
		var bad *InvalidInputError
		require(t, errors.As(e, &bad) && bad.Name == "data", data, e)
	}
	_, e := GevFitMle([]T{2, 2, 2, 2})
	var bad *NoValueError
	require(t, errors.As(e, &bad), e)
}
