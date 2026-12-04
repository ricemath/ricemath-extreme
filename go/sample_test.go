// Sample tests replay the oracle and check affine and reflection identities.
package extreme

import (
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
	require(t, len(read("samples.tsv", 3).Rows) == 1748)
}

func TestSampleLMomentsSymmetry(t *testing.T) {
	m, e := SampleLMoments([]float32{-1, 0, 1})
	require(t, e == nil && abs(m.L1) <= epsilon[float32]() && abs(m.T3) <= epsilon[float32]() && abs(m.L2-2.0/3) <= 2*epsilon[float32](), m, e)
}
