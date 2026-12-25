package extreme

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// momentRow is one reference row: the name, the inputs and the gradient.
type momentRow struct {
	name string
	in   []float64
	grad []float64
}

func momentRows(t *testing.T, names ...string) []momentRow {
	t.Helper()
	raw, err := os.ReadFile(referenceCopy)
	if err != nil {
		t.Fatal(err)
	}
	var rows []momentRow
	for _, line := range strings.Split(string(raw), "\n") {
		f := strings.Split(line, "\t")
		for _, n := range names {
			if f[0] != n {
				continue
			}
			var v []float64
			for _, s := range f[1:] {
				x, err := strconv.ParseFloat(s, 64)
				if err != nil {
					t.Fatalf("%s: %v", line, err)
				}
				v = append(v, x)
			}
			h := len(v) / 2
			rows = append(rows, momentRow{n, v[:h], v[h:]})
		}
	}
	return rows
}

func closeTo(got, want float64) bool {
	return math.Abs(got-want) <= 1e-9*math.Max(math.Abs(want), 1e-6)+1e-14
}

// single-output forms keyed by reference name.
type singleForm struct {
	plain func(v []float64) (float64, error)
	u     func(m []Measured) (Result, error)
	prop  func(v, sd []float64, c [][]float64) (Result, error)
}

func singleForms() map[string]singleForm {
	three := func(f func(a, b, c float64) (float64, error)) func([]float64) (float64, error) {
		return threeParams(f)
	}
	four := func(f func(a, b, c, d float64) (float64, error)) func([]float64) (float64, error) {
		return func(v []float64) (float64, error) { return f(v[0], v[1], v[2], v[3]) }
	}
	return map[string]singleForm{
		"gev_mean":          {three(GevMean[float64]), func(m []Measured) (Result, error) { return GevMeanU(m[0], m[1], m[2]) }, GevMeanPropagate},
		"gev_variance":      {three(GevVariance[float64]), func(m []Measured) (Result, error) { return GevVarianceU(m[0], m[1], m[2]) }, GevVariancePropagate},
		"gev_l_kurtosis":    {oneInput(GevLKurtosis[float64]), func(m []Measured) (Result, error) { return GevLKurtosisU(m[0]) }, GevLKurtosisPropagate},
		"gpd_l_kurtosis":    {oneInput(GpdLKurtosis[float64]), func(m []Measured) (Result, error) { return GpdLKurtosisU(m[0]) }, GpdLKurtosisPropagate},
		"gev_return_level":  {four(GevReturnLevel[float64]), func(m []Measured) (Result, error) { return GevReturnLevelU(m[0], m[1], m[2], m[3]) }, GevReturnLevelPropagate},
		"gev_return_period": {four(GevReturnPeriod[float64]), func(m []Measured) (Result, error) { return GevReturnPeriodU(m[0], m[1], m[2], m[3]) }, GevReturnPeriodPropagate},
	}
}

// Scenario: part-1 single-output forms against the reference table.
func TestMomentsReferenceSingle(t *testing.T) {
	sds := []float64{0.01, 0.02, 0.03, 0.005}
	for name, f := range singleForms() {
		rows := momentRows(t, name)
		if len(rows) == 0 {
			t.Fatalf("%s: no reference rows", name)
		}
		for _, r := range rows {
			n := len(r.in)
			ms := make([]Measured, n)
			for i := range ms {
				ms[i] = Measured{r.in[i], sds[i]}
			}
			want, perr := f.plain(r.in)
			if perr != nil {
				t.Fatalf("%s %v: plain %v", name, r.in, perr)
			}
			res, err := f.u(ms)
			if err != nil || res.Err != nil {
				t.Fatalf("%s %v: %v %v", name, r.in, err, res.Err)
			}
			if math.Float64bits(res.Value) != math.Float64bits(want) {
				t.Errorf("%s %v: value bits differ", name, r.in)
			}
			var s2 float64
			for i, w := range r.grad {
				if !closeTo(res.Gradient[i], w) {
					t.Errorf("%s %v: d%d got %v want %v", name, r.in, i, res.Gradient[i], w)
				}
				s2 += w * w * sds[i] * sds[i]
			}
			if res.Warning == nil && math.Abs(res.StdDev-math.Sqrt(s2)) > 1e-6*math.Sqrt(s2)+1e-14 {
				t.Errorf("%s %v: std_dev %v want %v", name, r.in, res.StdDev, math.Sqrt(s2))
			}
			// Propagate form: full gradient with all inputs exact except via sd.
			p, err := f.prop(r.in, sds[:n], nil)
			if err == nil && res.Warning == nil && p.Warning == nil {
				if math.Float64bits(p.Value) != math.Float64bits(want) || math.Abs(p.StdDev-res.StdDev) > 1e-12*(1+res.StdDev) {
					t.Errorf("%s %v: propagate differs from U", name, r.in)
				}
			}
		}
	}
}

// Scenario: three-output forms against the reference table.
func TestMomentsReferenceMulti(t *testing.T) {
	sds := []float64{0.01, 0.02, 0.03, 0.005}
	check := func(name string, in []float64, got Result, want []float64) {
		t.Helper()
		if got.Err != nil {
			t.Errorf("%s %v: %v", name, in, got.Err)
			return
		}
		for i, w := range want {
			if !closeTo(got.Gradient[i], w) {
				t.Errorf("%s %v: d%d got %v want %v", name, in, i, got.Gradient[i], w)
			}
		}
	}
	for _, r := range momentRows(t, "gev_l1", "gev_l2", "gev_l3") {
		m := []Measured{{r.in[0], sds[0]}, {r.in[1], sds[1]}, {r.in[2], sds[2]}}
		res, err := GevLMomentsU(m[0], m[1], m[2])
		if err != nil {
			t.Fatal(err)
		}
		plain, _ := GevLMoments(r.in[0], r.in[1], r.in[2])
		got := map[string]Result{"gev_l1": res.L1, "gev_l2": res.L2, "gev_l3": res.L3}[r.name]
		wantV := map[string]float64{"gev_l1": plain.L1, "gev_l2": plain.L2, "gev_l3": plain.T3}[r.name]
		_ = wantV
		check(r.name, r.in, got, r.grad)
		if math.Float64bits(res.L1.Value) != math.Float64bits(plain.L1) || math.Float64bits(res.L2.Value) != math.Float64bits(plain.L2) {
			t.Errorf("%v: L-moment value bits differ", r.in)
		}
		pr, err := GevLMomentsPropagate(r.in, sds[:3], nil)
		if err != nil {
			t.Fatal(err)
		}
		check(r.name+" propagate", r.in, map[string]Result{"gev_l1": pr.L1, "gev_l2": pr.L2, "gev_l3": pr.L3}[r.name], r.grad)
	}
	for k, name := range []string{"gev_return_level_gradient_0", "gev_return_level_gradient_1", "gev_return_level_gradient_2"} {
		for _, r := range momentRows(t, name) {
			m := []Measured{{r.in[0], sds[0]}, {r.in[1], sds[1]}, {r.in[2], sds[2]}, {r.in[3], sds[3]}}
			res, err := GevReturnLevelGradientU(m[0], m[1], m[2], m[3])
			if err != nil {
				t.Fatal(err)
			}
			plain, _ := GevReturnLevelGradient(r.in[0], r.in[1], r.in[2], r.in[3])
			got := []Result{res.First, res.Scale, res.Shape}[k]
			if math.Float64bits(got.Value) != math.Float64bits(plain[k]) {
				t.Errorf("%s %v: value bits differ", name, r.in)
			}
			check(name, r.in, got, r.grad)
			pr, err := GevReturnLevelGradientPropagate(r.in, sds[:4], nil)
			if err != nil {
				t.Fatal(err)
			}
			check(name+" propagate", r.in, []Result{pr.First, pr.Scale, pr.Shape}[k], r.grad)
		}
	}
}

// Scenario: correlated inputs use the full gradient and the matrix.
func TestMomentsCorrelated(t *testing.T) {
	rows := momentRows(t, "gev_return_level")
	r := rows[0]
	sd := []float64{0.1, 0.2, 0.3, 0.05}
	c := [][]float64{{1, 0.3, 0, 0}, {0.3, 1, -0.4, 0.2}, {0, -0.4, 1, 0.5}, {0, 0.2, 0.5, 1}}
	res, err := GevReturnLevelPropagate(r.in, sd, c)
	if err != nil || res.Err != nil {
		t.Fatal(err, res.Err)
	}
	if want := StdDevOf(r.grad, sd, c); res.Warning == nil && math.Abs(res.StdDev-want) > 1e-9*want {
		t.Errorf("std_dev %v want %v", res.StdDev, want)
	}
	if _, err := GevReturnLevelPropagate(r.in, sd, [][]float64{{1, 2, 0, 0}, {2, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}}); err == nil {
		t.Error("bad correlation accepted")
	}
}

// Scenario: near-limit and seam outputs keep the Rust rules.
func TestMomentsLimitsAndSeams(t *testing.T) {
	res, err := GevMeanU(Measured{0, 0}, Measured{1, 0}, Measured{0.9, 0.06})
	if err != nil || res.Warning == nil || res.Warning.Input != "shape" {
		t.Errorf("near_limit shape: %v %v", err, res.Warning)
	}
	if _, err := GevMeanU(Measured{0, 0.1}, Measured{1, 0.1}, Measured{1.5, 0}); err == nil {
		t.Error("shape >= 1 must keep the plain error")
	}
	if _, err := GevMeanU(Measured{0, 0}, Measured{1, 0}, Measured{0.1, -1}); err == nil {
		t.Error("negative std_dev accepted")
	}
	// The GEV return period at shape 0.1 sits at the lower end near level = loc - scale/shape.
	rp, _ := GevReturnPeriodU(Measured{-9.9, 0.05}, Measured{0, 0}, Measured{1, 0}, Measured{0.1, 0})
	if rp.Warning == nil && rp.Err == nil {
		t.Errorf("seam near the end gives no warning: %+v", rp)
	}
	// Order of evaluation of the exact-input slope: a plain error comes back unchanged.
	if _, err := GevReturnLevelU(Measured{0.5, 0.1}, Measured{0, 0}, Measured{1, 0}, Measured{0.1, 0}); err == nil {
		t.Error("period <= 1 must keep the plain error")
	}
}
