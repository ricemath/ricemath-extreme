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
		var v float64
		switch kind {
		case 1:
			v = math.Sqrt(f)
		case 2:
			v = math.Exp(f)
		case 3:
			v = math.Expm1(f)
		case 4:
			v = math.Log(f)
		case 5:
			v = math.Log1p(f)
		case 6:
			v = math.Pow(f, 10)
		case 7:
			v, _ = math.Lgamma(f)
		}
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
