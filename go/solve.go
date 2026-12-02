package extreme

const maxSolveSteps = 200

type bracket[T Float] struct {
	lo, hi, flo, fhi, wLo, wHi T
	last                       int8 // 0 none, 1 hi moved, 2 lo moved
}

func opposite[T Float](a, b T) bool { return (a < 0 && b > 0) || (a > 0 && b < 0) }

func widthMet[T Float](lo, hi T) bool {
	scale := fmax(fmax(abs(lo), abs(hi)), fromF64[T](1e-300))
	return hi-lo <= T(T(2*epsilon[T]())*scale)
}

func candidate[T Float](b *bracket[T], target T, step int, older T) T {
	width := b.hi - b.lo
	glo := T(b.wLo * (b.flo - target))
	ghi := T(b.wHi * (b.fhi - target))
	frac := -glo / (ghi - glo)
	illinois := b.lo + T(width*frac)
	outside := !(illinois > b.lo && illinois < b.hi)
	if outside || (step >= 2 && width > T(older*0.5)) {
		return b.lo + T(width*0.5)
	}
	return illinois
}

func moveEnd[T Float](b *bracket[T], x, fx, target T) {
	if opposite(b.flo-target, fx-target) {
		b.hi, b.fhi = x, fx
		b.wHi = choose(b.last == 1, T(b.wHi*0.5), 1)
		b.last = 1
		return
	}
	b.lo, b.flo = x, fx
	b.wLo = choose(b.last == 2, T(b.wLo*0.5), 1)
	b.last = 2
}

// solveMonotone finds f(x) = target on a monotonic bracket, including its ends.
func solveMonotone[T Float](f func(T) T, lo, hi, target T) (T, error) {
	flo, fhi := f(lo), f(hi)
	if flo == target {
		return lo, nil
	}
	if fhi == target {
		return hi, nil
	}
	if !opposite(flo-target, fhi-target) {
		return 0, &NoValueError{"the target is not between the values at the ends of the bracket"}
	}
	b := &bracket[T]{lo: lo, hi: hi, flo: flo, fhi: fhi, wLo: 1, wHi: 1}
	older, past := hi-lo, hi-lo
	for step := 0; step < maxSolveSteps; step++ {
		if widthMet(b.lo, b.hi) {
			return choose(abs(b.flo-target) <= abs(b.fhi-target), b.lo, b.hi), nil
		}
		width := b.hi - b.lo
		x := candidate(b, target, step, older)
		fx := f(x)
		if fx == target {
			return x, nil
		}
		moveEnd(b, x, fx, target)
		older, past = past, width
	}
	return 0, &NoConvergenceError{"the monotone solve did not stop within 200 steps"}
}
