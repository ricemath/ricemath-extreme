package extreme

import (
	"math"
	"testing"
)

func bitsEq(a, b float64) bool { return math.Float64bits(a) == math.Float64bits(b) }

func gpdSingleForms() map[string]singleForm {
	three := threeParams
	four := func(f func(a, b, c, d float64) (float64, error)) func([]float64) (float64, error) {
		return func(v []float64) (float64, error) { return f(v[0], v[1], v[2], v[3]) }
	}
	five := fiveParams
	return map[string]singleForm{
		"gpd_mean":        {three(GpdMean[float64]), func(m []Measured) (Result, error) { return GpdMeanU(m[0], m[1], m[2]) }, GpdMeanPropagate},
		"gpd_variance":    {three(GpdVariance[float64]), func(m []Measured) (Result, error) { return GpdVarianceU(m[0], m[1], m[2]) }, GpdVariancePropagate},
		"gpd_mean_excess": {four(GpdMeanExcess[float64]), func(m []Measured) (Result, error) { return GpdMeanExcessU(m[0], m[1], m[2], m[3]) }, GpdMeanExcessPropagate},
		"gpd_return_level": {five(GpdReturnLevel[float64]), func(m []Measured) (Result, error) {
			return GpdReturnLevelU(m[0], m[1], m[2], m[3], m[4])
		}, GpdReturnLevelPropagate},
		"gpd_return_period": {five(GpdReturnPeriod[float64]), func(m []Measured) (Result, error) {
			return GpdReturnPeriodU(m[0], m[1], m[2], m[3], m[4])
		}, GpdReturnPeriodPropagate},
	}
}

// Scenario: single-output GPD forms against the reference table (value bits, gradient, std_dev).
func TestGpdReferenceSingle(t *testing.T) {
	sds := []float64{0.01, 0.02, 0.03, 0.005, 0.004}
	for name, f := range gpdSingleForms() {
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
			if !bitsEq(res.Value, want) {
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
			p, err := f.prop(r.in, sds[:n], nil)
			if err != nil || !bitsEq(p.Value, want) {
				t.Errorf("%s %v: propagate %v %v", name, r.in, err, p.Value)
			} else if res.Warning == nil && p.Warning == nil && math.Abs(p.StdDev-res.StdDev) > 1e-12*(1+res.StdDev) {
				t.Errorf("%s %v: propagate differs from U", name, r.in)
			}
		}
	}
}

// Scenario: L-moments and the return-level gradient of the GPD against the reference table.
func TestGpdReferenceMulti(t *testing.T) {
	sds := []float64{0.01, 0.02, 0.03, 0.005, 0.004}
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
	for _, r := range momentRows(t, "gpd_l1", "gpd_l2", "gpd_l3") {
		m := []Measured{{r.in[0], sds[0]}, {r.in[1], sds[1]}, {r.in[2], sds[2]}}
		res, err := GpdLMomentsU(m[0], m[1], m[2])
		if err != nil {
			t.Fatal(err)
		}
		plain, _ := GpdLMoments(r.in[0], r.in[1], r.in[2])
		if !bitsEq(res.L1.Value, plain.L1) || !bitsEq(res.L2.Value, plain.L2) {
			t.Errorf("%v: L-moment value bits differ", r.in)
		}
		check(r.name, r.in, map[string]Result{"gpd_l1": res.L1, "gpd_l2": res.L2, "gpd_l3": res.L3}[r.name], r.grad)
		pr, err := GpdLMomentsPropagate(r.in, sds[:3], nil)
		if err != nil {
			t.Fatal(err)
		}
		check(r.name+" propagate", r.in, map[string]Result{"gpd_l1": pr.L1, "gpd_l2": pr.L2, "gpd_l3": pr.L3}[r.name], r.grad)
	}
	for k, name := range []string{"gpd_return_level_gradient_0", "gpd_return_level_gradient_1", "gpd_return_level_gradient_2"} {
		for _, r := range momentRows(t, name) {
			m := make([]Measured, 5)
			for i := range m {
				m[i] = Measured{r.in[i], sds[i]}
			}
			res, err := GpdReturnLevelGradientU(m[0], m[1], m[2], m[3], m[4])
			if err != nil {
				t.Fatal(err)
			}
			plain, _ := GpdReturnLevelGradient(r.in[0], r.in[1], r.in[2], r.in[3], r.in[4])
			got := []Result{res.First, res.Scale, res.Shape}[k]
			if !bitsEq(got.Value, plain[k]) {
				t.Errorf("%s %v: value bits differ", name, r.in)
			}
			check(name, r.in, got, r.grad)
			pr, err := GpdReturnLevelGradientPropagate(r.in, sds, nil)
			if err != nil {
				t.Fatal(err)
			}
			check(name+" propagate", r.in, []Result{pr.First, pr.Scale, pr.Shape}[k], r.grad)
		}
	}
}

// Scenario: correlated inputs use the full gradient and the matrix.
func TestGpdCorrelated(t *testing.T) {
	r := momentRows(t, "gpd_return_level")[0]
	sd := []float64{0.1, 0.002, 0.3, 0.2, 0.05}
	c := [][]float64{
		{1, 0.3, 0, 0, 0},
		{0.3, 1, -0.4, 0.2, 0},
		{0, -0.4, 1, 0.5, 0},
		{0, 0.2, 0.5, 1, -0.3},
		{0, 0, 0, -0.3, 1},
	}
	res, err := GpdReturnLevelPropagate(r.in, sd, c)
	if err != nil || res.Err != nil {
		t.Fatal(err, res.Err)
	}
	if want := StdDevOf(r.grad, sd, c); res.Warning == nil && math.Abs(res.StdDev-want) > 1e-9*want {
		t.Errorf("std_dev %v want %v", res.StdDev, want)
	}
	re := momentRows(t, "gpd_mean_excess")[0]
	c4 := [][]float64{{1, 0.3, 0, 0}, {0.3, 1, -0.4, 0.2}, {0, -0.4, 1, 0.5}, {0, 0.2, 0.5, 1}}
	sd4 := []float64{0.1, 0.2, 0.3, 0.05}
	me, err := GpdMeanExcessPropagate(re.in, sd4, c4)
	if err != nil || me.Err != nil {
		t.Fatal(err, me.Err)
	}
	if want := StdDevOf(re.grad, sd4, c4); me.Warning == nil && math.Abs(me.StdDev-want) > 1e-9*want {
		t.Errorf("mean excess std_dev %v want %v", me.StdDev, want)
	}
	if _, err := GpdMeanPropagate([]float64{0, 1, 0.1}, []float64{1, 1, 1}, [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}}); err == nil {
		t.Error("bad correlation accepted")
	}
}

// Scenario: near-limit and plain-error rules of the Rust core.
func TestGpdLimits(t *testing.T) {
	res, err := GpdMeanU(Measured{0, 0}, Measured{1, 0}, Measured{0.9, 0.06})
	if err != nil || res.Warning == nil || res.Warning.Input != "shape" {
		t.Errorf("near_limit shape: %v %v", err, res.Warning)
	}
	if _, err := GpdMeanU(Measured{0, 0.1}, Measured{1, 0.1}, Measured{1.5, 0}); err == nil {
		t.Error("shape >= 1 must keep the plain error")
	}
	if _, err := GpdVarianceU(Measured{0, 0}, Measured{1, 0}, Measured{0.1, -1}); err == nil {
		t.Error("negative std_dev accepted")
	}
	v, err := GpdVarianceU(Measured{0, 0}, Measured{1, 0}, Measured{0.45, 0.04})
	if err != nil || v.Warning == nil {
		t.Errorf("variance near shape 1/2: %v %+v", err, v.Warning)
	}
	// A negative shape: the mean excess is near the upper end of the support.
	me, err := GpdMeanExcessU(Measured{9.98, 0.05}, Measured{0, 0}, Measured{1, 0}, Measured{-0.1, 0})
	if err == nil && me.Warning == nil && me.Err == nil {
		t.Errorf("no warning near the end: %+v", me)
	}
	if _, err := GpdReturnLevelU(Measured{0.5, 0.1}, Measured{1, 0}, Measured{0, 0}, Measured{1, 0}, Measured{0.1, 0}); err == nil {
		t.Error("period*rate <= 1 must keep the plain error")
	}
}
