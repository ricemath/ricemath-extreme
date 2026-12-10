package extreme_test

import (
	"bufio"
	"errors"
	"fmt"
	"os"
	"strconv"
	"strings"

	extreme "github.com/ricemath/ricemath-extreme-rust/go"
)

// sample reads the data of one sample of the fixture file samples.tsv.
func sample(name string) []float64 {
	file, err := os.Open("../tests/fixtures/samples.tsv")
	if err != nil {
		panic(err)
	}
	defer func() {
		if cerr := file.Close(); cerr != nil {
			panic(cerr)
		}
	}()
	var data []float64
	scanner := bufio.NewScanner(file)
	for scanner.Scan() {
		if f := strings.Split(scanner.Text(), "\t"); len(f) == 3 && f[0] == name {
			v, err := strconv.ParseFloat(f[2], 64)
			if err != nil {
				panic(err)
			}
			data = append(data, v)
		}
	}
	return data
}

func ExampleGevPdf() {
	// docs:start
	density, err := extreme.GevPdf(-3.0, 0.0, 1.0, -2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("gev_pdf = %.10g\n", density)
	// docs:end
	// Output:
	// gev_pdf = 0.02681734537
}

func ExampleGpdPdf() {
	density, err := extreme.GpdPdf(-0.5, 0.0, 1.0, -2.0)
	fmt.Printf("gpd_pdf = %.10g, err = %v\n", density, err)
	// Output:
	// gpd_pdf = 0, err = <nil>
}

func ExampleGpdFitMle() {
	fit, err := extreme.GpdFitMle(sample("gpd_a"), 5.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("loc = %.10g, scale = %.10g, shape = %.10g\n", fit.Loc, fit.Scale, fit.Shape)
	// Output:
	// loc = 5, scale = 1.830351976, shape = 0.2706646864
}

func ExampleGevMean() {
	mean, err := extreme.GevMean(0.0, 1.0, -2.0)
	fmt.Printf("gev_mean = %.10g, err = %v\n", mean, err)
	// Output:
	// gev_mean = -0.5, err = <nil>
}

func Example_errors() {
	// docs:start
	_, err := extreme.GevLnPdf(0.5, 0.0, 1.0, -2.0)
	var noValue *extreme.NoValueError
	fmt.Println(errors.Is(err, extreme.ErrNoValue), errors.Is(err, extreme.ErrInvalidInput))
	if errors.As(err, &noValue) {
		fmt.Println(noValue.Reason)
	}
	// docs:end
	// Output:
	// true false
	// x is outside the support: the density is 0
}
