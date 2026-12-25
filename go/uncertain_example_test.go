package extreme_test

import (
	"fmt"

	extreme "ricemath.com/extreme"
)

func Example_plainAndUncertain() {
	pdf, err := extreme.GevPdf(1.2, 0.5, 1.5, -0.7)
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain: %.6g\n", pdf)
	r, err := extreme.GevPdfU(
		extreme.Measured{Value: 1.2, StdDev: 0.01},
		extreme.Measured{Value: 0.5, StdDev: 0.01},
		extreme.Measured{Value: 1.5, StdDev: 0.01},
		extreme.Measured{Value: -0.7, StdDev: 0.01},
	)
	if err != nil {
		panic(err)
	}
	fmt.Printf("uncertain: %.6g, std_dev > 0: %v\n", r.Value, r.StdDev > 0)
	// Output:
	// plain: 0.318759
	// uncertain: 0.318759, std_dev > 0: true
}

func Example_plainAndUncertainMean() {
	mean, err := extreme.GpdMean(0.5, 1.5, 0.2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain: %.6g\n", mean)
	r, err := extreme.GpdMeanU(
		extreme.Measured{Value: 0.5, StdDev: 0.01},
		extreme.Measured{Value: 1.5, StdDev: 0.01},
		extreme.Measured{Value: 0.2, StdDev: 0.01},
	)
	if err != nil {
		panic(err)
	}
	fmt.Printf("uncertain: %.6g, std_dev > 0: %v\n", r.Value, r.StdDev > 0)
	// Output:
	// plain: 2.37500
	// uncertain: 2.37500, std_dev > 0: true
}
