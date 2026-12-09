package extreme

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strings"

	"github.com/ricemath/ricemath-extreme-rust/go/internal/fixture"
)

type (
	replayReporter interface{ Errorf(string, ...any) }
	replaySink     struct{ m []string }
)

func (s *replaySink) Errorf(f string, a ...any) {
	s.m = append(s.m, fmt.Sprintf(f, a...))
}

type report struct {
	rows, errorRows, xRows int
	worst                  float64
}

func num(s string) float64 {
	v, ok, err := fixture.Float(s)
	if err != nil { // a field that is not a number reads as NaN
		return math.NaN()
	}
	return choose(ok, v, math.NaN())
}

func read(name string, width int) *fixture.Table {
	table, e := fixture.Read("../tests/fixtures/" + name)
	if e != nil || len(table.Columns) != width || len(table.Rows) == 0 {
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

// checkValue applies O: |y-o|<=k*eps*scale, X: |y-x|<=bound+|x-o|. A zero scale requires exact equality; NaN never passes either route.
func checkValue[T Float](r []string, field string, v any, e error, p *report) bool {
	if e != nil {
		return false
	}
	out := reflect.ValueOf(v)
	if out.Kind() == reflect.Struct {
		switch field {
		case "loc", "scale", "shape", "l1", "l2", "l3", "t3":
			out = out.FieldByName(strings.ToUpper(field[:1]) + field[1:])
		default:
			return false
		}
	} else if field != "" {
		return false
	}
	if !out.IsValid() {
		return false
	}
	y := out.Float()
	o, scale, k, x := num(r[8]), num(r[10]), num(r[11]), num(r[12])
	unit := float64(epsilon[T]()) * scale
	bound, delta := k*unit, math.Abs(y-o)
	if unit > 0 {
		p.worst = fmax(delta/unit, p.worst)
	}
	valid := delta <= bound
	if r[12] != "-" && valid {
		p.xRows++
		valid = math.Abs(y-x) <= bound+math.Abs(x-o)
	}
	return valid
}

// Typed adapters cover the argument shapes of the distribution, moment, fit,
// likelihood and threshold rows. The shared replay owns every tolerance check.
func replay3[T Float, R any](t replayReporter, name string, f func(T, T, T) (R, error)) report {
	return replayArgs[T, R](t, name, f)
}

func replay4[T Float, R any](t replayReporter, name string, f func(T, T, T, T) (R, error)) report {
	return replayArgs[T, R](t, name, f)
}

func replay5[T Float, R any](t replayReporter, name string, f func(T, T, T, T, T) (R, error)) report {
	return replayArgs[T, R](t, name, f)
}

func replayData[T Float, R any](t replayReporter, name string, f func([]T) (R, error)) report {
	return replayArgs[T, R](t, name, f)
}

func replayData1[T Float, R any](t replayReporter, name string, f func([]T, T) (R, error)) report {
	return replayArgs[T, R](t, name, f)
}

func replayData3[T Float, R any](t replayReporter, name string, f func([]T, T, T, T) (R, error)) report {
	return replayArgs[T, R](t, name, f)
}

func errorOK(want string, e error) bool {
	name, invalid := strings.CutPrefix(want, "InvalidInput:")
	var bad *InvalidInputError
	return (invalid && errors.As(e, &bad) && bad.Name == name) || (!invalid && errors.Is(e, ErrNoValue))
}

// replay checks O: |y-o|<=k*eps*scale and X: |y-x|<=k*eps*scale+|x-o|. Zero scale requires an exact value. Error rows match kind and input name. Missing numeric arguments are NaN. Every failure is reported together.
func replayArgs[T Float, R any](t replayReporter, function string, f any) report {
	g := reflect.ValueOf(f)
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
		inputs := []reflect.Value{reflect.ValueOf(data)}
		for _, v := range r[2:7] {
			inputs = append(inputs, reflect.ValueOf(fromF64[T](num(v))))
		}
		if g.Type().In(0).Kind() != reflect.Slice {
			inputs = inputs[1:]
		}
		result := g.Call(inputs[:g.Type().NumIn()])
		v, vok := result[0].Interface().(R)
		e, eok := result[1].Interface().(error)
		if !vok || (!eok && !result[1].IsNil()) {
			panic("unexpected result types from " + function)
		}
		valid := false
		if r[7] == "-" {
			valid = checkValue[T](r, field, v, e, &p)
		} else {
			p.errorRows++
			valid = errorOK(r[7], e)
		}
		if !valid {
			failures = append(failures, fmt.Sprintf("%s row=%v: got %v, error %v", function, r, v, e))
		}
	}
	if p.rows == 0 || len(failures) > 0 {
		t.Errorf("failed rows: %s (%d rows, %d failures)\n%s", function, p.rows, len(failures), strings.Join(failures, "\n"))
	}
	return p
}
