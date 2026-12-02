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
	"unsafe"

	extreme "github.com/ricemath/ricemath-extreme-rust/go"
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
	if err := fail(f(&out, &d), &d); err != nil {
		var zero R
		return zero, err
	}
	return conv(out), nil
}

func dp64(s []float64) *C.double {
	if s == nil {
		s = []float64{}
	}
	return (*C.double)(unsafe.SliceData(s)) //nolint:gosec // slice data pointer for the C call; C only reads it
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

func GevPdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_pdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GevLnPdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_ln_pdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GevCdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_cdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GevSf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_sf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GevQuantile(p, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_quantile(C.double(p), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GevMean(loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_mean(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GevVariance(loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_variance(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GevLMoments(loc, scale, shape float64) (extreme.LMoments[float64], error) {
	return call(l64, func(o *C.rm_extreme_l_moments, d *detail) C.int32_t {
		return C.rm_extreme_gev_l_moments(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GevFitPwm(data []float64) (extreme.Params[float64], error) {
	return call(p64, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gev_fit_pwm(dp64(data), C.size_t(len(data)), o, d)
	})
}

func GevFitMle(data []float64) (extreme.Params[float64], error) {
	return call(p64, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gev_fit_mle(dp64(data), C.size_t(len(data)), o, d)
	})
}

func GpdPdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_pdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GpdLnPdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_ln_pdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GpdCdf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_cdf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GpdSf(x, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_sf(C.double(x), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GpdQuantile(p, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_quantile(C.double(p), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GpdMean(loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_mean(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GpdVariance(loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_variance(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GpdLMoments(loc, scale, shape float64) (extreme.LMoments[float64], error) {
	return call(l64, func(o *C.rm_extreme_l_moments, d *detail) C.int32_t {
		return C.rm_extreme_gpd_l_moments(C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GpdFitPwm(data []float64) (extreme.Params[float64], error) {
	return call(p64, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_pwm(dp64(data), C.size_t(len(data)), o, d)
	})
}

func GpdFitMle(data []float64) (extreme.Params[float64], error) {
	return call(p64, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_mle(dp64(data), C.size_t(len(data)), o, d)
	})
}

func SampleLMoments(data []float64) (extreme.LMoments[float64], error) {
	return call(l64, func(o *C.rm_extreme_l_moments, d *detail) C.int32_t {
		return C.rm_extreme_sample_l_moments(dp64(data), C.size_t(len(data)), o, d)
	})
}

func MeanExcess(data []float64, threshold float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_mean_excess(dp64(data), C.size_t(len(data)), C.double(threshold), o, d)
	})
}

func GpdFitPwm(data []float64, threshold float64) (extreme.Params[float64], error) {
	return call(p64, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_pwm(dp64(data), C.size_t(len(data)), C.double(threshold), o, d)
	})
}

func GpdFitMle(data []float64, threshold float64) (extreme.Params[float64], error) {
	return call(p64, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_mle(dp64(data), C.size_t(len(data)), C.double(threshold), o, d)
	})
}

func GevLogLikelihood(data []float64, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_log_likelihood(dp64(data), C.size_t(len(data)), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GpdLogLikelihood(data []float64, threshold, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_log_likelihood(dp64(data), C.size_t(len(data)), C.double(threshold), C.double(scale), C.double(shape), o, d)
	})
}

func GevReturnLevel(period, loc, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level(C.double(period), C.double(loc), C.double(scale), C.double(shape), o, d)
	})
}

func GpdReturnLevel(period, rate, threshold, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level(C.double(period), C.double(rate), C.double(threshold), C.double(scale), C.double(shape), o, d)
	})
}

func GpdMeanExcess(level, threshold, scale, shape float64) (float64, error) {
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_mean_excess(C.double(level), C.double(threshold), C.double(scale), C.double(shape), o, d)
	})
}

func GevReturnLevelGradient(period, loc, scale, shape float64) ([3]float64, error) {
	return call(g64, func(o *[3]C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level_gradient(C.double(period), C.double(loc), C.double(scale), C.double(shape), &o[0], &o[1], &o[2], d)
	})
}

func GpdReturnLevelGradient(period, rate, threshold, scale, shape float64) ([3]float64, error) {
	return call(g64, func(o *[3]C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level_gradient(C.double(period), C.double(rate), C.double(threshold), C.double(scale), C.double(shape), &o[0], &o[1], &o[2], d)
	})
}

func GevReturnLevelVariance(period, loc, scale, shape float64, cov [3][3]float64) (float64, error) {
	c := cov64(cov)
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level_variance(C.double(period), C.double(loc), C.double(scale), C.double(shape), &c[0], o, d)
	})
}

func GpdReturnLevelVariance(period, rate, threshold, scale, shape float64, cov [3][3]float64) (float64, error) {
	c := cov64(cov)
	return call(s64, func(o *C.double, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level_variance(C.double(period), C.double(rate), C.double(threshold), C.double(scale), C.double(shape), &c[0], o, d)
	})
}

func dp32(s []float32) *C.float {
	if s == nil {
		s = []float32{}
	}
	return (*C.float)(unsafe.SliceData(s)) //nolint:gosec // slice data pointer for the C call; C only reads it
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

func GevPdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_pdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GevLnPdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_ln_pdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GevCdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_cdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GevSfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_sf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GevQuantileF32(p, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_quantile_f32(C.float(p), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GevMeanF32(loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_mean_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GevVarianceF32(loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_variance_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GevLMomentsF32(loc, scale, shape float32) (extreme.LMoments[float32], error) {
	return call(l32, func(o *C.rm_extreme_l_moments, d *detail) C.int32_t {
		return C.rm_extreme_gev_l_moments_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GevFitPwmF32(data []float32) (extreme.Params[float32], error) {
	return call(p32, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gev_fit_pwm_f32(dp32(data), C.size_t(len(data)), o, d)
	})
}

func GevFitMleF32(data []float32) (extreme.Params[float32], error) {
	return call(p32, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gev_fit_mle_f32(dp32(data), C.size_t(len(data)), o, d)
	})
}

func GpdPdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_pdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GpdLnPdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_ln_pdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GpdCdfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_cdf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GpdSfF32(x, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_sf_f32(C.float(x), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GpdQuantileF32(p, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_quantile_f32(C.float(p), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GpdMeanF32(loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_mean_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GpdVarianceF32(loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_variance_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GpdLMomentsF32(loc, scale, shape float32) (extreme.LMoments[float32], error) {
	return call(l32, func(o *C.rm_extreme_l_moments, d *detail) C.int32_t {
		return C.rm_extreme_gpd_l_moments_f32(C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GpdFitPwmF32(data []float32) (extreme.Params[float32], error) {
	return call(p32, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_pwm_f32(dp32(data), C.size_t(len(data)), o, d)
	})
}

func GpdFitMleF32(data []float32) (extreme.Params[float32], error) {
	return call(p32, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_mle_f32(dp32(data), C.size_t(len(data)), o, d)
	})
}

func SampleLMomentsF32(data []float32) (extreme.LMoments[float32], error) {
	return call(l32, func(o *C.rm_extreme_l_moments, d *detail) C.int32_t {
		return C.rm_extreme_sample_l_moments_f32(dp32(data), C.size_t(len(data)), o, d)
	})
}

func MeanExcessF32(data []float32, threshold float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_mean_excess_f32(dp32(data), C.size_t(len(data)), C.float(threshold), o, d)
	})
}

func GpdFitPwmF32(data []float32, threshold float32) (extreme.Params[float32], error) {
	return call(p32, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_pwm_f32(dp32(data), C.size_t(len(data)), C.float(threshold), o, d)
	})
}

func GpdFitMleF32(data []float32, threshold float32) (extreme.Params[float32], error) {
	return call(p32, func(o *C.rm_extreme_params, d *detail) C.int32_t {
		return C.rm_extreme_gpd_fit_mle_f32(dp32(data), C.size_t(len(data)), C.float(threshold), o, d)
	})
}

func GevLogLikelihoodF32(data []float32, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_log_likelihood_f32(dp32(data), C.size_t(len(data)), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GpdLogLikelihoodF32(data []float32, threshold, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_log_likelihood_f32(dp32(data), C.size_t(len(data)), C.float(threshold), C.float(scale), C.float(shape), o, d)
	})
}

func GevReturnLevelF32(period, loc, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level_f32(C.float(period), C.float(loc), C.float(scale), C.float(shape), o, d)
	})
}

func GpdReturnLevelF32(period, rate, threshold, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level_f32(C.float(period), C.float(rate), C.float(threshold), C.float(scale), C.float(shape), o, d)
	})
}

func GpdMeanExcessF32(level, threshold, scale, shape float32) (float32, error) {
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_mean_excess_f32(C.float(level), C.float(threshold), C.float(scale), C.float(shape), o, d)
	})
}

func GevReturnLevelGradientF32(period, loc, scale, shape float32) ([3]float32, error) {
	return call(g32, func(o *[3]C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level_gradient_f32(C.float(period), C.float(loc), C.float(scale), C.float(shape), &o[0], &o[1], &o[2], d)
	})
}

func GpdReturnLevelGradientF32(period, rate, threshold, scale, shape float32) ([3]float32, error) {
	return call(g32, func(o *[3]C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level_gradient_f32(C.float(period), C.float(rate), C.float(threshold), C.float(scale), C.float(shape), &o[0], &o[1], &o[2], d)
	})
}

func GevReturnLevelVarianceF32(period, loc, scale, shape float32, cov [3][3]float32) (float32, error) {
	c := cov32(cov)
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gev_return_level_variance_f32(C.float(period), C.float(loc), C.float(scale), C.float(shape), &c[0], o, d)
	})
}

func GpdReturnLevelVarianceF32(period, rate, threshold, scale, shape float32, cov [3][3]float32) (float32, error) {
	c := cov32(cov)
	return call(s32, func(o *C.float, d *detail) C.int32_t {
		return C.rm_extreme_gpd_return_level_variance_f32(C.float(period), C.float(rate), C.float(threshold), C.float(scale), C.float(shape), &c[0], o, d)
	})
}
