package extreme

import (
	"errors"
	"math"
	"strings"
	"testing"
)

type distCase struct {
	name  string
	plain func(a, b, c, d float64) (float64, error)
	u     func(a, b, c, d Measured) (Result, error)
	prop  func(v, sd []float64, corr [][]float64) (Result, error)
	first float64
}

func distCases() []distCase {
	return []distCase{
		{"GevPdf", GevPdf[float64], GevPdfU, GevPdfPropagate, 1.3},
		{"GevLnPdf", GevLnPdf[float64], GevLnPdfU, GevLnPdfPropagate, 1.3},
		{"GevCdf", GevCdf[float64], GevCdfU, GevCdfPropagate, 1.3},
		{"GevSf", GevSf[float64], GevSfU, GevSfPropagate, 1.3},
		{"GevQuantile", GevQuantile[float64], GevQuantileU, GevQuantilePropagate, 0.6},
		{"GpdPdf", GpdPdf[float64], GpdPdfU, GpdPdfPropagate, 1.3},
		{"GpdLnPdf", GpdLnPdf[float64], GpdLnPdfU, GpdLnPdfPropagate, 1.3},
		{"GpdCdf", GpdCdf[float64], GpdCdfU, GpdCdfPropagate, 1.3},
		{"GpdSf", GpdSf[float64], GpdSfU, GpdSfPropagate, 1.3},
		{"GpdQuantile", GpdQuantile[float64], GpdQuantileU, GpdQuantilePropagate, 0.6},
	}
}

func measuredAll(v []float64, sd float64) []Measured {
	m := make([]Measured, len(v))
	for i := range v {
		m[i] = Measured{Value: v[i], StdDev: sd}
	}
	return m
}

// Scenario: Nominal result parity.
func TestDistNominalParity(t *testing.T) {
	for _, shape := range []float64{0.2, 0, -0.3} {
		for _, c := range distCases() {
			v := []float64{c.first, 0.1, 1.2, shape}
			want, err := c.plain(v[0], v[1], v[2], v[3])
			if err != nil {
				t.Fatalf("%s: %v", c.name, err)
			}
			in := measuredAll(v, 0.01)
			ru, err := c.u(in[0], in[1], in[2], in[3])
			if err != nil || math.Float64bits(ru.Value) != math.Float64bits(want) {
				t.Fatalf("%s U: %v %v want %v", c.name, ru, err, want)
			}
			rp, err := c.prop(v, []float64{0.01, 0.01, 0.01, 0.01}, nil)
			if err != nil || math.Float64bits(rp.Value) != math.Float64bits(want) {
				t.Fatalf("%s Propagate: %v %v", c.name, rp, err)
			}
			if rp.StdDev != ru.StdDev || len(rp.Gradient) != 4 {
				t.Fatalf("%s: forms disagree %v %v", c.name, rp.StdDev, ru.StdDev)
			}
		}
	}
}

// Scenario: Native derivative parity (central differences of the plain function).
func TestDistGradientMatchesDifferences(t *testing.T) {
	for _, shape := range []float64{0.2, 0.001, 0, -0.3} {
		for _, c := range distCases() {
			v := []float64{c.first, 0.1, 1.2, shape}
			rp, err := c.prop(v, []float64{0.01, 0.01, 0.01, 0.01}, nil)
			if err != nil {
				t.Fatalf("%s: %v", c.name, err)
			}
			for i := range v {
				h := 1e-6
				a, b := append([]float64(nil), v...), append([]float64(nil), v...)
				a[i] += h
				b[i] -= h
				fa, _ := c.plain(a[0], a[1], a[2], a[3])
				fb, _ := c.plain(b[0], b[1], b[2], b[3])
				fd := (fa - fb) / (2 * h)
				if math.Abs(fd-rp.Gradient[i]) > 1e-5*math.Max(1, math.Abs(fd)) {
					t.Errorf("%s shape %v input %d: gradient %v difference %v", c.name, shape, i, rp.Gradient[i], fd)
				}
			}
		}
	}
}

// Scenario: Native derivative parity, correlated and exact inputs.
func TestDistCorrelatedAndExact(t *testing.T) {
	v := []float64{1.3, 0.1, 1.2, 0.2}
	sd := []float64{0.01, 0.02, 0.03, 0.01}
	corr := [][]float64{{1, 0.5, 0, 0}, {0.5, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}}
	ind, err := GevCdfPropagate(v, sd, nil)
	if err != nil {
		t.Fatal(err)
	}
	cor, err := GevCdfPropagate(v, sd, corr)
	if err != nil {
		t.Fatal(err)
	}
	g := cor.Gradient
	want := StdDevOf(g, sd, corr)
	if cor.StdDev != want || cor.StdDev == ind.StdDev {
		t.Fatalf("correlated %v want %v independent %v", cor.StdDev, want, ind.StdDev)
	}
	ex, err := GevCdfPropagate(v, []float64{0, 0, 0, 0}, nil)
	if err != nil || ex.StdDev != 0 || len(ex.Gradient) != 4 {
		t.Fatalf("exact: %+v %v", ex, err)
	}
}

// Scenario: Rust diagnostic parity.
func TestDistDiagnostics(t *testing.T) {
	_, err := GevPdfU(Measured{1, 0.1}, Measured{0, 0}, Measured{-1, 0.1}, Measured{0.1, 0.1})
	var inv *InvalidInputError
	if !errors.As(err, &inv) || inv.Name != "scale" {
		t.Fatalf("scale: %v", err)
	}
	_, err = GevPdfU(Measured{1, -1}, Exact(0), Exact(1), Exact(0.1))
	var bad *BadStdDevError
	if err == nil || !errors.Is(err, ErrInvalidInput) || !errors.As(err, &bad) {
		t.Fatalf("std dev: %v", err)
	}
	r, err := GevCdfU(Measured{1, 0.01}, Exact(0), Measured{1, 0.5}, Exact(0.1))
	if err != nil || r.Warning == nil || r.Warning.Input != "scale" ||
		!strings.Contains(r.Warning.String(), "near_limit") || math.IsNaN(r.StdDev) {
		t.Fatalf("near limit: %+v %v", r, err)
	}
	if _, err = GevCdfPropagate([]float64{1, 0, 1, 0.1}, []float64{0.1, 0, 0, 0}, [][]float64{{1}}); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("correlation: %v", err)
	}
}

// Scenario: Rust seam parity.
func TestDistSeams(t *testing.T) {
	// GPD pdf at the lower end: the step 1/scale is a jump, so no standard deviation.
	r, err := GpdPdfU(Measured{0.001, 0.01}, Exact(0), Exact(1), Exact(0.1))
	var un *UnavailableError
	if !errors.As(err, &un) || !math.IsNaN(r.StdDev) {
		t.Fatalf("pdf jump: %+v %v", r, err)
	}
	// GPD cdf at the lower end is a corner: the result is available with a warning.
	r, err = GpdCdfU(Measured{0.001, 0.01}, Exact(0), Exact(1), Exact(0.1))
	if err != nil || r.Warning == nil || r.Warning.Input != "x" || math.IsNaN(r.StdDev) {
		t.Fatalf("cdf corner: %+v %v", r, err)
	}
	// GEV cdf at the upper edge (shape -0.5 means x = loc + 2 scale).
	r, err = GevCdfU(Measured{1.999, 0.01}, Exact(0), Exact(1), Exact(-0.5))
	if err != nil || r.Warning == nil {
		t.Fatalf("gev edge: %+v %v", r, err)
	}
	// A log density at an end is not bounded.
	if _, err = GpdLnPdfU(Measured{0.001, 0.01}, Exact(0), Exact(1), Exact(0.1)); !errors.As(err, &un) {
		t.Fatalf("ln pdf: %v", err)
	}
	// Quantile at p = 1 for GPD with xi > -1 has an infinite slope in p.
	if _, err = GpdQuantileU(Measured{1, 0.1}, Exact(0), Exact(1), Exact(0.1)); err == nil {
		t.Fatal("expected an error")
	}
	_, err = GpdQuantilePropagate([]float64{1, 0, 1, -1.5}, []float64{0, 0, 0, 0}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if _, err = GpdQuantilePropagate([]float64{1, 0, 1, -0.5}, []float64{0, 0, 0, 0}, nil); !errors.As(err, &un) {
		t.Fatalf("exact infinite slope: %v", err)
	}
}
