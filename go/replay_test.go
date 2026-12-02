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

func load[T Float]() [][]string {
	return read(choose(is32[T](), "values_f32.tsv", "values.tsv"), 13).Rows
}

func output[T Float](v any, field string) (float64, bool) {
	var fields map[string]T
	switch p := v.(type) {
	case T:
		return float64(p), field == ""
	case Params[T]:
		fields = map[string]T{"loc": p.Loc, "scale": p.Scale, "shape": p.Shape}
	case LMoments[T]:
		fields = map[string]T{"l1": p.L1, "l2": p.L2, "l3": p.L3, "t3": p.T3}
	}
	y, ok := fields[field]
	return float64(y), ok
}

func checkValue[T Float](r []string, field string, v any, e error, p *report) string {
	y, ok := output[T](v, field)
	if e != nil || !ok {
		return fmt.Sprintf("result %v, error %v, field %s", v, e, field)
	}
	o, scale, k, x := num(r[8]), num(r[10]), num(r[11]), num(r[12])
	unit := float64(epsilon[T]()) * scale
	bound, delta := k*unit, math.Abs(y-o)
	if unit > 0 {
		p.worst = math.Max(p.worst, delta/unit)
	}
	if !(delta <= bound) {
		return fmt.Sprintf("route O: got %g, oracle %g, error %g, bound %g", y, o, delta, bound)
	}
	if r[12] != "-" {
		p.xRows++
		if !(math.Abs(y-x) <= bound+math.Abs(x-o)) {
			return fmt.Sprintf("route X: got %g, scipy %g", y, x)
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
	for _, r := range load[T]() {
		if r[0] != function {
			continue
		}
		p.rows++
		sample, field, split := strings.Cut(r[1], "/")
		if !split {
			field = choose(r[1] == "-" || names[r[1]] != nil, "", r[1])
		}
		data := make([]T, len(names[sample]))
		for i, v := range names[sample] {
			data[i] = fromF64[T](v)
		}
		args := [5]T{}
		for i := range args {
			args[i] = fromF64[T](num(r[i+2]))
		}
		v, e := f(data, args)
		why := ""
		if r[7] == "-" {
			why = checkValue[T](r, field, v, e, &p)
		} else {
			p.errorRows++
			if !errorOK(r[7], e) {
				why = fmt.Sprintf("expected %s, got %v", r[7], e)
			}
		}
		if why != "" {
			failures = append(failures, fmt.Sprintf("%s variant=%s args=%v: %s", function, r[1], r[2:7], why))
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
