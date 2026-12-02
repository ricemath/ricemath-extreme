package extreme

func aFactor[T Float](c, xi T) T {
	l := ln(c)
	return l * exprel(xi*l)
}

func gevTau3[T Float](xi T) T { return T(2*aFactor(T(3), xi))/aFactor(T(2), xi) - 3 }

func exceedanceL12[T Float](data []T, threshold T) [2]T {
	n, i, l1, l2 := T(0), T(0), T(0), T(0)
	for range data {
		n++
	}
	for _, x := range data {
		y, w := x-threshold, pwmWeights(i, n)
		l1 += T(w[0] * y)
		l2 += T(w[1] * y)
		i++
	}
	return [2]T{l1, l2}
}

// GevFitPwm fits sorted data by solving 2*a(3)/a(2)-3=L3/L2 on [-20,0.999],
// where a(c)=ln(c)*exprel(shape*ln(c)). Scale=L2/(Gamma(1-shape)*a(2));
// Loc=L1-Scale*gammaMeanTerm(shape). Loc and Scale have data units; Shape is unitless.
// InvalidInputError names data for fewer than three, nonfinite or unsorted values.
// NoValueError reports nonpositive L2, an unbracketed root or nonfinite results;
// NoConvergenceError reports exhaustion of the 200-step solver. Data is unchanged.
func GevFitPwm[T Float](data []T) (Params[T], error) {
	if e := firstError(checkData(data, 3), checkSorted(data)); e != nil {
		return Params[T]{}, e
	}
	s := lSums(data)
	if s[1] <= 0 {
		return Params[T]{}, &NoValueError{"l2 is not positive"}
	}
	shape, e := solveMonotone(gevTau3[T], T(-20), T(0.999), s[2]/s[1])
	if e != nil {
		return Params[T]{}, e
	}
	gamma := exp(lnGamma1p(-shape))
	scale, e := value(s[1] / (gamma * aFactor(T(2), shape)))
	if e != nil {
		return Params[T]{}, e
	}
	loc, e := value(s[0] - T(scale*gammaMeanTerm(shape)))
	if e != nil {
		return Params[T]{}, e
	}
	shape, e = value(shape)
	return Params[T]{loc, scale, shape}, e
}

// GpdFitPwm fits sorted observations above a known threshold using exceedance
// sums: Shape=2-L1/L2, Scale=L1*(1-Shape), Loc=threshold. Loc and Scale have
// data units; Shape is dimensionless. The input slice is unchanged.
// InvalidInputError names threshold first if nonfinite, then data for fewer than
// three values, nonfinite values, bad order or values below threshold.
// NoValueError reports nonpositive L2, Shape>=1 or nonfinite results.
func GpdFitPwm[T Float](data []T, threshold T) (Params[T], error) {
	if e := firstError(checkFinite("threshold", threshold), checkData(data, 3), checkSorted(data)); e != nil {
		return Params[T]{}, e
	}
	for _, x := range data {
		if x < threshold {
			return Params[T]{}, &InvalidInputError{"data", "every value must be at least the threshold"}
		}
	}
	s := exceedanceL12(data, threshold)
	if s[1] <= 0 {
		return Params[T]{}, &NoValueError{"l2 is not positive"}
	}
	shape := 2 - s[0]/s[1]
	if shape >= 1 {
		return Params[T]{}, &NoValueError{"the shape is not below 1"}
	}
	scale, e1 := value(s[0] * (1 - shape))
	shape, e2 := value(shape)
	return Params[T]{threshold, scale, shape}, firstError(e1, e2)
}
