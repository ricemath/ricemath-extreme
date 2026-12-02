package extreme

// RunsClusterCount counts strict exceedance clusters separated by at least run
// non-exceedances. Data and threshold share a unit; the count is dimensionless.
// InvalidInputError names "data" (fewer than two or nonfinite values), then
// "threshold" (nonfinite), then "run" (less than one). No exceedances returns zero.
func RunsClusterCount[T Float](data []T, threshold T, run int) (int, error) {
	if e := firstError(checkData(data, 2), checkFinite("threshold", threshold)); e != nil {
		return 0, e
	}
	if run < 1 {
		return 0, &InvalidInputError{"run", "must be at least one"}
	}
	clusters, quiet := 0, run
	for _, x := range data {
		if x > threshold {
			if quiet >= run {
				clusters++
			}
			quiet = 0
		} else if quiet < run {
			quiet++
		}
	}
	return clusters, nil
}

// RunsExtremalIndex returns clusters/exceedances, dimensionless, from time-ordered
// data and a threshold in the same unit. InvalidInputError follows RunsClusterCount
// in "data", "threshold", "run" order. NoValueError means no strict exceedances
// or a nonfinite result.
func RunsExtremalIndex[T Float](data []T, threshold T, run int) (T, error) {
	clusters, e := RunsClusterCount(data, threshold, run)
	if e != nil {
		return 0, e
	}
	count, total := T(0), T(0)
	for _, x := range data {
		if x > threshold {
			count++
		}
	}
	if count == 0 {
		return 0, &NoValueError{"no value is above the threshold"}
	}
	for range clusters {
		total++
	}
	return value(total / count)
}

// IntervalsExtremalIndex returns min(2*sum(t)^2/(m*sum(t*t)),1) for gaps t <= 2,
// otherwise min(2*sum(t-1)^2/(m*sum((t-1)*(t-2))),1). The index is dimensionless;
// data and threshold share one unit. InvalidInputError names "data" (fewer than
// two or nonfinite values), then "threshold" (nonfinite). NoValueError means fewer
// than two strict exceedances, a zero denominator or a nonfinite result.
func IntervalsExtremalIndex[T Float](data []T, threshold T) (T, error) {
	if e := firstError(checkData(data, 2), checkFinite("threshold", threshold)); e != nil {
		return 0, e
	}
	seen, small := false, true
	gap, count, sum, squares, shifted, products := T(0), T(0), T(0), T(0), T(0), T(0)
	for _, x := range data {
		if x > threshold {
			if seen {
				small = small && gap <= 2
				count++
				sum += gap
				squares += T(gap * gap)
				shifted += gap - 1
				products += T((gap - 1) * (gap - 2))
			}
			seen = true
			gap = 0
		}
		if seen {
			gap++
		}
	}
	if !small {
		sum, squares = shifted, products
	}
	if count == 0 || squares == 0 {
		return 0, &NoValueError{"fewer than two exceedances or a zero denominator"}
	}
	return value(fmin(T(T(2*(sum/count))*(sum/squares)), 1))
}

// MeanExcess returns mean(x-threshold) over strict exceedances, in the data unit.
// InvalidInputError names "data" (empty or nonfinite), then "threshold" (nonfinite).
// NoValueError means no exceedance or a nonfinite result. Data may be in any order.
func MeanExcess[T Float](data []T, threshold T) (T, error) {
	if e := firstError(checkData(data, 1), checkFinite("threshold", threshold)); e != nil {
		return 0, e
	}
	sum, count := T(0), T(0)
	for _, x := range data {
		if x > threshold {
			sum += x - threshold
			count++
		}
	}
	if count <= 0 {
		return 0, &NoValueError{"no value is above the threshold"}
	}
	return value(sum / count)
}

// GpdMeanExcess returns (scale+shape*(level-threshold))/(1-shape) in the data unit;
// shape is dimensionless. InvalidInputError names nonfinite "level", "threshold",
// then "level" below threshold, nonpositive/nonfinite "scale", then nonfinite
// "shape". NoValueError means shape >= 1, level at/beyond the upper endpoint,
// or a nonfinite result.
func GpdMeanExcess[T Float](level, threshold, scale, shape T) (T, error) {
	if e := firstError(checkFinite("level", level), checkFinite("threshold", threshold)); e != nil {
		return 0, e
	}
	if level < threshold {
		return 0, &InvalidInputError{"level", "must be at least the threshold"}
	}
	if e := firstError(checkPositive("scale", scale), checkFinite("shape", shape)); e != nil {
		return 0, e
	}
	if shape >= 1 {
		return 0, &NoValueError{"the mean excess is infinite for shape >= 1"}
	}
	numerator := scale + T(shape*(level-threshold))
	if numerator <= 0 {
		return 0, &NoValueError{"the level is at or above the upper end"}
	}
	return value(numerator / (1 - shape))
}

func tailLogRatio[T Float](x, threshold T) T {
	ratio := (x - threshold) / threshold
	if isFinite(ratio) {
		return ln1p(ratio)
	}
	return ln(x) - ln(threshold)
}

// HillEstimator returns mean(log(x/threshold)) over the k largest ascending data
// values, with threshold=data[n-k-1]. The result is dimensionless. InvalidInputError
// names nonfinite/unsorted "data", then "k" unless 1 <= k < n. NoValueError means
// a nonpositive threshold or a nonfinite result. Data share one unit.
func HillEstimator[T Float](data []T, k int) (T, error) {
	if e := firstError(checkData(data, 0), checkSorted(data)); e != nil {
		return 0, e
	}
	if k < 1 || k >= len(data) {
		return 0, &InvalidInputError{"k", "requires 1 <= k < n"}
	}
	threshold := data[len(data)-k-1]
	if threshold <= 0 {
		return 0, &NoValueError{"the threshold must be positive"}
	}
	sum, count := T(0), T(0)
	for i := len(data) - 1; i >= len(data)-k; i-- {
		sum += tailLogRatio(data[i], threshold)
		count++
	}
	return value(sum / count)
}

// MomentEstimator returns H+1-1/(2*(1-H*H/M2)), where H and M2 are the first two
// log-ratio moments above data[n-k-1]. The result is dimensionless; data share one
// unit. InvalidInputError names nonfinite/unsorted "data", then invalid "k" as in
// HillEstimator. NoValueError means a nonpositive threshold, degenerate log
// moments or a nonfinite result.
func MomentEstimator[T Float](data []T, k int) (T, error) {
	h, e := HillEstimator(data, k)
	if e != nil {
		return 0, e
	}
	threshold := data[len(data)-k-1]
	squares, count := T(0), T(0)
	for i := len(data) - 1; i >= len(data)-k; i-- {
		log := tailLogRatio(data[i], threshold)
		squares += T(log * log)
		count++
	}
	m2 := squares / count
	denominator := 1 - T(T(h*h)/m2)
	if m2 <= 0 || denominator <= 0 {
		return 0, &NoValueError{"the log moments are degenerate"}
	}
	return value(h + 1 - 0.5/denominator)
}

func tailLogGap[T Float](a, b T) T {
	gap := a - b
	if isFinite(gap) {
		return ln(gap)
	}
	return ln(T(a*0.5)-T(b*0.5)) + ln(T(2))
}

// PickandsEstimator returns log((a-b)/(b-c))/log(2), where a,b,c are ranks k,2k,4k
// from the largest ascending data. The result is dimensionless; data share a unit.
// InvalidInputError names nonfinite/unsorted "data", then "k" unless 1 <= k <= n/4.
// NoValueError means a nonpositive rank gap or a nonfinite result.
func PickandsEstimator[T Float](data []T, k int) (T, error) {
	if e := firstError(checkData(data, 0), checkSorted(data)); e != nil {
		return 0, e
	}
	if k < 1 || k > len(data)/4 {
		return 0, &InvalidInputError{"k", "requires 1 <= k <= n/4"}
	}
	a, b, c := data[len(data)-k], data[len(data)-2*k], data[len(data)-4*k]
	if a <= b || b <= c {
		return 0, &NoValueError{"the rank gaps must be positive"}
	}
	return value((tailLogGap(a, b) - tailLogGap(b, c)) / ln(T(2)))
}
