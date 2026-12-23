package extreme

import "math"

// Native derivatives of the GEV and GPD distribution functions, ported from src/extreme_u.rs.
// Each U form takes one Measured per input in plain-call order; each Propagate form takes the
// values, the standard deviations and a correlation matrix (nil: identity).

var (
	namesX = []string{"x", "loc", "scale", "shape"}
	namesP = []string{"p", "loc", "scale", "shape"}
)

var posLim = [2]float64{0, math.Inf(1)}

func noSlope(name string) string {
	switch name {
	case "x":
		return "the slope in x is infinite or has no single value here"
	case "p":
		return "the slope in p is infinite at p = 0 or p = 1"
	case "loc":
		return "the slope in loc is infinite or has no single value here"
	case "scale":
		return "the slope in scale is infinite or has no single value here"
	}
	return "the slope in shape is infinite or has no single value here"
}

// exprelPrime is d/dv of exprel(v).
func exprelPrime(v float64) float64 {
	if math.Abs(v) < 0.5 {
		var c [30]float64
		fact := 1.0
		for i := range c {
			k := float64(i + 1)
			fact *= k + 1
			c[i] = k / fact
		}
		acc := 0.0
		for i := len(c) - 1; i >= 0; i-- {
			acc = acc*v + c[i]
		}
		return acc
	}
	return ((v-1)*math.Exp(v) + 1) / (v * v)
}

// dlDxi is d/dxi of ln(1 + xi z) / xi.
func dlDxi(z, xi float64) float64 {
	u := xi * z
	if math.Abs(u) < 0.05 {
		acc := 0.0
		for k := 30; k >= 1; k-- {
			kf := float64(k)
			sign := -1.0
			if k%2 == 0 {
				sign = 1
			}
			acc = acc*u + sign*kf/(kf+1)
		}
		return z * z * acc
	}
	return (z/(1+u) - z*log1pRatio(u)) / xi
}

type distKind int

const (
	kindPdf distKind = iota
	kindLnPdf
	kindCdf
	kindSf
)

// distInside is the gradient of the inside branch in the order x, loc, scale, shape.
func distInside(kind distKind, isGpd bool, x, loc, sc, xi float64) []float64 {
	z := (x - loc) / sc
	w := 1 + xi*z
	l := z * log1pRatio(xi*z)
	dl := []float64{1 / (w * sc), -1 / (w * sc), -z / (w * sc), dlDxi(z, xi)}
	t := math.Exp(-l)
	out := make([]float64, 4)
	switch {
	case kind >= kindCdf && !isGpd:
		f := math.Exp(-t)
		for i := range out {
			out[i] = f * t * dl[i]
		}
	case kind >= kindCdf:
		for i := range out {
			out[i] = t * dl[i]
		}
	default:
		c := t - (1 + xi)
		if isGpd {
			c = -(1 + xi)
		}
		for i := range out {
			out[i] = c * dl[i]
		}
		out[2] -= 1 / sc
		out[3] -= l
		if kind == kindPdf {
			lnf := -math.Log(sc) - (1+xi)*l - t
			if isGpd {
				lnf = -math.Log(sc) - (1+xi)*l
			}
			f := math.Exp(lnf)
			for i := range out {
				out[i] *= f
			}
		}
	}
	if kind == kindSf {
		for i := range out {
			out[i] = -out[i]
		}
	}
	return out
}

func edgeSlopeZero(kind distKind, xi float64) bool {
	switch kind {
	case kindPdf:
		return xi > -0.5
	case kindLnPdf:
		return false
	}
	return xi > -1
}

func edgeStep(kind distKind, xi, sc float64) float64 {
	switch {
	case kind == kindPdf && xi > -1:
		return 0
	case kind == kindPdf && xi == -1:
		return 1 / sc
	case kind == kindCdf || kind == kindSf:
		return 0
	}
	return math.Inf(1)
}

func edgeReason(kind distKind) string {
	switch kind {
	case kindPdf:
		return "the density jumps or has an infinite slope at the end of the support"
	case kindLnPdf:
		return "the log density is not bounded at the end of the support"
	}
	return "the slope is not 0 at the end of the support"
}

func distEval(kind distKind, isGpd bool, v []float64) Eval {
	x, loc, sc, xi := v[0], v[1], v[2], v[3]
	z := (x - loc) / sc
	w := 1 + xi*z
	zero := func() []float64 { return make([]float64, 4) }
	wgrad := []float64{xi / sc, -xi / sc, -xi * z / sc, z}
	isIn := w > 0 && (!isGpd || z >= 0)
	gIn := zero()
	if isIn {
		gIn = distInside(kind, isGpd, x, loc, sc, xi)
	}
	var seams []Seam
	if !isGpd || z >= 0 {
		s := Seam{Input: "x", W: w, WGrad: wgrad, Step: edgeStep(kind, xi, sc), Reason: edgeReason(kind)}
		if isIn {
			s.GA, s.GB = gIn, zero()
		} else {
			s.GA = zero()
			if edgeSlopeZero(kind, xi) {
				s.GB = zero()
			}
		}
		seams = append(seams, s)
	}
	if isGpd {
		step := 0.0
		switch kind {
		case kindPdf:
			step = 1 / sc
		case kindLnPdf:
			step = math.Inf(1)
		}
		s := Seam{
			Input: "x", W: z, WGrad: []float64{1 / sc, -1 / sc, -z / sc, 0}, Step: step,
			Reason: "the function jumps or is not bounded at the lower end of the support",
		}
		if z >= 0 {
			s.GA, s.GB = gIn, zero()
		} else {
			s.GA, s.GB = zero(), distInside(kind, true, loc, loc, sc, xi)
		}
		seams = append(seams, s)
	}
	return Eval{G: gIn, Lim: [][2]float64{NoLimit, NoLimit, posLim, NoLimit}, Seams: seams}
}

func endSlopeP(xi, sc float64, atZero bool) float64 {
	switch {
	case atZero || xi > -1:
		return math.Inf(1)
	case xi == -1:
		return sc
	}
	return 0
}

func quantileEval(isGpd bool, v []float64) Eval {
	p, sc, xi := v[0], v[2], v[3]
	lim := [][2]float64{{0, 1}, NoLimit, posLim, NoLimit}
	atEnd := p == 0 || p == 1
	if isGpd {
		atEnd = p == 1
	}
	var g []float64
	switch {
	case atEnd:
		g = []float64{endSlopeP(xi, sc, !isGpd && p == 0), 1, -1 / xi, sc / (xi * xi)}
	case isGpd:
		y := -math.Log1p(-p)
		vv := xi * y
		g = []float64{sc * math.Exp(vv) / (1 - p), 1, y * exprel(vv), sc * y * y * exprelPrime(vv)}
	default:
		lp := math.Log(p)
		bl := math.Log(-lp)
		vv := -xi * bl
		g = []float64{-sc * math.Exp(vv) / (p * lp), 1, -bl * exprel(vv), sc * bl * bl * exprelPrime(vv)}
	}
	return Eval{G: g, Lim: lim}
}

func plainOutput(plain func(a, b, c, d float64) (float64, error), eval func(v []float64) Eval) Output {
	return Output{
		Plain: func(v []float64) (float64, error) { return plain(v[0], v[1], v[2], v[3]) },
		Eval:  eval,
	}
}

func measuredSlices(in []Measured) (v, sd []float64) {
	v, sd = make([]float64, len(in)), make([]float64, len(in))
	for i, m := range in {
		v[i], sd[i] = m.Value, m.StdDev
	}
	return v, sd
}

// runU runs one output for a U form: a call error is returned with the Result.
func runU(names []string, in []Measured, o Output) (Result, error) {
	res, err := Propagate(names, in, nil, []Output{o})
	if res == nil {
		return Result{Value: math.NaN(), StdDev: math.NaN(), Err: err}, err
	}
	return res[0], err
}

// runPropagate runs one output for a Propagate form; an exact input with an infinite slope is
// also unavailable, because the full gradient is returned.
func runPropagate(names []string, values, sds []float64, corr [][]float64, o Output) (Result, error) {
	if len(values) != len(names) || len(sds) != len(names) {
		return Result{Value: math.NaN(), StdDev: math.NaN()}, &BadCorrelationError{Reason: "has the wrong size"}
	}
	in := make([]Measured, len(values))
	for i := range in {
		in[i] = Measured{Value: values[i], StdDev: sds[i]}
	}
	if err := ValidateMeasured(names, in, corr); err != nil {
		return Result{Value: math.NaN(), StdDev: math.NaN(), Err: err}, err
	}
	if value, err := o.Plain(values); err == nil {
		for i, gi := range o.Eval(values).G {
			if math.IsNaN(gi) || math.IsInf(gi, 0) {
				e := &UnavailableError{Reason: noSlope(names[i])}
				return failed(value, e), e
			}
		}
	}
	res, err := Propagate(names, in, corr, []Output{o})
	if res == nil {
		return Result{Value: math.NaN(), StdDev: math.NaN(), Err: err}, err
	}
	return res[0], err
}

func fourU(names []string, plain func(a, b, c, d float64) (float64, error), eval func([]float64) Eval,
	a, loc, scale, shape Measured,
) (Result, error) {
	return runU(names, []Measured{a, loc, scale, shape}, plainOutput(plain, eval))
}

func fourPropagate(names []string, plain func(a, b, c, d float64) (float64, error), eval func([]float64) Eval,
	values, sds []float64, corr [][]float64,
) (Result, error) {
	return runPropagate(names, values, sds, corr, plainOutput(plain, eval))
}

func gevEval(kind distKind) func([]float64) Eval {
	return func(v []float64) Eval { return distEval(kind, false, v) }
}

func gpdEval(kind distKind) func([]float64) Eval {
	return func(v []float64) Eval { return distEval(kind, true, v) }
}

func gevQuantileEval(v []float64) Eval { return quantileEval(false, v) }
func gpdQuantileEval(v []float64) Eval { return quantileEval(true, v) }

// GevPdfU is the uncertain form of GevPdf.
func GevPdfU(x, loc, scale, shape Measured) (Result, error) {
	return fourU(namesX, GevPdf[float64], gevEval(kindPdf), x, loc, scale, shape)
}

// GevPdfPropagate is the Propagate form of GevPdf; the result has the full gradient.
func GevPdfPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesX, GevPdf[float64], gevEval(kindPdf), values, stdDevs, corr)
}

// GevLnPdfU is the uncertain form of GevLnPdf.
func GevLnPdfU(x, loc, scale, shape Measured) (Result, error) {
	return fourU(namesX, GevLnPdf[float64], gevEval(kindLnPdf), x, loc, scale, shape)
}

// GevLnPdfPropagate is the Propagate form of GevLnPdf.
func GevLnPdfPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesX, GevLnPdf[float64], gevEval(kindLnPdf), values, stdDevs, corr)
}

// GevCdfU is the uncertain form of GevCdf.
func GevCdfU(x, loc, scale, shape Measured) (Result, error) {
	return fourU(namesX, GevCdf[float64], gevEval(kindCdf), x, loc, scale, shape)
}

// GevCdfPropagate is the Propagate form of GevCdf.
func GevCdfPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesX, GevCdf[float64], gevEval(kindCdf), values, stdDevs, corr)
}

// GevSfU is the uncertain form of GevSf.
func GevSfU(x, loc, scale, shape Measured) (Result, error) {
	return fourU(namesX, GevSf[float64], gevEval(kindSf), x, loc, scale, shape)
}

// GevSfPropagate is the Propagate form of GevSf.
func GevSfPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesX, GevSf[float64], gevEval(kindSf), values, stdDevs, corr)
}

// GevQuantileU is the uncertain form of GevQuantile.
func GevQuantileU(p, loc, scale, shape Measured) (Result, error) {
	return fourU(namesP, GevQuantile[float64], gevQuantileEval, p, loc, scale, shape)
}

// GevQuantilePropagate is the Propagate form of GevQuantile.
func GevQuantilePropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesP, GevQuantile[float64], gevQuantileEval, values, stdDevs, corr)
}

// GpdPdfU is the uncertain form of GpdPdf.
func GpdPdfU(x, loc, scale, shape Measured) (Result, error) {
	return fourU(namesX, GpdPdf[float64], gpdEval(kindPdf), x, loc, scale, shape)
}

// GpdPdfPropagate is the Propagate form of GpdPdf.
func GpdPdfPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesX, GpdPdf[float64], gpdEval(kindPdf), values, stdDevs, corr)
}

// GpdLnPdfU is the uncertain form of GpdLnPdf.
func GpdLnPdfU(x, loc, scale, shape Measured) (Result, error) {
	return fourU(namesX, GpdLnPdf[float64], gpdEval(kindLnPdf), x, loc, scale, shape)
}

// GpdLnPdfPropagate is the Propagate form of GpdLnPdf.
func GpdLnPdfPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesX, GpdLnPdf[float64], gpdEval(kindLnPdf), values, stdDevs, corr)
}

// GpdCdfU is the uncertain form of GpdCdf.
func GpdCdfU(x, loc, scale, shape Measured) (Result, error) {
	return fourU(namesX, GpdCdf[float64], gpdEval(kindCdf), x, loc, scale, shape)
}

// GpdCdfPropagate is the Propagate form of GpdCdf.
func GpdCdfPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesX, GpdCdf[float64], gpdEval(kindCdf), values, stdDevs, corr)
}

// GpdSfU is the uncertain form of GpdSf.
func GpdSfU(x, loc, scale, shape Measured) (Result, error) {
	return fourU(namesX, GpdSf[float64], gpdEval(kindSf), x, loc, scale, shape)
}

// GpdSfPropagate is the Propagate form of GpdSf.
func GpdSfPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesX, GpdSf[float64], gpdEval(kindSf), values, stdDevs, corr)
}

// GpdQuantileU is the uncertain form of GpdQuantile.
func GpdQuantileU(p, loc, scale, shape Measured) (Result, error) {
	return fourU(namesP, GpdQuantile[float64], gpdQuantileEval, p, loc, scale, shape)
}

// GpdQuantilePropagate is the Propagate form of GpdQuantile.
func GpdQuantilePropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return fourPropagate(namesP, GpdQuantile[float64], gpdQuantileEval, values, stdDevs, corr)
}
