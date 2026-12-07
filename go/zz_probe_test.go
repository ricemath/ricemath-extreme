package extreme

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func probeKind(err error) string {
	switch {
	case err == nil:
		return "-"
	case errors.Is(err, ErrInvalidInput):
		return "I"
	case errors.Is(err, ErrNoValue):
		return "V"
	case errors.Is(err, ErrNoConvergence):
		return "C"
	}
	return "?"
}

func probe[T Float]() {
	for _, c := range edgeCalls[T]() {
		var cols []string
		for i := range c.args {
			s := ""
			for _, v := range []float64{math.Inf(1), math.Inf(-1), -1, 0} {
				a := append([]T(nil), c.args...)
				a[i] = T(v)
				s += probeKind(c.call(edgeData[T](), a))
			}
			cols = append(cols, s)
		}
		dk := ""
		if !noData(c.name) {
			d := edgeData[T]()
			d[0] = T(math.Inf(1))
			dk = probeKind(c.call(d, c.args)) + probeKind(c.call([]T{}, c.args))
		}
		fmt.Printf("{%q, %q, %q},\n", c.name, strings.Join(cols, " "), dk)
	}
}

func TestZZProbe(t *testing.T) {
	probe[float64]()
	fmt.Println("f32")
	probe[float32]()
	for _, f := range []func() error{
		func() error { return edgeErr(GevFitMle([]float64{0.5, 0.5, 0.5, 100, 100})) },
		func() error { return edgeErr(GpdFitMle([]float64{1, 2, 3, 4, 1000, 1e6}, 0)) },
		func() error { return edgeErr(GevFitMle([]float32{0.5, 0.5, 0.5, 100, 100})) },
		func() error { return edgeErr(GpdFitMle([]float32{1, 2, 3, 4, 1000, 1e6}, 0)) },
	} {
		fmt.Println(probeKind(f()))
	}
}
