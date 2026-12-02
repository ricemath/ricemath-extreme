// GEV maximum likelihood: fixture routes O/X, errors and independent properties.
package extreme

import (
	"errors"
	"math"
	"slices"
	"strings"
	"testing"
)

func TestGevFitMleReplay(t *testing.T) { replayGevMle[float64](t); replayGevMle[float32](t) }
func replayGevMle[T Float](t *testing.T) {
	t.Helper()
	r := replayData[T, Params[T]](t, "gev_fit_mle", GevFitMle[T])
	t.Logf("gev_fit_mle: %+v", r)
	require(t, r.rows == 24 && r.errorRows == 9, r)
	require(t, len(read("samples.tsv", 3).Rows) == 698, "sample count")
}

func gevMleLikelihood(t *testing.T, data []float64, p Params[float64]) float64 {
	t.Helper()
	sum := 0.0
	for _, x := range data {
		v, e := GevLnPdf(x, p.Loc, p.Scale, p.Shape)
		require(t, e == nil, e)
		sum += v
	}
	return sum
}

func TestGevFitMleOrderAffineAndLikelihood(t *testing.T) {
	for name, data := range samples() {
		if !strings.HasPrefix(name, "gev_") {
			continue
		}
		fit, e := GevFitMle(data)
		require(t, e == nil, name, e)
		rev := slices.Clone(data)
		slices.Reverse(rev)
		other, e := GevFitMle(rev)
		require(t, e == nil, name, e)
		checkGevMleAffine(t, fit, other, 0, 1)
		for _, transform := range [][2]float64{{100, 1}, {0, 3}, {100, 3}} {
			shift, scale := transform[0], transform[1]
			moved := make([]float64, len(data))
			for i, x := range data {
				moved[i] = shift + scale*x
			}
			result, e := GevFitMle(moved)
			require(t, e == nil, name, e)
			checkGevMleAffine(t, fit, result, shift, scale)
		}
		pwm, e := GevFitPwm(data)
		require(t, e == nil, e)
		require(t, gevMleLikelihood(t, data, fit) >= gevMleLikelihood(t, data, pwm), name)
		for coordinate := range 3 {
			unit := choose(coordinate == 0, fit.Scale, 1.0)
			step := 1e-5 * unit
			perturb := func(sign float64) float64 {
				p := fit
				switch coordinate {
				case 0:
					p.Loc += sign * step
				case 1:
					p.Scale *= math.Exp(sign * step)
				default:
					p.Shape += sign * step
				}
				return gevMleLikelihood(t, data, p)
			}
			score := (perturb(1) - perturb(-1)) / (2 * step)
			require(t, math.Abs(score)*unit < 1e-5, name, coordinate, score)
		}
	}
}

func checkGevMleAffine(t *testing.T, p, q Params[float64], shift, scale float64) {
	t.Helper()
	for _, pair := range [][2]float64{{q.Loc, shift + scale*p.Loc}, {q.Scale, scale * p.Scale}} {
		near(t, pair[0], pair[1], 1e-10*math.Max(math.Max(math.Abs(pair[0]), math.Abs(pair[1])), 1e-10))
	}
	require(t, math.Abs(q.Shape-p.Shape) < 1e-10, p, q)
}

func TestGevFitMleInvalidAndConstantData(t *testing.T) {
	gevMleInvalid[float64](t)
	gevMleInvalid[float32](t)
}

func gevMleInvalid[T Float](t *testing.T) {
	t.Helper()
	for _, data := range [][]T{nil, {1, 2}, {1, T(math.NaN()), 3}, {1, 2, T(math.Inf(1))}} {
		_, e := GevFitMle(data)
		var bad *InvalidInputError
		require(t, errors.As(e, &bad) && bad.Name == "data", data, e)
	}
	_, e := GevFitMle([]T{2, 2, 2, 2})
	var bad *NoValueError
	require(t, errors.As(e, &bad), e)
}
