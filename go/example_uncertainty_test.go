package extreme

import "fmt"

// The example of docs/guide/numbers-with-an-uncertainty.md.
func ExampleGevReturnLevelU() {
	plain, _ := GevReturnLevel(100.0, 10.0, 2.0, 0.1)
	r, _ := GevReturnLevelU(Exact(100), Measured{10, 0.5}, Measured{2, 0.1}, Measured{0.1, 0.02})
	fmt.Printf("%.4f\n", plain)
	fmt.Printf("level: %.4f +/- %.4f\n", r.Value, r.StdDev)
	// Output:
	// 21.6820
	// level: 21.6820 +/- 0.9622
}
