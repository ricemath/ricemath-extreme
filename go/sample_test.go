// Sample tests replay the oracle and check affine and reflection identities.
package extreme

import (
	"math"
	"testing"
)

func TestSampleLMomentsReplay(t *testing.T) {
	sampleReplay[float64](t)
	sampleReplay[float32](t)
}

func sampleReplay[T Float](t *testing.T) {
	t.Helper()
	r := replayData[T, LMoments[T]](t, "sample_l_moments", SampleLMoments[T])
	t.Logf("sample_l_moments f32=%v: %+v", is32[T](), r)
	require(t, r.rows == 52 && r.errorRows == 16, r)
	require(t, len(read("samples.tsv", 3).Rows) == 698)
}

func TestSampleLMomentsProperties(t *testing.T) {
	data := []float64{0.5, 1.25, 2, 2.5, 4, 7.5, 12}
	m, e := SampleLMoments(data)
	moved, reflected := make([]float64, len(data)), make([]float64, len(data))
	for i, v := range data {
		moved[i], reflected[len(data)-1-i] = 10+4*v, -v
	}
	mm, em := SampleLMoments(moved)
	r, er := SampleLMoments(reflected)
	require(t, firstError(e, em, er) == nil && abs(mm.L1-(10+4*m.L1)) <= 1e-13*mm.L1 && abs(mm.L2-4*m.L2) <= 1e-13*mm.L2 && abs(mm.T3-m.T3) <= 1e-13 && abs(r.T3+m.T3) <= 1e-13 && abs(r.L2-m.L2) <= 1e-13*m.L2, m, mm, r)
	sums := [3]float64{}
	for i := range 7 {
		w := pwmWeights(float64(i), 7.0)
		for j := range sums {
			sums[j] += w[j]
		}
	}
	require(t, abs(sums[0]-1) <= 4*epsilon[float64]() && abs(sums[1]) <= 4*epsilon[float64]() && abs(sums[2]) <= 4*epsilon[float64](), sums)
	for _, d := range [][]float64{{1, 2}, {3, 2, 1}, {1, 2, math.NaN()}} {
		_, err := SampleLMoments(d)
		require(t, errorOK("InvalidInput:data", err), d, err)
	}
	_, err := SampleLMoments([]float32{2, 2, 2})
	require(t, errorOK("NoValue", err), err)
	s, err := SampleLMoments([]float32{-1, 0, 1})
	require(t, err == nil && abs(s.L1) <= epsilon[float32]() && abs(s.T3) <= epsilon[float32]() && abs(s.L2-2.0/3) <= 2*epsilon[float32](), s, err)
}
