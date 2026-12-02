package extreme

// Params holds GEV/GPD parameters for z=(x-Loc)/Scale and support 1+Shape*z>0.
// Loc and Scale have data units; Shape is unitless (Coles convention).
// Like the Rust result type, construction performs no checks and returns no errors.
type Params[T Float] struct {
	Loc   T // Loc is the GEV location or the known GPD threshold, in data units.
	Scale T // Scale is sigma, positive for valid distributions, in data units.
	Shape T // Shape is xi, unitless; scipy genextreme uses its negative.
}

// LMoments holds lambda_1, lambda_2, lambda_3 in data units and T3=L3/L2,
// the unitless L-skewness. Construction performs no checks and returns no errors.
type LMoments[T Float] struct {
	L1 T // L1 is lambda_1, the mean, in data units.
	L2 T // L2 is lambda_2, the positive L-scale, in data units.
	L3 T // L3 is lambda_3, in data units.
	T3 T // T3 is lambda_3/lambda_2, unitless.
}
