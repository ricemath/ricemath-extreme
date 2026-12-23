/* Optional measured types and shared support for the uncertain calls. Hand written. */
#ifndef RICEMATH_EXTREME_UNCERTAIN_H
#define RICEMATH_EXTREME_UNCERTAIN_H
#include "ricemath_extreme.h"
#ifdef __cplusplus
extern "C" {
#endif
/*
 * A call that reports a note returns status 0: callers must inspect note.
 * note: 0 is nothing to report; else kind + 256 * (input position + 1).
 * Kind 1 near_limit; kind 2 unavailable (value and std_dev are NaN).
 * Kind alone is a seam with no named input.
 * std_dev of an input must be finite and not negative. Otherwise the call
 * returns error kind 7 (RM_EXTREME_INVALID_STD_DEV; rm_extreme_error_kind_name keeps its text "unknown" for it)
 * with the position of the input and the field name std_dev, and writes
 * no output.
 * rm_extreme_note_text returns static text; do not free it.
 */
#define RM_EXTREME_INVALID_STD_DEV 7
#define RM_EXTREME_NOTE_NEAR_LIMIT 1
#define RM_EXTREME_NOTE_UNAVAILABLE 2
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
const char *rm_extreme_note_text(int32_t note);
/* BEGIN GENERATED measured calls: tools/gen_capi_uncertain.py */
int32_t rm_extreme_gev_pdf_u(rm_measured x, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_pdf_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_pdf_f32_u(rm_measured_f32 x, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_pdf_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_ln_pdf_u(rm_measured x, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_ln_pdf_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_ln_pdf_f32_u(rm_measured_f32 x, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_ln_pdf_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_cdf_u(rm_measured x, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_cdf_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_cdf_f32_u(rm_measured_f32 x, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_cdf_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_sf_u(rm_measured x, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_sf_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_sf_f32_u(rm_measured_f32 x, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_sf_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_quantile_u(rm_measured p, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_quantile_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_quantile_f32_u(rm_measured_f32 p, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_quantile_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_pdf_u(rm_measured x, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_pdf_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_pdf_f32_u(rm_measured_f32 x, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_pdf_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_ln_pdf_u(rm_measured x, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_ln_pdf_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_ln_pdf_f32_u(rm_measured_f32 x, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_ln_pdf_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_cdf_u(rm_measured x, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_cdf_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_cdf_f32_u(rm_measured_f32 x, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_cdf_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_sf_u(rm_measured x, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_sf_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_sf_f32_u(rm_measured_f32 x, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_sf_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_quantile_u(rm_measured p, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_quantile_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_quantile_f32_u(rm_measured_f32 p, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_quantile_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_mean_u(rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_mean_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_mean_f32_u(rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_mean_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_variance_u(rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_variance_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_variance_f32_u(rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_variance_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_mean_u(rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_mean_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_mean_f32_u(rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_mean_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_variance_u(rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_variance_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_variance_f32_u(rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_variance_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_l_kurtosis_u(rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_l_kurtosis_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_l_kurtosis_f32_u(rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_l_kurtosis_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_l_kurtosis_u(rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_l_kurtosis_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_l_kurtosis_f32_u(rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_l_kurtosis_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_level_u(rm_measured period, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_level_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_level_f32_u(rm_measured_f32 period, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_level_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_level_u(rm_measured period, rm_measured rate, rm_measured threshold, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_level_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_level_f32_u(rm_measured_f32 period, rm_measured_f32 rate, rm_measured_f32 threshold, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_level_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_period_u(rm_measured level, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_period_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_period_f32_u(rm_measured_f32 level, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_period_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_period_u(rm_measured level, rm_measured rate, rm_measured threshold, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_period_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_period_f32_u(rm_measured_f32 level, rm_measured_f32 rate, rm_measured_f32 threshold, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_period_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_mean_excess_u(rm_measured level, rm_measured threshold, rm_measured scale, rm_measured shape, rm_measured_out *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_mean_excess_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_mean_excess_f32_u(rm_measured_f32 level, rm_measured_f32 threshold, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_mean_excess_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_l_moments_u(rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out_l1, rm_measured_out *out_l2, rm_measured_out *out_l3, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_l_moments_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out_l1, rm_measured_out *out_l2, rm_measured_out *out_l3, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_l_moments_f32_u(rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out_l1, rm_measured_out_f32 *out_l2, rm_measured_out_f32 *out_l3, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_l_moments_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out_l1, rm_measured_out_f32 *out_l2, rm_measured_out_f32 *out_l3, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_l_moments_u(rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out_l1, rm_measured_out *out_l2, rm_measured_out *out_l3, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_l_moments_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out_l1, rm_measured_out *out_l2, rm_measured_out *out_l3, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_l_moments_f32_u(rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out_l1, rm_measured_out_f32 *out_l2, rm_measured_out_f32 *out_l3, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_l_moments_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out_l1, rm_measured_out_f32 *out_l2, rm_measured_out_f32 *out_l3, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_level_gradient_u(rm_measured period, rm_measured loc, rm_measured scale, rm_measured shape, rm_measured_out *out_loc, rm_measured_out *out_scale, rm_measured_out *out_shape, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_level_gradient_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out_loc, rm_measured_out *out_scale, rm_measured_out *out_shape, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_level_gradient_f32_u(rm_measured_f32 period, rm_measured_f32 loc, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out_loc, rm_measured_out_f32 *out_scale, rm_measured_out_f32 *out_shape, rm_extreme_error_detail *detail);
int32_t rm_extreme_gev_return_level_gradient_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out_loc, rm_measured_out_f32 *out_scale, rm_measured_out_f32 *out_shape, float *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_level_gradient_u(rm_measured period, rm_measured rate, rm_measured threshold, rm_measured scale, rm_measured shape, rm_measured_out *out_rate, rm_measured_out *out_scale, rm_measured_out *out_shape, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_level_gradient_propagate(const double *value, const double *std_dev, const double *correlation, rm_measured_out *out_rate, rm_measured_out *out_scale, rm_measured_out *out_shape, double *out_grad, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_level_gradient_f32_u(rm_measured_f32 period, rm_measured_f32 rate, rm_measured_f32 threshold, rm_measured_f32 scale, rm_measured_f32 shape, rm_measured_out_f32 *out_rate, rm_measured_out_f32 *out_scale, rm_measured_out_f32 *out_shape, rm_extreme_error_detail *detail);
int32_t rm_extreme_gpd_return_level_gradient_f32_propagate(const float *value, const float *std_dev, const double *correlation, rm_measured_out_f32 *out_rate, rm_measured_out_f32 *out_scale, rm_measured_out_f32 *out_shape, float *out_grad, rm_extreme_error_detail *detail);
/* END GENERATED measured calls */
#ifdef __cplusplus
}
#endif
#endif
