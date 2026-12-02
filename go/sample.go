package extreme

func pwmWeights[T Float](i, n T) [3]T {
	m1, m2 := n-1, n-2
	numerator := T(T(6*i)*(i-1)) - T(T(6*i)*m2)
	numerator += T(m1 * m2)
	return [3]T{1 / n, (i + i - m1) / (m1 * n), numerator / (m1 * m2 * n)}
}

func lSums[T Float](data []T) [3]T {
	n, i, sums := T(0), T(0), [3]T{}
	for range data {
		n++
	}
	for _, x := range data {
		w := pwmWeights(i, n)
		for j := range sums {
			sums[j] += T(w[j] * x)
		}
		i++
	}
	return sums
}

// SampleLMoments computes unbiased sums L1=b0, L2=2b1-b0, L3=6b2-6b1+b0
// and T3=L3/L2. The first three have data units; T3 is dimensionless.
// For zero-based sorted x_i, b_r=sum_i(w_r*x_i)/n, with w_0=1,
// w_1=i/(n-1), w_2=i*(i-1)/((n-1)*(n-2)).
// Data must contain at least three finite values sorted ascending; it is not changed.
// InvalidInputError names data for bad length, values or order. NoValueError
// reports nonpositive L2 or nonfinite results. Float counters are exact below 2^24 in float32.
func SampleLMoments[T Float](data []T) (LMoments[T], error) {
	if e := firstError(checkData(data, 3), checkSorted(data)); e != nil {
		return LMoments[T]{}, e
	}
	s := lSums(data)
	if s[1] <= 0 {
		return LMoments[T]{}, &NoValueError{"all values are equal: l2 is 0"}
	}
	l1, e1 := value(s[0])
	l2, e2 := value(s[1])
	l3, e3 := value(s[2])
	t3, e4 := value(s[2] / s[1])
	return LMoments[T]{l1, l2, l3, t3}, firstError(e1, e2, e3, e4)
}
