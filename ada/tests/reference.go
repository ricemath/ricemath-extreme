// Test-only Go math values for the Ada helpers. No fixture is written.
package main

import (
	"fmt"
	"math"
)

func main() {
	fmt.Println("function\tx\ty\ty32")
	emit := func(kind int, x, y float64) {
		f := float64(float32(x))
		helpers := []func(float64) float64{
			math.Sqrt, math.Exp, math.Expm1, math.Log, math.Log1p,
			func(x float64) float64 { return math.Pow(x, 10) },
			func(x float64) float64 { y, _ := math.Lgamma(x); return y },
		}
		v := helpers[kind-1](f)
		fmt.Printf("%d\t%.17g\t%.17g\t%.17g\n", kind, x, y, float32(v))
	}
	emit(1, 4, math.Sqrt(4))
	for _, x := range []float64{-0.25, -0.1, 0.1, 0.25, 1, 1e-20, -1e-20} {
		emit(2, x, math.Exp(x))
		emit(3, x, math.Expm1(x))
		emit(5, x, math.Log1p(x))
	}
	for _, x := range []float64{0.6, 0.8, 0.9, 1, 1.1, 1.25, 2, 4, -0.5} {
		if x > 0 {
			emit(4, x, math.Log(x))
		}
		y, _ := math.Lgamma(x)
		emit(7, x, y)
	}
	emit(6, 2, math.Pow(2, 10))
}
