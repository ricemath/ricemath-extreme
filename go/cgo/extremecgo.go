//go:build cgo

package extremecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_extreme_capi.a -ldl -lpthread -lm
#include "ricemath_extreme.h"
*/
import "C"

import (
	"fmt"

	extreme "github.com/ricemath/ricemath-extreme-rust/go"
)

var (
	empty64 [1]C.double
	empty32 [1]C.float
)

type detail = C.rm_extreme_error_detail

// fail maps a C status and its error record to an error of package extreme.
func fail(code C.int32_t, d *detail) error {
	field, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	position := int(code>>8) - 1
	switch C.rm_extreme_error_kind(code) {
	case C.RM_EXTREME_OK:
		return nil
	case C.RM_EXTREME_INVALID_INPUT:
		if field == "" {
			field = fmt.Sprintf("parameter %d", position)
		}
		return &extreme.InvalidInputError{Name: field, Reason: reason}
	case C.RM_EXTREME_NO_VALUE:
		return &extreme.NoValueError{Reason: reason}
	case C.RM_EXTREME_NO_CONVERGENCE:
		return &extreme.NoConvergenceError{Reason: reason}
	}
	return fmt.Errorf("extremecgo: %s (code %d, parameter %d): %s",
		C.GoString(C.rm_extreme_error_kind_name(code)), int(code), position, reason)
}

// call runs one C function with its own output and error record.
func call[O, R any](conv func(O) R, f func(*O, *detail) C.int32_t) (R, error) {
	var out O
	var d detail
	code := f(&out, &d)
	if err := fail(code, &d); err != nil {
		var zero R
		return zero, err
	}
	return conv(out), nil
}

func dp64(s []float64) *C.double {
	if len(s) == 0 {
		return &empty64[0] // non-null pointer for an empty sample
	}
	return (*C.double)(&s[0])
}
func s64(v C.double) float64 { return float64(v) }
func p64(v C.rm_extreme_params) extreme.Params[float64] {
	return extreme.Params[float64]{Loc: float64(v.loc), Scale: float64(v.scale), Shape: float64(v.shape)}
}

func l64(v C.rm_extreme_l_moments) extreme.LMoments[float64] {
	return extreme.LMoments[float64]{L1: float64(v.l1), L2: float64(v.l2), L3: float64(v.l3), T3: float64(v.t3)}
}

func g64(v [3]C.double) [3]float64 { return [3]float64{float64(v[0]), float64(v[1]), float64(v[2])} }

func cov64(c [3][3]float64) (o [9]C.double) {
	for i := range o {
		o[i] = C.double(c[i/3][i%3])
	}
	return o
}

// GevPdf returns the GEV probability density through Rust in float64.
func GevPdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_pdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GevLnPdf returns the GEV log probability density through Rust in float64.
func GevLnPdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_ln_pdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GevCdf returns the GEV cumulative distribution probability through Rust in float64.
func GevCdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_cdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GevSf returns the GEV survival probability through Rust in float64.
func GevSf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_sf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GevQuantile returns the GEV quantile at probability p through Rust in float64.
func GevQuantile(p, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_quantile(C.double(p), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GevMean returns the GEV mean through Rust in float64.
func GevMean(loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_mean(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GevVariance returns the GEV variance through Rust in float64.
func GevVariance(loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_variance(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GevLMoments returns the GEV distribution L-moments through Rust in float64.
func GevLMoments(loc, scale, shape float64) (extreme.LMoments[float64], error) {
	return call(l64, func(o *C.rm_extreme_l_moments, d *detail) C.int32_t {
		return C.rm_extreme_gev_l_moments(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GevFitPwm fits GEV parameters to sorted data by probability-weighted moments through Rust in float64.
func GevFitPwm(data []float64) (extreme.Params[float64], error) {
	return call(p64, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gev_fit_pwm(dp64(data), C.size_t(len(data)), o, d)
	})
}

// GevFitMle fits GEV parameters by maximum likelihood through Rust in float64.
func GevFitMle(data []float64) (extreme.Params[float64], error) {
	return call(p64, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gev_fit_mle(dp64(data), C.size_t(len(data)), o, d)
	})
}

// GpdPdf returns the GPD probability density through Rust in float64.
func GpdPdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_pdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GpdLnPdf returns the GPD log probability density through Rust in float64.
func GpdLnPdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_ln_pdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GpdCdf returns the GPD cumulative distribution probability through Rust in float64.
func GpdCdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_cdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GpdSf returns the GPD survival probability through Rust in float64.
func GpdSf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_sf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GpdQuantile returns the GPD quantile at probability p through Rust in float64.
func GpdQuantile(p, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_quantile(C.double(p), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GpdMean returns the GPD mean through Rust in float64.
func GpdMean(loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_mean(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GpdVariance returns the GPD variance through Rust in float64.
func GpdVariance(loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_variance(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GpdLMoments returns the GPD distribution L-moments through Rust in float64.
func GpdLMoments(loc, scale, shape float64) (extreme.LMoments[float64], error) {
	return call(l64, func(o *C.rm_extreme_l_moments, d *detail) C.int32_t {
		return C.rm_extreme_gpd_l_moments(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// SampleLMoments returns unbiased sample L-moments of sorted data through Rust in float64.
func SampleLMoments(data []float64) (extreme.LMoments[float64], error) {
	return call(l64, func(o *C.rm_extreme_l_moments, d *detail) C.int32_t {
		return C.rm_extreme_sample_l_moments(dp64(data), C.size_t(len(data)), o, d)
	})
}

// MeanExcess returns the sample mean excess above threshold through Rust in float64.
func MeanExcess(data []float64, threshold float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_mean_excess(dp64(data), C.size_t(len(data)), C.double(threshold), o, d)
	})
}

// GpdFitPwm fits GPD parameters to sorted data by probability-weighted moments through Rust in float64.
func GpdFitPwm(data []float64, threshold float64) (extreme.Params[float64], error) {
	return call(p64, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_pwm(dp64(data), C.size_t(len(data)), C.double(threshold), o, d)
	})
}

// GpdFitMle fits GPD parameters by maximum likelihood through Rust in float64.
func GpdFitMle(data []float64, threshold float64) (extreme.Params[float64], error) {
	return call(p64, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_mle(dp64(data), C.size_t(len(data)), C.double(threshold), o, d)
	})
}

// GevLogLikelihood returns the GEV log-likelihood of data through Rust in float64.
func GevLogLikelihood(data []float64, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_log_likelihood(dp64(data), C.size_t(len(data)), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GpdLogLikelihood returns the GPD log-likelihood of data through Rust in float64.
func GpdLogLikelihood(data []float64, threshold, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_log_likelihood(dp64(data), C.size_t(len(data)), C.double(threshold), C.double(scale), C.double(shape), o, d)
	})
}

// GevReturnLevel returns the GEV return level through Rust in float64.
func GevReturnLevel(period, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level(C.double(period), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

// GpdReturnLevel returns the GPD return level through Rust in float64.
func GpdReturnLevel(period, rate, threshold, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level(C.double(period), C.double(rate), C.double(threshold), C.double(scale), C.double(shape), o, d)
	})
}

// GpdMeanExcess returns the GPD mean excess above level through Rust in float64.
func GpdMeanExcess(level, threshold, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_mean_excess(C.double(level), C.double(threshold), C.double(scale), C.double(shape), o, d)
	})
}

// GevReturnLevelGradient returns the GEV return-level gradient through Rust in float64.
func GevReturnLevelGradient(period, loc, scale, shape float64) ([3]float64, error) {
	return call(g64, func(o *[3]C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level_gradient(C.double(period), C.double(loc), C.double(scale), C.double(shape), &o[0], &o[1], &o[2], d)
	})
}

// GpdReturnLevelGradient returns the GPD return-level gradient through Rust in float64.
func GpdReturnLevelGradient(period, rate, threshold, scale, shape float64) ([3]float64, error) {
	return call(g64, func(o *[3]C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level_gradient(C.double(period), C.double(rate), C.double(threshold), C.double(scale), C.double(shape), &o[0], &o[1], &o[2], d)
	})
}

// GevReturnLevelVariance returns the GEV return-level variance for cov through Rust in float64.
func GevReturnLevelVariance(period, loc, scale, shape float64, cov [3][3]float64) (float64, error) {
	c := cov64(cov)
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level_variance(C.double(period), C.double(loc), C.double(scale), C.double(shape), &c[0], o, d)
	})
}

// GpdReturnLevelVariance returns the GPD return-level variance for cov through Rust in float64.
func GpdReturnLevelVariance(period, rate, threshold, scale, shape float64, cov [3][3]float64) (float64, error) {
	c := cov64(cov)
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level_variance(C.double(period), C.double(rate), C.double(threshold), C.double(scale), C.double(shape), &c[0], o, d)
	})
}

func dp32(s []float32) *C.float {
	if len(s) == 0 {
		return &empty32[0] // non-null pointer for an empty sample
	}
	return (*C.float)(&s[0])
}
func s32(v C.float) float32 { return float32(v) }
func p32(v C.rm_extreme_params_f32) extreme.Params[float32] {
	return extreme.Params[float32]{Loc: float32(v.loc), Scale: float32(v.scale), Shape: float32(v.shape)}
}

func l32(v C.rm_extreme_l_moments_f32) extreme.LMoments[float32] {
	return extreme.LMoments[float32]{L1: float32(v.l1), L2: float32(v.l2), L3: float32(v.l3), T3: float32(v.t3)}
}
func g32(v [3]C.float) [3]float32 { return [3]float32{float32(v[0]), float32(v[1]), float32(v[2])} }
func cov32(c [3][3]float32) (o [9]C.float) {
	for i := range o {
		o[i] = C.float(c[i/3][i%3])
	}
	return o
}

// GevPdfF32 returns the GEV probability density through Rust in float32.
func GevPdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_pdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GevLnPdfF32 returns the GEV log probability density through Rust in float32.
func GevLnPdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_ln_pdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GevCdfF32 returns the GEV cumulative distribution probability through Rust in float32.
func GevCdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_cdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GevSfF32 returns the GEV survival probability through Rust in float32.
func GevSfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_sf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GevQuantileF32 returns the GEV quantile at probability p through Rust in float32.
func GevQuantileF32(p, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_quantile_f32(C.float(p), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GevMeanF32 returns the GEV mean through Rust in float32.
func GevMeanF32(loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_mean_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GevVarianceF32 returns the GEV variance through Rust in float32.
func GevVarianceF32(loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_variance_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GevLMomentsF32 returns the GEV distribution L-moments through Rust in float32.
func GevLMomentsF32(loc, scale, shape float32) (extreme.LMoments[float32], error) {
	return call(l32, func(o *C.rm_extreme_l_moments_f32, d *detail) C.int32_t {
		return C.rm_extreme_gev_l_moments_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GevFitPwmF32 fits GEV parameters to sorted data by probability-weighted moments through Rust in float32.
func GevFitPwmF32(data []float32) (extreme.Params[float32], error) {
	return call(p32, func(o *C.rm_extreme_params_f32, d *detail) C.int32_t {
		return C.rm_extreme_gev_fit_pwm_f32(dp32(data), C.size_t(len(data)), o, d)
	})
}

// GevFitMleF32 fits GEV parameters by maximum likelihood through Rust in float32.
func GevFitMleF32(data []float32) (extreme.Params[float32], error) {
	return call(p32, func(o *C.rm_extreme_params_f32, d *detail) C.int32_t {
		return C.rm_extreme_gev_fit_mle_f32(dp32(data), C.size_t(len(data)), o, d)
	})
}

// GpdPdfF32 returns the GPD probability density through Rust in float32.
func GpdPdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_pdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GpdLnPdfF32 returns the GPD log probability density through Rust in float32.
func GpdLnPdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_ln_pdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GpdCdfF32 returns the GPD cumulative distribution probability through Rust in float32.
func GpdCdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_cdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GpdSfF32 returns the GPD survival probability through Rust in float32.
func GpdSfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_sf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GpdQuantileF32 returns the GPD quantile at probability p through Rust in float32.
func GpdQuantileF32(p, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_quantile_f32(C.float(p), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GpdMeanF32 returns the GPD mean through Rust in float32.
func GpdMeanF32(loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_mean_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GpdVarianceF32 returns the GPD variance through Rust in float32.
func GpdVarianceF32(loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_variance_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GpdLMomentsF32 returns the GPD distribution L-moments through Rust in float32.
func GpdLMomentsF32(loc, scale, shape float32) (extreme.LMoments[float32], error) {
	return call(l32, func(o *C.rm_extreme_l_moments_f32, d *detail) C.int32_t {
		return C.rm_extreme_gpd_l_moments_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// SampleLMomentsF32 returns unbiased sample L-moments of sorted data through Rust in float32.
func SampleLMomentsF32(data []float32) (extreme.LMoments[float32], error) {
	return call(l32, func(o *C.rm_extreme_l_moments_f32, d *detail) C.int32_t {
		return C.rm_extreme_sample_l_moments_f32(dp32(data), C.size_t(len(data)), o, d)
	})
}

// MeanExcessF32 returns the sample mean excess above threshold through Rust in float32.
func MeanExcessF32(data []float32, threshold float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_mean_excess_f32(dp32(data), C.size_t(len(data)), C.float(threshold), o, d)
	})
}

// GpdFitPwmF32 fits GPD parameters to sorted data by probability-weighted moments through Rust in float32.
func GpdFitPwmF32(data []float32, threshold float32) (extreme.Params[float32], error) {
	return call(p32, func(o *C.rm_extreme_params_f32, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_pwm_f32(dp32(data), C.size_t(len(data)), C.float(threshold), o, d)
	})
}

// GpdFitMleF32 fits GPD parameters by maximum likelihood through Rust in float32.
func GpdFitMleF32(data []float32, threshold float32) (extreme.Params[float32], error) {
	return call(p32, func(o *C.rm_extreme_params_f32, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_mle_f32(dp32(data), C.size_t(len(data)), C.float(threshold), o, d)
	})
}

// GevLogLikelihoodF32 returns the GEV log-likelihood of data through Rust in float32.
func GevLogLikelihoodF32(data []float32, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_log_likelihood_f32(dp32(data), C.size_t(len(data)), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GpdLogLikelihoodF32 returns the GPD log-likelihood of data through Rust in float32.
func GpdLogLikelihoodF32(data []float32, threshold, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_log_likelihood_f32(dp32(data), C.size_t(len(data)), C.float(threshold), C.float(scale), C.float(shape), o, d)
	})
}

// GevReturnLevelF32 returns the GEV return level through Rust in float32.
func GevReturnLevelF32(period, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level_f32(C.float(period), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

// GpdReturnLevelF32 returns the GPD return level through Rust in float32.
func GpdReturnLevelF32(period, rate, threshold, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level_f32(C.float(period), C.float(rate), C.float(threshold), C.float(scale), C.float(shape), o, d)
	})
}

// GpdMeanExcessF32 returns the GPD mean excess above level through Rust in float32.
func GpdMeanExcessF32(level, threshold, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_mean_excess_f32(C.float(level), C.float(threshold), C.float(scale), C.float(shape), o, d)
	})
}

// GevReturnLevelGradientF32 returns the GEV return-level gradient through Rust in float32.
func GevReturnLevelGradientF32(period, loc, scale, shape float32) ([3]float32, error) {
	return call(g32, func(o *[3]C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level_gradient_f32(C.float(period), C.float(loc), C.float(scale), C.float(shape), &o[0], &o[1], &o[2], d)
	})
}

// GpdReturnLevelGradientF32 returns the GPD return-level gradient through Rust in float32.
func GpdReturnLevelGradientF32(period, rate, threshold, scale, shape float32) ([3]float32, error) {
	return call(g32, func(o *[3]C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level_gradient_f32(C.float(period), C.float(rate), C.float(threshold), C.float(scale), C.float(shape), &o[0], &o[1], &o[2], d)
	})
}

// GevReturnLevelVarianceF32 returns the GEV return-level variance for cov through Rust in float32.
func GevReturnLevelVarianceF32(period, loc, scale, shape float32, cov [3][3]float32) (float32, error) {
	c := cov32(cov)
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level_variance_f32(C.float(period), C.float(loc), C.float(scale), C.float(shape), &c[0], o, d)
	})
}

// GpdReturnLevelVarianceF32 returns the GPD return-level variance for cov through Rust in float32.
func GpdReturnLevelVarianceF32(period, rate, threshold, scale, shape float32, cov [3][3]float32) (float32, error) {
	c := cov32(cov)
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level_variance_f32(C.float(period), C.float(rate), C.float(threshold), C.float(scale), C.float(shape), &c[0], o, d)
	})
}
