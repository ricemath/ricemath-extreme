package extreme

import (
	"errors"
	"math"
	"testing"
)

var testNames = []string{"a", "b", "c"}

// linear output f = 2a - 3b + 0.5c with range a > 0.
func linearOutput() Output {
	return Output{
		Plain: func(v []float64) (float64, error) {
			if v[0] < 0 {
				return math.NaN(), &InvalidInputError{Name: "a", Reason: "must be at least 0"}
			}
			return 2*v[0] - 3*v[1] + 0.5*v[2], nil
		},
		Eval: func(v []float64) Eval {
			return Eval{
				G:   []float64{2, -3, 0.5},
				Lim: [][2]float64{{0, math.Inf(1)}, NoLimit, NoLimit},
			}
		},
	}
}

func uClose(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(1, math.Abs(b)) }

func identity(n int) [][]float64 {
	r := make([][]float64, n)
	for i := range r {
		r[i] = make([]float64, n)
		r[i][i] = 1
	}
	return r
}

// Scenario: Independent inputs.
func TestUncertainIndependent(t *testing.T) {
	in := []Measured{{10, 0.1}, {2, 0.2}, {3, 0.4}}
	r1, err := Propagate(testNames, in, nil, []Output{linearOutput()})
	if err != nil {
		t.Fatal(err)
	}
	r2, err := Propagate(testNames, in, identity(3), []Output{linearOutput()})
	if err != nil {
		t.Fatal(err)
	}
	want := math.Sqrt(math.Pow(2*0.1, 2) + math.Pow(3*0.2, 2) + math.Pow(0.5*0.4, 2))
	for _, r := range []Result{r1[0], r2[0]} {
		if !uClose(r.StdDev, want) || r.Warning != nil {
			t.Fatalf("std %v want %v warning %v", r.StdDev, want, r.Warning)
		}
	}
	for i := range r1[0].Gradient {
		if r1[0].Gradient[i] != r2[0].Gradient[i] {
			t.Fatal("gradients differ")
		}
	}
}

// Scenario: Correlated and exact inputs.
func TestUncertainCorrelatedExact(t *testing.T) {
	in := []Measured{{10, 0.1}, {2, 0.2}, Exact(3)}
	corr := [][]float64{{1, -0.5, 0.3}, {-0.5, 1, 0.1}, {0.3, 0.1, 1}}
	r, err := Propagate(testNames, in, corr, []Output{linearOutput()})
	if err != nil {
		t.Fatal(err)
	}
	g := []float64{2, -3, 0.5}
	u := []float64{0.1, 0.2, 0}
	v := 0.0
	for i := range g {
		for j := range g {
			v += g[i] * g[j] * u[i] * u[j] * corr[i][j]
		}
	}
	if !uClose(r[0].StdDev, math.Sqrt(v)) {
		t.Fatalf("std %v want %v", r[0].StdDev, math.Sqrt(v))
	}
	ex := []Measured{Exact(1), Exact(2), Exact(3)}
	r, err = Propagate(testNames, ex, corr, []Output{linearOutput()})
	if err != nil || r[0].StdDev != 0 || r[0].Gradient[0] != 2 {
		t.Fatalf("all exact: %v %v", r, err)
	}
	bad := [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}}
	if _, err = Propagate(testNames, in, bad, []Output{linearOutput()}); err == nil {
		t.Fatal("bad correlation accepted")
	}
	var bc *BadCorrelationError
	if !errors.As(err, &bc) {
		t.Fatal("not a BadCorrelationError")
	}
}

// Scenario: Invalid standard deviations.
func TestUncertainInvalidStdDev(t *testing.T) {
	for _, sd := range []float64{-1, math.Inf(1), math.NaN()} {
		in := []Measured{{1, 0.1}, {2, sd}, {3, 0}}
		_, err := Propagate(testNames, in, nil, []Output{linearOutput()})
		var e *BadStdDevError
		if !errors.As(err, &e) || e.Input != "b" || !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("sd %v: %v", sd, err)
		}
		if _, err := NewMeasured(1, sd); !errors.As(err, &e) {
			t.Fatalf("NewMeasured sd %v: %v", sd, err)
		}
	}
	if m, err := NewMeasured(1, 0); err != nil || m != Exact(1) {
		t.Fatal("exact")
	}
}

// Scenario: Range boundaries.
func TestUncertainRange(t *testing.T) {
	in := []Measured{{0.1, 0.1}, {2, 0.2}, {3, 0.4}}
	r, err := Propagate(testNames, in, nil, []Output{linearOutput()})
	if err != nil || r[0].Err != nil || r[0].Warning == nil {
		t.Fatalf("warning missing: %v %v", r, err)
	}
	if r[0].Warning.String() != "near_limit: a" || r[0].Warning.Input != "a" {
		t.Fatal(r[0].Warning.String())
	}
	in[0].Value = -0.5
	_, err = Propagate(testNames, in, nil, []Output{linearOutput()})
	var ie *InvalidInputError
	if !errors.As(err, &ie) {
		t.Fatalf("plain error missing: %v", err)
	}
}

// seamOutput has a jump of size step at w = v[0]; side A has gradient ga, side B gb.
func seamOutput(w, step float64, ga, gb []float64) Output {
	return Output{
		Plain: func(v []float64) (float64, error) { return 1, nil },
		Eval: func(v []float64) Eval {
			return Eval{
				G:   ga,
				Lim: [][2]float64{NoLimit, NoLimit},
				Seams: []Seam{{
					Input: "a", W: w, WGrad: []float64{1, 0}, GA: ga, GB: gb,
					Step: step, Reason: "jump",
				}},
			}
		},
	}
}

// Scenario: Correlated corners.
func TestUncertainSeamSmallStep(t *testing.T) {
	names := []string{"a", "b"}
	in := []Measured{{0.1, 0.1}, Exact(5)}
	ga, gb := []float64{1, 1}, []float64{3, 2}
	r, err := Propagate(names, in, nil, []Output{seamOutput(0.1, 0.0005, ga, gb)})
	if err != nil || r[0].Err != nil {
		t.Fatal(err, r)
	}
	u := 0.3
	if !uClose(r[0].StdDev, u+0.0005) || r[0].Warning == nil || r[0].Warning.Kind != WarnNearLimit {
		t.Fatalf("%+v", r[0])
	}
	if !uClose(r[0].Gradient[0], 3*(u+0.0005)/u) || !uClose(r[0].Gradient[1], 2*(u+0.0005)/u) {
		t.Fatalf("gradient %v", r[0].Gradient)
	}
	// Both sides zero for the only varying input: u = 0, no division by zero.
	z := []float64{0, 0}
	r, err = Propagate(names, in, nil, []Output{seamOutput(0.1, 0, z, z)})
	if err != nil || r[0].StdDev != 0 || math.IsNaN(r[0].Gradient[0]) {
		t.Fatalf("%+v %v", r, err)
	}
	// Exact inputs only: seam is not near.
	r, err = Propagate(names, []Measured{Exact(0), Exact(1)}, nil, []Output{seamOutput(0, 1, ga, gb)})
	if err != nil || r[0].StdDev != 0 || r[0].Warning != nil {
		t.Fatalf("%+v %v", r, err)
	}
}

// Scenario: Jump availability.
func TestUncertainSeamJump(t *testing.T) {
	names := []string{"a", "b"}
	in := []Measured{{0.1, 0.1}, Exact(5)}
	ga, gb := []float64{1, 1}, []float64{3, 2}
	ok := Output{
		Plain: func(v []float64) (float64, error) { return 7, nil },
		Eval:  func(v []float64) Eval { return Eval{G: []float64{1, 0}, Lim: [][2]float64{NoLimit, NoLimit}} },
	}
	r, err := Propagate(names, in, nil, []Output{seamOutput(0.1, 0.5, ga, gb), ok})
	if err != nil {
		t.Fatal(err)
	}
	var ue *UnavailableError
	if !math.IsNaN(r[0].StdDev) || !errors.As(r[0].Err, &ue) || ue.Reason != "jump" {
		t.Fatalf("%+v", r[0])
	}
	if r[1].Err != nil || !uClose(r[1].StdDev, 0.1) {
		t.Fatalf("%+v", r[1])
	}
	r, err = Propagate(names, in, nil, []Output{seamOutput(0.1, 0.5, ga, gb)})
	if !errors.As(err, &ue) || !math.IsNaN(r[0].StdDev) {
		t.Fatalf("%v %+v", err, r)
	}
	// No gradient on side B.
	if _, err = Propagate(names, in, nil, []Output{seamOutput(0.1, 0, ga, nil)}); !errors.As(err, &ue) {
		t.Fatal(err)
	}
}
