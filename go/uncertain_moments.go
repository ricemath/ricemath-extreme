package extreme

import (
	"errors"
	"math"
)

// Native derivatives of the GEV moments, L-moments, L-kurtosis and return-level forms, ported
// from the evaluation functions of src/extreme_u.rs (part 1 of the remaining functions).

func exprelSecond(v float64) float64 {
	if math.Abs(v) < 0.5 {
		var c [30]float64
		fact := 1.0
		for i := range c {
			k := float64(i + 2)
			if i == 0 {
				fact = 6
			} else {
				fact *= k + 1
			}
			c[i] = k * (k - 1) / fact
		}
		acc := 0.0
		for i := len(c) - 1; i >= 0; i-- {
			acc = acc*v + c[i]
		}
		return acc
	}
	return (((v-2)*v+2)*math.Exp(v) - 2) / (v * v * v)
}

// digamma is the digamma function for y > 0.
func digamma(y float64) float64 {
	var b [17]float64
	b[0] = 1
	for m := 1; m < 17; m++ {
		s, binom := 0.0, 1.0
		for j := 0; j < m; j++ {
			s += binom * b[j]
			binom = binom * float64(m+1-j) / float64(j+1)
		}
		b[m] = -s / float64(m+1)
	}
	acc := 0.0
	for y < 20 {
		acc -= 1 / y
		y++
	}
	y2 := y * y
	term, series := 1.0, 0.0
	for k := 1; k <= 8; k++ {
		term /= y2
		series += b[2*k] / float64(2*k) * term
	}
	return acc + math.Log(y) - 0.5/y - series
}

// psi1p is digamma(1+x), x > -1.
func psi1p(x float64) float64 {
	if math.Abs(x) <= seriesLimit {
		acc, even := 0.0, true
		for i := len(zeta) - 1; i >= 0; i-- {
			if even {
				acc = acc*x + zeta[i]
			} else {
				acc = acc*x - zeta[i]
			}
			even = !even
		}
		return -euler + x*acc
	}
	return digamma(1 + x)
}

// lnGammaRatioPrime is d/dx of lnGamma1pRatio(x), |x| <= 1/4.
func lnGammaRatioPrime(x float64) float64 {
	acc, n, even := 0.0, 61.0, true
	for i := len(zeta) - 1; i >= 0; i-- {
		n--
		c := zeta[i] * (n - 1) / n
		if even {
			acc = acc*x + c
		} else {
			acc = acc*x - c
		}
		even = !even
	}
	return acc
}

// gammaVarianceRatioPrime is d/dxi of gammaVarianceRatio(xi), |xi| <= 1/4.
func gammaVarianceRatioPrime(xi float64) float64 {
	acc := 0.0
	for i := 57; i >= 0; i-- {
		n := float64(i + 3)
		c := zeta[i+1] * (math.Ldexp(1, i+3) - 2) * (n - 2) / n
		acc = acc*xi + c
	}
	return acc
}

func gevMeanTerm(xi float64) (float64, float64) {
	lprime := -psi1p(-xi)
	if math.Abs(xi) <= seriesLimit {
		r := -lnGamma1pRatio(-xi)
		rp := lnGammaRatioPrime(-xi)
		l := xi * r
		return r * exprel(l), rp*exprel(l) + r*exprelPrime(l)*lprime
	}
	l := lnGamma1p(-xi)
	return math.Expm1(l) / xi, (math.Exp(l)*lprime*xi - math.Expm1(l)) / (xi * xi)
}

var (
	limShapeBelow1  = [2]float64{math.Inf(-1), 1}
	limShapeBelowHf = [2]float64{math.Inf(-1), 0.5}
)

func gevMeanEval(v []float64) Eval {
	sc, xi := v[1], v[2]
	g, gp := gevMeanTerm(xi)
	return Eval{G: []float64{1, g, sc * gp}, Lim: [][2]float64{NoLimit, posLim, limShapeBelow1}}
}

func gevVarianceEval(v []float64) Eval {
	sc, xi := v[1], v[2]
	l := lnGamma1p(-xi)
	lprime := -psi1p(-xi)
	qprime := -2*psi1p(-2*xi) + 2*psi1p(-xi)
	var rho, rhoP float64
	if math.Abs(xi) <= seriesLimit {
		d := gammaVarianceRatio(xi)
		q := d * xi * xi
		rho = d * exprel(q)
		rhoP = gammaVarianceRatioPrime(xi)*exprel(q) + d*exprelPrime(q)*qprime
	} else {
		q := lnGamma1p(-2*xi) - 2*l
		rho = math.Expm1(q) / (xi * xi)
		rhoP = math.Exp(q)*qprime/(xi*xi) - 2*math.Expm1(q)/(xi*xi*xi)
	}
	c := sc * sc * math.Exp(2*l)
	return Eval{
		G:   []float64{0, 2 * c * rho / sc, c * (2*lprime*rho + rhoP)},
		Lim: [][2]float64{NoLimit, posLim, limShapeBelowHf},
	}
}

func aTermD(xi, n float64) (float64, float64) {
	ln := math.Log(n)
	t := xi * ln
	return ln * exprel(t), ln * ln * exprelPrime(t)
}

func gamma1m(xi float64) (float64, float64) {
	g := math.Exp(lnGamma1p(-xi))
	return g, g * -psi1p(-xi)
}

func gevL2Eval(v []float64) Eval {
	sc, xi := v[1], v[2]
	g, gp := gamma1m(xi)
	a2, a2p := aTermD(xi, 2)
	return Eval{
		G:   []float64{0, g * a2, sc * (gp*a2 + g*a2p)},
		Lim: [][2]float64{NoLimit, posLim, limShapeBelow1},
	}
}

func gevT3Eval(v []float64) Eval {
	xi := v[2]
	a2, a2p := aTermD(xi, 2)
	a3, a3p := aTermD(xi, 3)
	return Eval{
		G:   []float64{0, 0, 2 * (a3p*a2 - a3*a2p) / (a2 * a2)},
		Lim: [][2]float64{NoLimit, posLim, limShapeBelow1},
	}
}

func lKurtosisEval(v []float64) Eval {
	xi := v[0]
	a2, a2p := aTermD(xi, 2)
	a3, a3p := aTermD(xi, 3)
	a4, a4p := aTermD(xi, 4)
	num := 5*a4 - 10*a3 + 6*a2
	nump := 5*a4p - 10*a3p + 6*a2p
	return Eval{G: []float64{(nump*a2 - num*a2p) / (a2 * a2)}, Lim: [][2]float64{limShapeBelow1}}
}

func gpdLKurtosisEval(v []float64) Eval {
	xi := v[0]
	n := (1 + xi) * (2 + xi)
	np := 3 + 2*xi
	d := (3 - xi) * (4 - xi)
	dp := -(7 - 2*xi)
	return Eval{G: []float64{(np*d - n*dp) / (d * d)}, Lim: [][2]float64{limShapeBelow1}}
}

func gevReturnLevelEval(v []float64) Eval {
	p, sc, xi := v[0], v[2], v[3]
	y := -math.Log1p(-1 / p)
	ly := math.Log(y)
	t := -xi * ly
	dyDp := -1 / (p * (p - 1))
	dLy := sc * (-exprel(t) - t*exprelPrime(t))
	return Eval{
		G:   []float64{dLy * dyDp / y, 1, -ly * exprel(t), sc * ly * ly * exprelPrime(t)},
		Lim: [][2]float64{{1, math.Inf(1)}, NoLimit, posLim, NoLimit},
	}
}

func gevReturnPeriodEval(v []float64) Eval {
	x, loc, sc, xi := v[0], v[1], v[2], v[3]
	e := distEval(kindSf, false, v)
	s, err := GevSf(x, loc, sc, xi)
	if err != nil {
		s = 1
	}
	k := -1 / (s * s)
	e.G = append([]float64(nil), e.G...) // the seams keep the unscaled slices
	for i := range e.G {
		e.G[i] *= k
	}
	if xi < 0 {
		e.Seams = nil
		e.Lim[0] = [2]float64{math.Inf(-1), loc - sc/xi}
	} else {
		for i := range e.Seams {
			s := &e.Seams[i]
			ga := append([]float64(nil), s.GA...)
			for j := range ga {
				ga[j] = -ga[j]
			}
			s.GA = ga
			if s.GB != nil {
				gb := append([]float64(nil), s.GB...)
				for j := range gb {
					gb[j] = -gb[j]
				}
				s.GB = gb
			}
		}
	}
	return e
}

func gevGradientEval(k int) func([]float64) Eval {
	return func(v []float64) Eval {
		p, sc, xi := v[0], v[2], v[3]
		y := -math.Log1p(-1 / p)
		ly := math.Log(y)
		t := -xi * ly
		dly := -1 / (p * (p - 1)) / y
		var g []float64
		switch k {
		case 0:
			g = make([]float64, 4)
		case 1:
			g = []float64{-dly * (exprel(t) + t*exprelPrime(t)), 0, 0, ly * ly * exprelPrime(t)}
		default:
			g = []float64{
				sc * dly * ly * (2*exprelPrime(t) + t*exprelSecond(t)), 0,
				ly * ly * exprelPrime(t), -sc * ly * ly * ly * exprelSecond(t),
			}
		}
		return Eval{G: g, Lim: [][2]float64{{1, math.Inf(1)}, NoLimit, posLim, NoLimit}}
	}
}

// LMomentsU holds the three L-moment outputs; each has its own Err when it is unavailable.
type LMomentsU struct{ L1, L2, L3 Result }

// GradientU holds the three components of a return-level gradient, in the order of the plain
// GevReturnLevelGradient result (loc, scale, shape).
type GradientU struct{ First, Scale, Shape Result }

// multiErr drops the Unavailable error: a field carries its own reason.
func multiErr(err error) error {
	var un *UnavailableError
	if errors.As(err, &un) {
		return nil
	}
	return err
}

func threeOutputs(plain func(v []float64) ([3]float64, error), evals [3]func([]float64) Eval) []Output {
	outs := make([]Output, 3)
	for k := range outs {
		outs[k] = Output{
			Plain: func(v []float64) (float64, error) { a, err := plain(v); return a[k], err },
			Eval:  evals[k],
		}
	}
	return outs
}

func threeU(names []string, in []Measured, outs []Output) ([3]Result, error) {
	res, err := Propagate(names, in, nil, outs)
	var r [3]Result
	if res == nil {
		for i := range r {
			r[i] = Result{Value: math.NaN(), StdDev: math.NaN(), Err: err}
		}
		return r, err
	}
	copy(r[:], res)
	return r, multiErr(err)
}

func threePropagate(names []string, values, sds []float64, corr [][]float64, outs []Output) ([3]Result, error) {
	var r [3]Result
	var first error
	for k, o := range outs {
		res, err := runPropagate(names, values, sds, corr, o)
		r[k] = res
		if first == nil && res.Err != nil {
			var un *UnavailableError
			if !errors.As(res.Err, &un) {
				first = res.Err
			}
		}
		_ = err
	}
	return r, first
}

func lmomOutputs(plain func(a, b, c float64) (LMoments[float64], error), evals [3]func([]float64) Eval) []Output {
	return threeOutputs(func(v []float64) ([3]float64, error) {
		m, err := plain(v[0], v[1], v[2])
		return [3]float64{m.L1, m.L2, m.L3}, err
	}, evals)
}

var (
	namesLmom  = []string{"loc", "scale", "shape"}
	namesShape = []string{"shape"}
	namesLevel = []string{"level", "loc", "scale", "shape"}
	namesGevRL = []string{"period", "loc", "scale", "shape"}
)

func gevL1Eval(v []float64) Eval { return gevMeanEval(v) }

func gevLMomentsOutputs() []Output {
	return lmomOutputs(GevLMoments[float64], [3]func([]float64) Eval{gevL1Eval, gevL2Eval, gevT3Eval})
}

// GevLMomentsU is the uncertain form of GevLMoments: one result for each of L1, L2 and L3.
func GevLMomentsU(loc, scale, shape Measured) (LMomentsU, error) {
	r, err := threeU(namesLmom, []Measured{loc, scale, shape}, gevLMomentsOutputs())
	return LMomentsU{r[0], r[1], r[2]}, err
}

// GevLMomentsPropagate is the Propagate form of GevLMoments; each field has the full gradient.
func GevLMomentsPropagate(values, stdDevs []float64, corr [][]float64) (LMomentsU, error) {
	r, err := threePropagate(namesLmom, values, stdDevs, corr, gevLMomentsOutputs())
	return LMomentsU{r[0], r[1], r[2]}, err
}

func gevGradientOutputs() []Output {
	return threeOutputs(func(v []float64) ([3]float64, error) {
		return GevReturnLevelGradient(v[0], v[1], v[2], v[3])
	}, [3]func([]float64) Eval{gevGradientEval(0), gevGradientEval(1), gevGradientEval(2)})
}

// GevReturnLevelGradientU is the uncertain form of GevReturnLevelGradient: one result for each
// component (loc, scale, shape).
func GevReturnLevelGradientU(period, loc, scale, shape Measured) (GradientU, error) {
	r, err := threeU(namesGevRL, []Measured{period, loc, scale, shape}, gevGradientOutputs())
	return GradientU{r[0], r[1], r[2]}, err
}

// GevReturnLevelGradientPropagate is the Propagate form of GevReturnLevelGradient.
func GevReturnLevelGradientPropagate(values, stdDevs []float64, corr [][]float64) (GradientU, error) {
	r, err := threePropagate(namesGevRL, values, stdDevs, corr, gevGradientOutputs())
	return GradientU{r[0], r[1], r[2]}, err
}

func threeParams(f func(a, b, c float64) (float64, error)) func(v []float64) (float64, error) {
	return func(v []float64) (float64, error) { return f(v[0], v[1], v[2]) }
}

func oneInput(f func(a float64) (float64, error)) func(v []float64) (float64, error) {
	return func(v []float64) (float64, error) { return f(v[0]) }
}

func single(names []string, plain func(v []float64) (float64, error), eval func([]float64) Eval, in ...Measured) (Result, error) {
	return runU(names, in, Output{Plain: plain, Eval: eval})
}

func singleProp(names []string, plain func(v []float64) (float64, error), eval func([]float64) Eval,
	values, sds []float64, corr [][]float64,
) (Result, error) {
	return runPropagate(names, values, sds, corr, Output{Plain: plain, Eval: eval})
}

// GevMeanU is the uncertain form of GevMean.
func GevMeanU(loc, scale, shape Measured) (Result, error) {
	return single(namesLmom, threeParams(GevMean[float64]), gevMeanEval, loc, scale, shape)
}

// GevMeanPropagate is the Propagate form of GevMean.
func GevMeanPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return singleProp(namesLmom, threeParams(GevMean[float64]), gevMeanEval, values, stdDevs, corr)
}

// GevVarianceU is the uncertain form of GevVariance.
func GevVarianceU(loc, scale, shape Measured) (Result, error) {
	return single(namesLmom, threeParams(GevVariance[float64]), gevVarianceEval, loc, scale, shape)
}

// GevVariancePropagate is the Propagate form of GevVariance.
func GevVariancePropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return singleProp(namesLmom, threeParams(GevVariance[float64]), gevVarianceEval, values, stdDevs, corr)
}

// GevLKurtosisU is the uncertain form of GevLKurtosis.
func GevLKurtosisU(shape Measured) (Result, error) {
	return single(namesShape, oneInput(GevLKurtosis[float64]), lKurtosisEval, shape)
}

// GevLKurtosisPropagate is the Propagate form of GevLKurtosis.
func GevLKurtosisPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return singleProp(namesShape, oneInput(GevLKurtosis[float64]), lKurtosisEval, values, stdDevs, corr)
}

// GpdLKurtosisU is the uncertain form of GpdLKurtosis.
func GpdLKurtosisU(shape Measured) (Result, error) {
	return single(namesShape, oneInput(GpdLKurtosis[float64]), gpdLKurtosisEval, shape)
}

// GpdLKurtosisPropagate is the Propagate form of GpdLKurtosis.
func GpdLKurtosisPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return singleProp(namesShape, oneInput(GpdLKurtosis[float64]), gpdLKurtosisEval, values, stdDevs, corr)
}

// GevReturnLevelU is the uncertain form of GevReturnLevel.
func GevReturnLevelU(period, loc, scale, shape Measured) (Result, error) {
	return fourU(namesGevRL, GevReturnLevel[float64], gevReturnLevelEval, period, loc, scale, shape)
}

// GevReturnLevelPropagate is the Propagate form of GevReturnLevel.
func GevReturnLevelPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesGevRL, GevReturnLevel[float64], gevReturnLevelEval, values, stdDevs, corr)
}

// GevReturnPeriodU is the uncertain form of GevReturnPeriod.
func GevReturnPeriodU(level, loc, scale, shape Measured) (Result, error) {
	return fourU(namesLevel, GevReturnPeriod[float64], gevReturnPeriodEval, level, loc, scale, shape)
}

// GevReturnPeriodPropagate is the Propagate form of GevReturnPeriod.
func GevReturnPeriodPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesLevel, GevReturnPeriod[float64], gevReturnPeriodEval, values, stdDevs, corr)
}
