//go:build cgo

package extremecgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	extreme "github.com/ricemath/ricemath-extreme-rust/go"
	"github.com/ricemath/ricemath-extreme-rust/go/internal/fixture"
)

// pair holds the pure Go and cgo functions of one fixture function name, for both widths.
type pair struct{ go64, cgo64, go32, cgo32 any }

var table = map[string]pair{
	"sample_l_moments":   {extreme.SampleLMoments[float64], SampleLMoments, extreme.SampleLMoments[float32], SampleLMomentsF32},
	"gev_fit_pwm":        {extreme.GevFitPwm[float64], GevFitPwm, extreme.GevFitPwm[float32], GevFitPwmF32},
	"gpd_fit_pwm":        {extreme.GpdFitPwm[float64], GpdFitPwm, extreme.GpdFitPwm[float32], GpdFitPwmF32},
	"gev_fit_mle":        {extreme.GevFitMle[float64], GevFitMle, extreme.GevFitMle[float32], GevFitMleF32},
	"gpd_fit_mle":        {extreme.GpdFitMle[float64], GpdFitMle, extreme.GpdFitMle[float32], GpdFitMleF32},
	"gev_log_likelihood": {extreme.GevLogLikelihood[float64], GevLogLikelihood, extreme.GevLogLikelihood[float32], GevLogLikelihoodF32},
	"gpd_log_likelihood": {extreme.GpdLogLikelihood[float64], GpdLogLikelihood, extreme.GpdLogLikelihood[float32], GpdLogLikelihoodF32},
	"mean_excess":        {extreme.MeanExcess[float64], MeanExcess, extreme.MeanExcess[float32], MeanExcessF32},
	"gev_return_level":   {extreme.GevReturnLevel[float64], GevReturnLevel, extreme.GevReturnLevel[float32], GevReturnLevelF32},
	"gpd_return_level":   {extreme.GpdReturnLevel[float64], GpdReturnLevel, extreme.GpdReturnLevel[float32], GpdReturnLevelF32},
	"gpd_mean_excess":    {extreme.GpdMeanExcess[float64], GpdMeanExcess, extreme.GpdMeanExcess[float32], GpdMeanExcessF32},
	"gev_pdf":            {extreme.GevPdf[float64], GevPdf, extreme.GevPdf[float32], GevPdfF32},
	"gev_ln_pdf":         {extreme.GevLnPdf[float64], GevLnPdf, extreme.GevLnPdf[float32], GevLnPdfF32},
	"gev_cdf":            {extreme.GevCdf[float64], GevCdf, extreme.GevCdf[float32], GevCdfF32},
	"gev_sf":             {extreme.GevSf[float64], GevSf, extreme.GevSf[float32], GevSfF32},
	"gev_quantile":       {extreme.GevQuantile[float64], GevQuantile, extreme.GevQuantile[float32], GevQuantileF32},
	"gpd_pdf":            {extreme.GpdPdf[float64], GpdPdf, extreme.GpdPdf[float32], GpdPdfF32},
	"gpd_ln_pdf":         {extreme.GpdLnPdf[float64], GpdLnPdf, extreme.GpdLnPdf[float32], GpdLnPdfF32},
	"gpd_cdf":            {extreme.GpdCdf[float64], GpdCdf, extreme.GpdCdf[float32], GpdCdfF32},
	"gpd_sf":             {extreme.GpdSf[float64], GpdSf, extreme.GpdSf[float32], GpdSfF32},
	"gpd_quantile":       {extreme.GpdQuantile[float64], GpdQuantile, extreme.GpdQuantile[float32], GpdQuantileF32},
	"gev_mean":           {extreme.GevMean[float64], GevMean, extreme.GevMean[float32], GevMeanF32},
	"gev_variance":       {extreme.GevVariance[float64], GevVariance, extreme.GevVariance[float32], GevVarianceF32},
	"gpd_mean":           {extreme.GpdMean[float64], GpdMean, extreme.GpdMean[float32], GpdMeanF32},
	"gpd_variance":       {extreme.GpdVariance[float64], GpdVariance, extreme.GpdVariance[float32], GpdVarianceF32},
	"gev_l_moments":      {extreme.GevLMoments[float64], GevLMoments, extreme.GevLMoments[float32], GevLMomentsF32},
	"gpd_l_moments":      {extreme.GpdLMoments[float64], GpdLMoments, extreme.GpdLMoments[float32], GpdLMomentsF32},
}

func num(s string) float64 {
	v, ok, err := fixture.Float(s)
	if err != nil { // a field that is not a number reads as NaN
		return math.NaN()
	}
	if !ok {
		return math.NaN()
	}
	return v
}

func read(name string) *fixture.Table {
	t, err := fixture.Read("../../tests/fixtures/" + name)
	if err != nil || len(t.Rows) == 0 {
		panic("missing fixture " + name)
	}
	return t
}

func samples() map[string][]float64 {
	out := map[string][]float64{}
	for _, f := range read("samples.tsv").Rows {
		out[f[0]] = append(out[f[0]], num(f[2]))
	}
	return out
}

// inputs builds the call arguments of a fixture row for a function of width T.
func inputs[T float32 | float64](fn reflect.Type, r []string, names map[string][]float64) []reflect.Value {
	sample, _, _ := strings.Cut(r[1], "/")
	var in []reflect.Value
	if fn.In(0).Kind() == reflect.Slice {
		data := make([]T, len(names[sample]))
		for i, v := range names[sample] {
			data[i] = T(v)
		}
		in = append(in, reflect.ValueOf(data))
	}
	for _, v := range r[2:7] {
		in = append(in, reflect.ValueOf(T(num(v))))
	}
	return in[:fn.NumIn()]
}

// result returns the float of a call result; a struct result is read at the row's field.
func result(v reflect.Value, variant string) float64 {
	if v.Kind() != reflect.Struct {
		return v.Float()
	}
	_, field, _ := strings.Cut(variant, "/")
	if field == "" {
		field = variant
	}
	return v.FieldByName(strings.ToUpper(field[:1]) + field[1:]).Float()
}

// kind reports the error kind and, for invalid input, the input name.
func kind(err error) string {
	var bad *extreme.InvalidInputError
	var none *extreme.NoValueError
	var noConv *extreme.NoConvergenceError
	switch {
	case err == nil:
		return "value"
	case errors.As(err, &bad):
		return "invalid:" + bad.Name
	case errors.As(err, &none):
		return "no value"
	case errors.As(err, &noConv):
		return "no convergence"
	}
	return "other:" + err.Error()
}

func agree[T float32 | float64](t *testing.T, file, name string, goFn, cgoFn any) (rows, same int) {
	eps := 0x1p-52
	if T(1+0x1p-24) == 1 {
		eps = 0x1p-23
	}
	names := samples()
	g, c := reflect.ValueOf(goFn), reflect.ValueOf(cgoFn)
	for _, r := range read(file).Rows {
		if r[0] != name {
			continue
		}
		rows++
		in := inputs[T](g.Type(), r, names)
		gr, cr := g.Call(in), c.Call(in)
		ge, ce := errAt(gr), errAt(cr)
		if kind(ge) != kind(ce) {
			t.Errorf("%s %v: pure Go %v, cgo %v", name, r, ge, ce)
			continue
		}
		if ge != nil {
			continue
		}
		yg, yc := result(gr[0], r[1]), result(cr[0], r[1])
		unit, k, o := eps*num(r[10]), num(r[11]), num(r[8])
		if math.Abs(yg-o) > k*unit || math.Abs(yc-o) > k*unit || math.Abs(yg-yc) > 2*k*unit {
			t.Errorf("%s %v: pure Go %v, cgo %v, oracle %v", name, r, yg, yc, o)
		}
		if math.Float64bits(yg) == math.Float64bits(yc) {
			same++
		}
	}
	if rows == 0 {
		t.Errorf("%s: no fixture rows", name)
	}
	return rows, same
}

func TestCgoAgreesWithPureGoOnFixtureRows(t *testing.T) {
	var rows, same int
	for name, p := range table {
		r, s := agree[float64](t, "values.tsv", name, p.go64, p.cgo64)
		r32, s32 := agree[float32](t, "values_f32.tsv", name, p.go32, p.cgo32)
		rows, same = rows+r+r32, same+s+s32
	}
	t.Logf("rows %d, rows with equal bits %d", rows, same)
}

func TestInvalidInputKeepsTypeAndName(t *testing.T) {
	_, ge := extreme.GevPdf(0.0, 0, -1, 0)
	_, ce := GevPdf(0, 0, -1, 0)
	var g, c *extreme.InvalidInputError
	if !errors.As(ge, &g) || !errors.As(ce, &c) || g.Name != c.Name || c.Name != "scale" {
		t.Fatalf("pure Go %v, cgo %v", ge, ce)
	}
	if _, err := GpdFitPwmF32(nil, 0); !errors.Is(err, extreme.ErrInvalidInput) {
		t.Fatalf("nil data: %v", err)
	}
	id := [3][3]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	id32 := [3][3]float32{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	for _, err := range []error{
		func() error { _, e := GevReturnLevelVariance(10, 0, 1, 0.1, id); return e }(),
		func() error { _, e := GpdReturnLevelGradient(100, 0.1, 1, 1, 0.1); return e }(),
		func() error { _, e := GevReturnLevelGradientF32(100, 0, 1, 0.1); return e }(),
		func() error { _, e := GpdReturnLevelVarianceF32(100, 0.1, 1, 1, 0.1, id32); return e }(),
	} {
		if err != nil {
			t.Error(err)
		}
	}
}

func TestEightGoroutinesGetTheirOwnResults(t *testing.T) {
	var wg sync.WaitGroup
	for id := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := range 300 {
				x, scale := float64(id)+float64(i)/100, float64(1+id)
				if id%2 == 1 {
					scale = -float64(id) // invalid: the error must name scale
				}
				want, wantErr := extreme.GevPdf(x, 0, scale, 0.1)
				got, err := GevPdf(x, 0, scale, 0.1)
				if kind(err) != kind(wantErr) || (err == nil && math.Abs(got-want) > 1e-12) {
					t.Errorf("goroutine %d call %d: got %v %v, want %v %v", id, i, got, err, want, wantErr)
					return
				}
				if id%2 == 1 && kind(err) != "invalid:scale" {
					t.Errorf("goroutine %d: %v", id, err)
					return
				}
			}
		}()
	}
	wg.Wait()
}

func bench(b *testing.B, fn any, name string) {
	var in []reflect.Value
	for _, r := range read("values.tsv").Rows {
		if r[0] == name && r[7] == "-" {
			in = inputs[float64](reflect.TypeOf(fn), r, samples())
			break
		}
	}
	if in == nil {
		b.Fatal("no good row for " + name)
	}
	f := reflect.ValueOf(fn)
	b.ResetTimer()
	for range b.N {
		if out := f.Call(in); out[1].Interface() != nil {
			b.Fatal(out[1].Interface())
		}
	}
}

func BenchmarkGevFitMleGo(b *testing.B)  { bench(b, extreme.GevFitMle[float64], "gev_fit_mle") }
func BenchmarkGevFitMleCgo(b *testing.B) { bench(b, GevFitMle, "gev_fit_mle") }
func BenchmarkGevPdfGo(b *testing.B)     { bench(b, extreme.GevPdf[float64], "gev_pdf") }
func BenchmarkGevPdfCgo(b *testing.B)    { bench(b, GevPdf, "gev_pdf") }

// errAt returns the error held by the second result of a reflected call.
func errAt(result []reflect.Value) error {
	if e, ok := result[1].Interface().(error); ok {
		return e
	}
	return nil
}
