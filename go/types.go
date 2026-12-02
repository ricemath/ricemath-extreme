package extreme

// Params holds GEV/GPD parameters for z=(x-Loc)/Scale and support 1+Shape*z>0.
// Loc and Scale have data units; Shape is unitless (Coles convention).
// Like the Rust result type, construction performs no checks and returns no errors.
type (
	Params[T Float] struct{ Loc, Scale, Shape T }
	// LMoments holds lambda_1, lambda_2, lambda_3 in data units and T3=L3/L2,
	// the unitless L-skewness. Construction performs no checks and returns no errors.
	LMoments[T Float] struct{ L1, L2, L3, T3 T }
)
