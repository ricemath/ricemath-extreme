package extreme

import (
	"errors"
	"fmt"
	"math"
	"strings"

	"github.com/ricemath/ricemath-extreme-rust/go/internal/fixture"
)

type (
	replayReporter interface{ Errorf(string, ...any) }
	replaySink     struct{ messages []string }
)

func (s *replaySink) Errorf(format string, args ...any) {
	s.messages = append(s.messages, fmt.Sprintf(format, args...))
}

type report struct {
	rows, errorRows, xRows int
	worst                  float64
}
type row struct {
	function, variant, sample, field, want string
	args                                   []float64
	o, scale, k, x                         float64
	hasX                                   bool
}

func num(s string) float64 {
	v, ok, e := fixture.Float(s)
	if e != nil || !ok {
		return math.NaN()
	}
	return v
}

func read(name string, width int) *fixture.Table {
	table, e := fixture.Read("../tests/fixtures/" + name)
	if e != nil {
		panic(e)
	}
	if len(table.Columns) != width || len(table.Rows) == 0 {
		panic("missing or malformed fixture: " + name)
	}
	return table
}

// samples preserves the generated samples.tsv index order.
func samples() map[string][]float64 {
	out := map[string][]float64{}
	for _, f := range read("samples.tsv", 3).Rows {
		out[f[0]] = append(out[f[0]], num(f[2]))
	}
	return out
}

func load[T Float](names map[string][]float64) []row {
	name := "values.tsv"
	if is32[T]() {
		name = "values_f32.tsv"
	}
	table := read(name, 13)
	out := make([]row, 0, len(table.Rows))
	for _, f := range table.Rows {
		r := row{function: f[0], variant: f[1], want: f[7], o: num(f[8]), scale: num(f[10]), k: num(f[11]), x: num(f[12]), hasX: f[12] != "-"}
		if a, b, ok := strings.Cut(r.variant, "/"); ok {
			r.sample, r.field = a, b
		} else if _, ok := names[r.variant]; ok {
			r.sample = r.variant
		} else if r.variant != "-" {
			r.field = r.variant
		}
		for _, a := range f[2:7] {
			if a != "-" {
				r.args = append(r.args, num(a))
			}
		}
		out = append(out, r)
	}
	return out
}

func output[T Float](v any, field string) (float64, bool) {
	switch p := v.(type) {
	case T:
		return float64(p), field == ""
	case Params[T]:
		switch field {
		case "loc":
			return float64(p.Loc), true
		case "scale":
			return float64(p.Scale), true
		case "shape":
			return float64(p.Shape), true
		}
	case LMoments[T]:
		switch field {
		case "l1":
			return float64(p.L1), true
		case "l2":
			return float64(p.L2), true
		case "l3":
			return float64(p.L3), true
		case "t3":
			return float64(p.T3), true
		}
	}
	return 0, false
}

func checkValue[T Float](r row, v any, e error, p *report) string {
	if e != nil {
		return fmt.Sprintf("expected %g, got %v", r.o, e)
	}
	y, ok := output[T](v, r.field)
	if !ok {
		return "result has no field " + r.field
	}
	unit := float64(epsilon[T]()) * r.scale
	bound := r.k * unit
	delta := math.Abs(y - r.o)
	if unit > 0 {
		p.worst = math.Max(p.worst, delta/unit)
	}
	if !(delta <= bound) {
		return fmt.Sprintf("route O: got %g, oracle %g, error %g, bound %g", y, r.o, delta, bound)
	}
	if r.hasX {
		p.xRows++
		if !(math.Abs(y-r.x) <= bound+math.Abs(r.x-r.o)) {
			return fmt.Sprintf("route X: got %g, scipy %g", y, r.x)
		}
	}
	return ""
}

func errorOK(want string, e error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var bad *InvalidInputError
		return errors.As(e, &bad) && bad.Name == name
	}
	return errors.Is(e, ErrNoValue)
}

// replay checks O: |y-o|<=k*eps*scale and X: |y-x|<=k*eps*scale+|x-o|.
// Zero scale requires an exact value. Error rows match kind and input name.
// Missing numeric arguments are NaN. Every failure is reported together.
func replay[T Float, R any](t replayReporter, function string, f func([]T, [5]T) (R, error)) report {
	names := samples()
	p := report{}
	failures := []string{}
	for _, r := range load[T](names) {
		if r.function != function {
			continue
		}
		p.rows++
		data := make([]T, len(names[r.sample]))
		for i, v := range names[r.sample] {
			data[i] = fromF64[T](v)
		}
		args := [5]T{}
		for i := range args {
			args[i] = fromF64[T](math.NaN())
		}
		for i, v := range r.args {
			args[i] = fromF64[T](v)
		}
		v, e := f(data, args)
		why := ""
		if r.want == "-" {
			why = checkValue[T](r, v, e, &p)
		} else {
			p.errorRows++
			if !errorOK(r.want, e) {
				why = fmt.Sprintf("expected %s, got %v", r.want, e)
			}
		}
		if why != "" {
			failures = append(failures, fmt.Sprintf("%s variant=%s args=%v: %s", function, r.variant, r.args, why))
		}
	}
	if p.rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s (%d)\n%s", function, len(failures), strings.Join(failures, "\n"))
	}
	return p
}

func replay4[T Float, R any](t replayReporter, name string, f func(T, T, T, T) (R, error)) report {
	return replay(t, name, func(_ []T, a [5]T) (R, error) { return f(a[0], a[1], a[2], a[3]) })
}

func replay1[T Float, R any](t replayReporter, name string, f func(T) (R, error)) report {
	return replay(t, name, func(_ []T, a [5]T) (R, error) { return f(a[0]) })
}

func replay2[T Float, R any](t replayReporter, name string, f func(T, T) (R, error)) report {
	return replay(t, name, func(_ []T, a [5]T) (R, error) { return f(a[0], a[1]) })
}

func replay3[T Float, R any](t replayReporter, name string, f func(T, T, T) (R, error)) report {
	return replay(t, name, func(_ []T, a [5]T) (R, error) { return f(a[0], a[1], a[2]) })
}

func replay5[T Float, R any](t replayReporter, name string, f func(T, T, T, T, T) (R, error)) report {
	return replay(t, name, func(_ []T, a [5]T) (R, error) { return f(a[0], a[1], a[2], a[3], a[4]) })
}

func replayData[T Float, R any](t replayReporter, name string, f func([]T) (R, error)) report {
	return replay(t, name, func(d []T, _ [5]T) (R, error) { return f(d) })
}

func replayData1[T Float, R any](t replayReporter, name string, f func([]T, T) (R, error)) report {
	return replay(t, name, func(d []T, a [5]T) (R, error) { return f(d, a[0]) })
}

func replayData3[T Float, R any](t replayReporter, name string, f func([]T, T, T, T) (R, error)) report {
	return replay(t, name, func(d []T, a [5]T) (R, error) { return f(d, a[0], a[1], a[2]) })
}
