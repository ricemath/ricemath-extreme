package extreme

import "math"

// Native derivatives of the remaining GPD forms, ported from the evaluation functions of
// src/extreme_u.rs (part 2 of the remaining functions).

var (
	namesRL5    = []string{"period", "rate", "threshold", "scale", "shape"}
	namesRP5    = []string{"level", "rate", "threshold", "scale", "shape"}
	namesExcess = []string{"level", "threshold", "scale", "shape"}
)

func gpdMeanEval(v []float64) Eval {
	sc, xi := v[1], v[2]
	d := 1 - xi
	return Eval{G: []float64{1, 1 / d, sc / (d * d)}, Lim: [][2]float64{NoLimit, posLim, limShapeBelow1}}
}

func gpdVarianceEval(v []float64) Eval {
	sc, xi := v[1], v[2]
	d := 1 - xi
	e := 1 - 2*xi
	vr := sc * sc / (d * d * e)
	return Eval{
		G:   []float64{0, 2 * vr / sc, vr * (2/d + 2/e)},
		Lim: [][2]float64{NoLimit, posLim, limShapeBelowHf},
	}
}

func gpdL2Eval(v []float64) Eval {
	sc, xi := v[1], v[2]
	d := 1 - xi
	e := 2 - xi
	return Eval{
		G:   []float64{0, 1 / (d * e), sc * (1/(d*d*e) + 1/(d*e*e))},
		Lim: [][2]float64{NoLimit, posLim, limShapeBelow1},
	}
}

func gpdT3Eval(v []float64) Eval {
	d := 3 - v[2]
	return Eval{G: []float64{0, 0, 4 / (d * d)}, Lim: [][2]float64{NoLimit, posLim, limShapeBelow1}}
}

func gpdReturnLevelEval(v []float64) Eval {
	p, r, sc, xi := v[0], v[1], v[3], v[4]
	lm := math.Log(p * r)
	t := xi * lm
	dl := sc * (exprel(t) + t*exprelPrime(t))
	return Eval{
		G: []float64{dl / p, dl / r, 1, lm * exprel(t), sc * lm * lm * exprelPrime(t)},
		Lim: [][2]float64{
			{1 / r, math.Inf(1)}, {1 / p, 1}, NoLimit, posLim, NoLimit,
		},
	}
}

func gpdReturnPeriodEval(v []float64) Eval {
	x, r, thr, sc, xi := v[0], v[1], v[2], v[3], v[4]
	z := (x - thr) / sc
	w := 1 + xi*z
	l := z * log1pRatio(xi*z)
	t := math.Exp(l) / r
	dl := [4]float64{1 / (w * sc), -1 / (w * sc), -z / (w * sc), dlDxi(z, xi)}
	upper := math.Inf(1)
	if xi < 0 {
		upper = thr - sc/xi
	}
	return Eval{
		G: []float64{t * dl[0], -t / r, t * dl[1], t * dl[2], t * dl[3]},
		Lim: [][2]float64{
			{thr, upper}, {0, 1}, {math.Inf(-1), x}, posLim, NoLimit,
		},
	}
}

func gpdMeanExcessEval(v []float64) Eval {
	x, thr, sc, xi := v[0], v[1], v[2], v[3]
	d := 1 - xi
	upper := math.Inf(1)
	if xi < 0 {
		upper = thr - sc/xi
	}
	return Eval{
		G: []float64{xi / d, -xi / d, 1 / d, (sc + x - thr) / (d * d)},
		Lim: [][2]float64{
			{thr, upper}, {math.Inf(-1), x}, posLim, limShapeBelow1,
		},
	}
}

func gpdGradientEval(k int) func([]float64) Eval {
	return func(v []float64) Eval {
		p, r, sc, xi := v[0], v[1], v[3], v[4]
		lm := math.Log(p * r)
		t := xi * lm
		et := math.Exp(t)
		e1, e2 := exprelPrime(t), exprelSecond(t)
		var g []float64
		switch k {
		case 0:
			g = []float64{sc * et * xi / (p * r), sc * et * (xi - 1) / (r * r), 0, et / r, sc * et * lm / r}
		case 1:
			d := exprel(t) + t*e1
			g = []float64{d / p, d / r, 0, 0, lm * lm * e1}
		default:
			d := sc * lm * (2*e1 + t*e2)
			g = []float64{d / p, d / r, 0, lm * lm * e1, sc * lm * lm * lm * e2}
		}
		return Eval{G: g, Lim: [][2]float64{{1 / r, math.Inf(1)}, {1 / p, 1}, NoLimit, posLim, NoLimit}}
	}
}

func fiveParams(f func(a, b, c, d, e float64) (float64, error)) func(v []float64) (float64, error) {
	return func(v []float64) (float64, error) { return f(v[0], v[1], v[2], v[3], v[4]) }
}

func gpdGradientOutputs() []Output {
	return threeOutputs(func(v []float64) ([3]float64, error) {
		return GpdReturnLevelGradient(v[0], v[1], v[2], v[3], v[4])
	}, [3]func([]float64) Eval{gpdGradientEval(0), gpdGradientEval(1), gpdGradientEval(2)})
}

func gpdLMomentsOutputs() []Output {
	return lmomOutputs(GpdLMoments[float64], [3]func([]float64) Eval{gpdMeanEval, gpdL2Eval, gpdT3Eval})
}

// GpdMeanU is the uncertain form of GpdMean.
func GpdMeanU(loc, scale, shape Measured) (Result, error) {
	return single(namesLmom, threeParams(GpdMean[float64]), gpdMeanEval, loc, scale, shape)
}

// GpdMeanPropagate is the Propagate form of GpdMean.
func GpdMeanPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return singleProp(namesLmom, threeParams(GpdMean[float64]), gpdMeanEval, values, stdDevs, corr)
}

// GpdVarianceU is the uncertain form of GpdVariance.
func GpdVarianceU(loc, scale, shape Measured) (Result, error) {
	return single(namesLmom, threeParams(GpdVariance[float64]), gpdVarianceEval, loc, scale, shape)
}

// GpdVariancePropagate is the Propagate form of GpdVariance.
func GpdVariancePropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return singleProp(namesLmom, threeParams(GpdVariance[float64]), gpdVarianceEval, values, stdDevs, corr)
}

// GpdLMomentsU is the uncertain form of GpdLMoments: one result for each of L1, L2 and L3.
func GpdLMomentsU(loc, scale, shape Measured) (LMomentsU, error) {
	r, err := threeU(namesLmom, []Measured{loc, scale, shape}, gpdLMomentsOutputs())
	return LMomentsU{r[0], r[1], r[2]}, err
}

// GpdLMomentsPropagate is the Propagate form of GpdLMoments.
func GpdLMomentsPropagate(values, stdDevs []float64, corr [][]float64) (LMomentsU, error) {
	r, err := threePropagate(namesLmom, values, stdDevs, corr, gpdLMomentsOutputs())
	return LMomentsU{r[0], r[1], r[2]}, err
}

// GpdReturnLevelU is the uncertain form of GpdReturnLevel.
func GpdReturnLevelU(period, rate, threshold, scale, shape Measured) (Result, error) {
	return single(namesRL5, fiveParams(GpdReturnLevel[float64]), gpdReturnLevelEval, period, rate, threshold, scale, shape)
}

// GpdReturnLevelPropagate is the Propagate form of GpdReturnLevel.
func GpdReturnLevelPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return singleProp(namesRL5, fiveParams(GpdReturnLevel[float64]), gpdReturnLevelEval, values, stdDevs, corr)
}

// GpdReturnPeriodU is the uncertain form of GpdReturnPeriod.
func GpdReturnPeriodU(level, rate, threshold, scale, shape Measured) (Result, error) {
	return single(namesRP5, fiveParams(GpdReturnPeriod[float64]), gpdReturnPeriodEval, level, rate, threshold, scale, shape)
}

// GpdReturnPeriodPropagate is the Propagate form of GpdReturnPeriod.
func GpdReturnPeriodPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return singleProp(namesRP5, fiveParams(GpdReturnPeriod[float64]), gpdReturnPeriodEval, values, stdDevs, corr)
}

// GpdMeanExcessU is the uncertain form of GpdMeanExcess.
func GpdMeanExcessU(level, threshold, scale, shape Measured) (Result, error) {
	return fourU(namesExcess, GpdMeanExcess[float64], gpdMeanExcessEval, level, threshold, scale, shape)
}

// GpdMeanExcessPropagate is the Propagate form of GpdMeanExcess.
func GpdMeanExcessPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesExcess, GpdMeanExcess[float64], gpdMeanExcessEval, values, stdDevs, corr)
}

// GpdReturnLevelGradientU is the uncertain form of GpdReturnLevelGradient: one result for each
// component (rate, scale, shape).
func GpdReturnLevelGradientU(period, rate, threshold, scale, shape Measured) (GradientU, error) {
	r, err := threeU(namesRL5, []Measured{period, rate, threshold, scale, shape}, gpdGradientOutputs())
	return GradientU{r[0], r[1], r[2]}, err
}

// GpdReturnLevelGradientPropagate is the Propagate form of GpdReturnLevelGradient.
func GpdReturnLevelGradientPropagate(values, stdDevs []float64, corr [][]float64) (GradientU, error) {
	r, err := threePropagate(namesRL5, values, stdDevs, corr, gpdGradientOutputs())
	return GradientU{r[0], r[1], r[2]}, err
}
