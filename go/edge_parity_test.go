package extreme

import (
	"errors"
	"math"
	"testing"
	"time"
)

// edgeCall is one of the 20 extended functions with its float arguments in a slice.
type edgeCall[T Float] struct {
	name string
	args []T
	call func(data, a []T) error
}

func edgeCov[T Float]() [3][3]T {
	return [3][3]T{{0.1, 0, 0}, {0, 0.2, 0}, {0, 0, 0.01}}
}

func edgeErr[V any](_ V, e error) error { return e }

func edgeCalls[T Float]() []edgeCall[T] {
	return []edgeCall[T]{
		{"gev_l_kurtosis", []T{0.1}, func(_, a []T) error { return edgeErr(GevLKurtosis(a[0])) }},
		{"gpd_l_kurtosis", []T{0.1}, func(_, a []T) error { return edgeErr(GpdLKurtosis(a[0])) }},
		{"gev_score", []T{0, 1, 0.1}, func(d, a []T) error { return edgeErr(GevScore(d, a[0], a[1], a[2])) }},
		{"gev_observed_information", []T{0, 1, 0.1}, func(d, a []T) error {
			return edgeErr(GevObservedInformation(d, a[0], a[1], a[2]))
		}},
		{"gpd_score", []T{1, 1, 0.1}, func(d, a []T) error { return edgeErr(GpdScore(d, a[0], a[1], a[2])) }},
		{"gpd_observed_information", []T{1, 1, 0.1}, func(d, a []T) error {
			return edgeErr(GpdObservedInformation(d, a[0], a[1], a[2]))
		}},
		{"gev_return_period", []T{3, 0, 1, 0.1}, func(_, a []T) error {
			return edgeErr(GevReturnPeriod(a[0], a[1], a[2], a[3]))
		}},
		{"gpd_return_period", []T{3, 0.1, 1, 1, 0.1}, func(_, a []T) error {
			return edgeErr(GpdReturnPeriod(a[0], a[1], a[2], a[3], a[4]))
		}},
		{"gev_return_level_interval", []T{10, 0, 1, 0.1, 1.96}, func(_, a []T) error {
			return edgeErr(GevReturnLevelInterval(a[0], a[1], a[2], a[3], edgeCov[T](), a[4]))
		}},
		{"gpd_return_level_interval", []T{10, 0.1, 1, 1, 0.1, 1.96}, func(_, a []T) error {
			return edgeErr(GpdReturnLevelInterval(a[0], a[1], a[2], a[3], a[4], edgeCov[T](), a[5]))
		}},
		{"gpd_profile_log_likelihood", []T{1, 0.1}, func(d, a []T) error {
			return edgeErr(GpdProfileLogLikelihood(d, a[0], a[1]))
		}},
		{"gpd_shape_profile_interval", []T{1, 3.84}, func(d, a []T) error {
			// Exponential quantiles over the threshold keep the fitted shape in range.
			e := make([]T, 20)
			for i := range e {
				e[i] = T(1 - math.Log(1-(float64(i)+0.5)/20))
			}
			return edgeErr(GpdShapeProfileInterval(edgeSample(e, d), a[0], a[1]))
		}},
		{"gev_r_largest_log_likelihood", []T{0, 1, 0.1}, func(d, a []T) error {
			// Each block of r values must be in descending order.
			r := edgeData[T]()
			for i, j := 0, len(r)-1; i < j; i, j = i+1, j-1 {
				r[i], r[j] = r[j], r[i]
			}
			return edgeErr(GevRLargestLogLikelihood(edgeSample(r, d), 2, a[0], a[1], a[2]))
		}},
		{"point_process_log_likelihood", []T{1, 2, 3, 1, 0.1}, func(d, a []T) error {
			return edgeErr(PointProcessLogLikelihood(d, a[0], a[1], a[2], a[3], a[4]))
		}},
		{"runs_cluster_count", []T{5}, func(d, a []T) error { return edgeErr(RunsClusterCount(d, a[0], 2)) }},
		{"runs_extremal_index", []T{5}, func(d, a []T) error { return edgeErr(RunsExtremalIndex(d, a[0], 2)) }},
		{"intervals_extremal_index", []T{5}, func(d, a []T) error {
			return edgeErr(IntervalsExtremalIndex(d, a[0]))
		}},
		{"hill_estimator", nil, func(d, _ []T) error { return edgeErr(HillEstimator(d, 5)) }},
		{"moment_estimator", nil, func(d, _ []T) error { return edgeErr(MomentEstimator(d, 5)) }},
		{"pickands_estimator", nil, func(d, _ []T) error { return edgeErr(PickandsEstimator(d, 4)) }},
	}
}

// edgeSample gives base with the edit of d: empty when d is empty, and the first value of d
// when that value is not finite, as the wasm and ctypes tests edit their samples.
func edgeSample[T Float](base, d []T) []T {
	if len(d) == 0 {
		return nil
	}
	v := float64(d[0])
	if math.IsNaN(v) || math.IsInf(v, 0) {
		base[0] = d[0]
	}
	return base
}

func edgeData[T Float]() []T {
	d := make([]T, 20)
	for i := range d {
		d[i] = T(1 + 0.37*float64(i+1) + 0.05*float64((i*7)%5))
	}
	return d
}

// noData reports the functions that take no data slice.
func noData(name string) bool {
	switch name {
	case "gev_l_kurtosis", "gpd_l_kurtosis", "gev_return_period", "gpd_return_period",
		"gev_return_level_interval", "gpd_return_level_interval":
		return true
	}
	return false
}

// The Rust invariant that capi/tests/replay_extended.rs proves for the C binding:
// NaN in any numeric argument or data value is an InvalidInput error.
func checkEdges[T Float](t *testing.T) {
	t.Helper()
	nan := T(math.NaN())
	calls := edgeCalls[T]()
	if len(calls) != 20 {
		t.Fatalf("%d functions, want 20", len(calls))
	}
	for _, c := range calls {
		if err := c.call(edgeData[T](), c.args); err != nil {
			t.Errorf("%s base call: %v", c.name, err)
		}
		for i := range c.args {
			a := append([]T(nil), c.args...)
			a[i] = nan
			if err := c.call(edgeData[T](), a); !errors.Is(err, ErrInvalidInput) {
				t.Errorf("%s NaN argument %d: %v, want invalid input", c.name, i, err)
			}
		}
		if noData(c.name) {
			continue
		}
		d := edgeData[T]()
		d[0] = nan
		if err := c.call(d, c.args); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("%s NaN data: %v, want invalid input", c.name, err)
		}
	}
}

// Given a NaN argument, when Go calls each extended function, then the error is invalid input as in Rust.
func TestEdgeArgumentsMatchRustErrorKind(t *testing.T) {
	start := time.Now()
	checkEdges[float64](t)
	checkEdges[float32](t)
	if el := time.Since(start); el > 5*time.Second {
		t.Fatalf("took %v", el)
	}
}
