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

// edgeKinds holds the Rust error kind of each edit, as capi/tests/replay_extended.rs checks for C:
// per float argument the kinds for +Inf, -Inf, -1 and 0, then for the data the kinds of an
// infinite first value and of an empty slice. I is invalid input, V no value, C no convergence,
// and - is no error.
var edgeKinds = map[string][2]string{
	"gev_l_kurtosis":               {"II--", ""},
	"gpd_l_kurtosis":               {"II--", ""},
	"gev_score":                    {"II-- IIII IIV-", "II"},
	"gev_observed_information":     {"II-- IIII IIV-", "II"},
	"gpd_score":                    {"II-- IIII IIV-", "II"},
	"gpd_observed_information":     {"II-- IIII IIV-", "II"},
	"gev_return_period":            {"II-- II-- IIII IIV-", ""},
	"gpd_return_period":            {"IIII IIII II-- IIII IIV-", ""},
	"gev_return_level_interval":    {"IIII II-- IIII II-- IIII", ""},
	"gpd_return_level_interval":    {"IIII IIII II-- IIII II-- IIII", ""},
	"gpd_profile_log_likelihood":   {"II-- IIV-", "II"},
	"gpd_shape_profile_interval":   {"IICV IIII", "II"},
	"gev_r_largest_log_likelihood": {"II-- IIII IIV-", "II"},
	"point_process_log_likelihood": {"II-- IIII II-- IIII IIV-", "I-"},
	"runs_cluster_count":           {"II--", "II"},
	"runs_extremal_index":          {"II--", "II"},
	"intervals_extremal_index":     {"II--", "II"},
	"hill_estimator":               {"", "II"},
	"moment_estimator":             {"", "II"},
	"pickands_estimator":           {"", "II"},
}

func edgeKind(err error) byte {
	switch {
	case err == nil:
		return '-'
	case errors.Is(err, ErrInvalidInput):
		return 'I'
	case errors.Is(err, ErrNoValue):
		return 'V'
	case errors.Is(err, ErrNoConvergence):
		return 'C'
	}
	return '?'
}

func checkRangeEdges[T Float](t *testing.T) {
	t.Helper()
	for _, c := range edgeCalls[T]() {
		want, ok := edgeKinds[c.name]
		if !ok {
			t.Fatalf("%s has no kinds", c.name)
		}
		var got []byte
		for i := range c.args {
			if i > 0 {
				got = append(got, ' ')
			}
			for _, v := range []float64{math.Inf(1), math.Inf(-1), -1, 0} {
				a := append([]T(nil), c.args...)
				a[i] = T(v)
				got = append(got, edgeKind(c.call(edgeData[T](), a)))
			}
		}
		if string(got) != want[0] {
			t.Errorf("%s argument kinds %q, want %q", c.name, got, want[0])
		}
		got = got[:0]
		if !noData(c.name) {
			d := edgeData[T]()
			d[0] = T(math.Inf(1))
			got = append(got, edgeKind(c.call(d, c.args)), edgeKind(c.call([]T{}, c.args)))
		}
		if string(got) != want[1] {
			t.Errorf("%s data kinds %q, want %q", c.name, got, want[1])
		}
	}
}

// Given an infinite, -1 or 0 float argument, an infinite data value or empty data, when Go calls
// each extended function, then the error kind equals the Rust kind.
func TestInfiniteAndRangeEdgesMatchRustErrorKind(t *testing.T) {
	start := time.Now()
	checkRangeEdges[float64](t)
	checkRangeEdges[float32](t)
	if el := time.Since(start); el > 5*time.Second {
		t.Fatalf("took %v", el)
	}
}

// Given the GEV and GPD inputs of the Rust iteration-limit witness (tests/sverif/iteration_limit_witness.rs),
// when Go fits them, then each fit reports no convergence in both widths.
func TestMleIterationLimitIsNoConvergence(t *testing.T) {
	start := time.Now()
	gev := []float64{0.5, 0.5, 0.5, 100, 100}
	gpd := []float64{1, 2, 3, 4, 1000, 1e6}
	g32 := make([]float32, len(gev))
	for i, v := range gev {
		g32[i] = float32(v)
	}
	p32 := make([]float32, len(gpd))
	for i, v := range gpd {
		p32[i] = float32(v)
	}
	for name, err := range map[string]error{
		"gev f64": edgeErr(GevFitMle(gev)),
		"gpd f64": edgeErr(GpdFitMle(gpd, 0)),
		"gev f32": edgeErr(GevFitMle(g32)),
		"gpd f32": edgeErr(GpdFitMle(p32, 0)),
	} {
		if !errors.Is(err, ErrNoConvergence) {
			t.Errorf("%s: %v, want no convergence", name, err)
		}
	}
	if el := time.Since(start); el > 5*time.Second {
		t.Fatalf("took %v", el)
	}
}
