// Test-only Go math values for the Ada helpers. No fixture is written.
package main

import (
	"fmt"
	"math"
)

func main() {
	fmt.Println("function\tx\ty\ty32")
	near := []float64{-0.25, -0.1, 0.1, 0.25, 1, 1e-20, -1e-20}
	positive := []float64{0.6, 0.8, 0.9, 1, 1.1, 1.25, 2, 4}
	inputs := [][]float64{{4}, near, near, positive, near, {2}, append(positive, -0.5)}
	helpers := []func(float64) float64{
		math.Sqrt, math.Exp, math.Expm1, math.Log, math.Log1p,
		func(x float64) float64 { return math.Pow(x, 10) },
		func(x float64) float64 { y, _ := math.Lgamma(x); return y },
	}
	for i, op := range helpers {
		for _, x := range inputs[i] {
			fmt.Printf("%d\t%.17g\t%.17g\t%.17g\n", i+1, x, op(x), float32(op(float64(float32(x)))))
		}
	}
}
