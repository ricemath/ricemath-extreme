package extreme

import "math"

// Measured is a value with a standard deviation. A StdDev of 0 is an exact input.
// StdDev must be finite and not negative; NewMeasured checks it.
type Measured struct{ Value, StdDev float64 }

// NewMeasured returns a Measured, or a *BadStdDevError when sd is negative, infinite or NaN.
func NewMeasured(value, sd float64) (Measured, error) {
	if !(sd >= 0) || math.IsInf(sd, 0) {
		return Measured{}, &BadStdDevError{}
	}
	return Measured{Value: value, StdDev: sd}, nil
}

// Exact returns a Measured with StdDev 0.
func Exact(value float64) Measured { return Measured{Value: value} }

// BadStdDevError reports a negative, infinite or NaN std_dev. Input names the input, or is empty.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is ErrInvalidInput.
func (e *BadStdDevError) Is(target error) bool { return target == ErrInvalidInput }

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrInvalidInput }

// UnavailableError reports an output that has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// WarningKind is the kind of a Warning.
type WarningKind string

// WarnNearLimit marks that an input is within 2 standard deviations of its range, or a seam is near.
const WarnNearLimit WarningKind = "near_limit"

// Warning names the input that caused it.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String returns "near_limit: <input>".
func (w Warning) String() string { return string(w.Kind) + ": " + w.Input }

// Result is one output with its standard deviation and gradient.
// When Err is not nil, StdDev is NaN, Gradient is nil, and Value is the plain result
// (NaN if the plain call failed).
type Result struct {
	Value, StdDev float64
	Warning       *Warning
	Gradient      []float64
	Err           error
}

// Seam is a place where the function or its slope jumps. W is the signed distance to the seam
// in the branch quantity, WGrad the gradient of W. GA and GB are the complete gradients of the
// two sides (GB nil: no usable gradient). Step is the size of the jump.
type Seam struct {
	Input  string
	W      float64
	WGrad  []float64
	GA, GB []float64
	Step   float64
	Reason string
}

// Eval is the first-order data of one output at a point: gradient G, the range [low, high] of
// each input, and the seams.
type Eval struct {
	G     []float64
	Lim   [][2]float64
	Seams []Seam
}

// Output describes one output: the plain call and the evaluation of its derivatives.
type Output struct {
	Plain func(v []float64) (float64, error)
	Eval  func(v []float64) Eval
}

// NoLimit is the range of an input without bounds.
var NoLimit = [2]float64{math.Inf(-1), math.Inf(1)}

func checkCorrelation(r [][]float64, n int) error {
	bad := func(s string) error { return &BadCorrelationError{Reason: s} }
	if len(r) != n {
		return bad("has the wrong size")
	}
	for i := range r {
		if len(r[i]) != n {
			return bad("has the wrong size")
		}
	}
	for i := 0; i < n; i++ {
		if r[i][i] != 1 {
			return bad("has a diagonal other than 1")
		}
		for j := 0; j < i; j++ {
			if r[i][j] != r[j][i] || math.IsNaN(r[i][j]) || math.Abs(r[i][j]) > 1 {
				return bad("is not symmetric or has an entry outside -1 to 1")
			}
		}
	}
	const tol = 1e-12
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := r[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -tol {
			return bad("is not positive semidefinite")
		}
		piv := 0.0
		if d > tol {
			piv = math.Sqrt(d)
		}
		l[j][j] = piv
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			if piv == 0 {
				if math.Abs(s) > 1e-9 {
					return bad("is not positive semidefinite")
				}
			} else {
				l[i][j] = s / piv
			}
		}
	}
	return nil
}

// ValidateMeasured checks the standard deviations (error *BadStdDevError naming the input) and
// the correlation matrix (nil means identity).
func ValidateMeasured(names []string, in []Measured, corr [][]float64) error {
	for i, m := range in {
		if !(m.StdDev >= 0) || math.IsInf(m.StdDev, 0) {
			name := ""
			if i < len(names) {
				name = names[i]
			}
			return &BadStdDevError{Input: name}
		}
	}
	if corr != nil {
		return checkCorrelation(corr, len(in))
	}
	return nil
}

// StdDevOf returns sqrt(sum_ij g_i g_j u_i u_j r_ij); exact inputs contribute zero.
// A nil corr is the identity matrix.
func StdDevOf(g, sd []float64, corr [][]float64) float64 {
	v := 0.0
	for i := range g {
		if sd[i] == 0 {
			continue
		}
		for j := range g {
			if sd[j] == 0 {
				continue
			}
			r := 0.0
			switch {
			case corr != nil:
				r = corr[i][j]
			case i == j:
				r = 1
			}
			v += g[i] * g[j] * sd[i] * sd[j] * r
		}
	}
	if v > 0 {
		return math.Sqrt(v)
	}
	return 0
}

func allFinite(gs ...[]float64) bool {
	for _, g := range gs {
		for _, x := range g {
			if math.IsNaN(x) || math.IsInf(x, 0) {
				return false
			}
		}
	}
	return true
}

func failed(value float64, err error) Result {
	return Result{Value: value, StdDev: math.NaN(), Err: err}
}

// Propagate runs first-order propagation for each output. A bad input or matrix gives a nil
// slice and an error. An output with a plain-call error or no correct standard deviation has
// Err set and StdDev NaN; the other outputs stay available. When no output remains, the call
// also returns the error of the first output.
func Propagate(names []string, in []Measured, corr [][]float64, outs []Output) ([]Result, error) {
	if err := ValidateMeasured(names, in, corr); err != nil {
		return nil, err
	}
	n := len(in)
	v := make([]float64, n)
	sd := make([]float64, n)
	for i, m := range in {
		v[i], sd[i] = m.Value, m.StdDev
	}
	res := make([]Result, len(outs))
	var firstErr error
	ok := 0
	for k, o := range outs {
		res[k] = propagateOne(names, v, sd, corr, o)
		if res[k].Err == nil {
			ok++
		} else if firstErr == nil {
			firstErr = res[k].Err
		}
	}
	if ok == 0 && len(outs) > 0 {
		return res, firstErr
	}
	return res, nil
}

func rangeWarning(names []string, v, sd []float64, lim [][2]float64) *Warning {
	for i := 0; i < len(v) && i < len(lim); i++ {
		if sd[i] > 0 && (v[i]-2*sd[i] <= lim[i][0] || v[i]+2*sd[i] >= lim[i][1]) {
			return &Warning{Kind: WarnNearLimit, Input: names[i]}
		}
	}
	return nil
}

// nearSeam returns the seam within 2 standard deviations and how many there are.
func nearSeam(seams []Seam, sd []float64, corr [][]float64) (*Seam, int) {
	var near *Seam
	count := 0
	for i := range seams {
		s := &seams[i]
		sdw := StdDevOf(s.WGrad, sd, corr)
		if sdw > 0 && math.Abs(s.W) <= 2*sdw {
			near = s
			count++
		}
	}
	return near, count
}

// seamStdDev compares both complete sides of s and returns the larger standard deviation plus
// the step, and that side's gradient scaled by the same factor. ok is false when the jump is
// too large or a side has no gradient.
func seamStdDev(s *Seam, sd []float64, corr [][]float64) (std float64, grad []float64, ok bool) {
	if s.GB == nil || !allFinite(s.GA, s.GB) {
		return 0, nil, false
	}
	ua, ub := StdDevOf(s.GA, sd, corr), StdDevOf(s.GB, sd, corr)
	u, gsel := ua, s.GA
	if ub > ua {
		u, gsel = ub, s.GB
	}
	if math.IsNaN(s.Step) || math.IsInf(s.Step, 0) || s.Step > 0.01*u {
		return 0, nil, false
	}
	std = u + s.Step
	grad = append([]float64(nil), gsel...)
	if u > 0 {
		for i := range grad {
			grad[i] *= std / u
		}
	}
	return std, grad, true
}

func propagateOne(names []string, v, sd []float64, corr [][]float64, o Output) Result {
	value, err := o.Plain(v)
	if err != nil {
		return failed(math.NaN(), err)
	}
	unavail := func(reason string) Result { return failed(value, &UnavailableError{Reason: reason}) }
	e := o.Eval(v)
	g := append([]float64(nil), e.G...)
	for i := range v {
		if math.IsNaN(g[i]) || math.IsInf(g[i], 0) {
			if sd[i] > 0 {
				return unavail("the slope in " + names[i] + " is infinite or has no single value here")
			}
			g[i] = 0
		}
	}
	near, count := nearSeam(e.Seams, sd, corr)
	if count > 1 {
		return unavail("two seams are within 2 standard deviations")
	}
	if near == nil {
		w := rangeWarning(names, v, sd, e.Lim)
		return Result{Value: value, StdDev: StdDevOf(g, sd, corr), Warning: w, Gradient: g}
	}
	std, gout, ok := seamStdDev(near, sd, corr)
	if !ok {
		return unavail(near.Reason)
	}
	w := &Warning{Kind: WarnNearLimit, Input: near.Input}
	return Result{Value: value, StdDev: std, Warning: w, Gradient: gout}
}
