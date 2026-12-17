/* Generated from capi/include/ricemath_extreme.h. Do not edit by hand. */
#include <R.h>
#include <Rinternals.h>
#include <string.h>
#include "ricemath_extreme.h"

static double dummy_d[1];
static float dummy_f[1];

static int to_size(double v, size_t *out) {
  if (!(v >= 0.0) || v > 9007199254740991.0 || v != (double)(size_t)v) return 0;
  *out = (size_t)v;
  return 1;
}

static int w_sample_l_moments_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 0) return -1;
  size_t n = na - 0; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  const double *dp = n ? a + 0 : dummy_d;
  rm_extreme_l_moments sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_sample_l_moments(dp, n, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.l1; ov[1] = sv.l2; ov[2] = sv.l3; ov[3] = sv.t3;
  for (int j = 0; j < 4; j++) o[j] = ov[j];
  *no = 4;
  return 0;
}

static int w_sample_l_moments_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 0) return -1;
  size_t n = na - 0; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[0 + j];
  rm_extreme_l_moments_f32 sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_sample_l_moments_f32(dp, n, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.l1; ov[1] = sv.l2; ov[2] = sv.l3; ov[3] = sv.t3;
  for (int j = 0; j < 4; j++) o[j] = ov[j];
  *no = 4;
  return 0;
}

static int w_gev_fit_pwm_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 0) return -1;
  size_t n = na - 0; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  const double *dp = n ? a + 0 : dummy_d;
  rm_extreme_params sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gev_fit_pwm(dp, n, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.loc; ov[1] = sv.scale; ov[2] = sv.shape;
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gev_fit_pwm_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 0) return -1;
  size_t n = na - 0; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[0 + j];
  rm_extreme_params_f32 sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gev_fit_pwm_f32(dp, n, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.loc; ov[1] = sv.scale; ov[2] = sv.shape;
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gpd_fit_pwm_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  const double *dp = n ? a + 1 : dummy_d;
  rm_extreme_params sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gpd_fit_pwm(dp, n, v_threshold, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.loc; ov[1] = sv.scale; ov[2] = sv.shape;
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gpd_fit_pwm_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[1 + j];
  rm_extreme_params_f32 sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gpd_fit_pwm_f32(dp, n, v_threshold, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.loc; ov[1] = sv.scale; ov[2] = sv.shape;
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gev_fit_mle_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 0) return -1;
  size_t n = na - 0; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  const double *dp = n ? a + 0 : dummy_d;
  rm_extreme_params sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gev_fit_mle(dp, n, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.loc; ov[1] = sv.scale; ov[2] = sv.shape;
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gev_fit_mle_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 0) return -1;
  size_t n = na - 0; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[0 + j];
  rm_extreme_params_f32 sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gev_fit_mle_f32(dp, n, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.loc; ov[1] = sv.scale; ov[2] = sv.shape;
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gpd_fit_mle_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  const double *dp = n ? a + 1 : dummy_d;
  rm_extreme_params sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gpd_fit_mle(dp, n, v_threshold, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.loc; ov[1] = sv.scale; ov[2] = sv.shape;
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gpd_fit_mle_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[1 + j];
  rm_extreme_params_f32 sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gpd_fit_mle_f32(dp, n, v_threshold, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.loc; ov[1] = sv.scale; ov[2] = sv.shape;
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gev_log_likelihood_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_loc = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  const double *dp = n ? a + 3 : dummy_d;
  double ov0 = 0;
  rc = (int)rm_extreme_gev_log_likelihood(dp, n, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_log_likelihood_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_loc = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[3 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_log_likelihood_f32(dp, n, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_log_likelihood_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  const double *dp = n ? a + 3 : dummy_d;
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_log_likelihood(dp, n, v_threshold, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_log_likelihood_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[3 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_log_likelihood_f32(dp, n, v_threshold, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_mean_excess_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  const double *dp = n ? a + 1 : dummy_d;
  double ov0 = 0;
  rc = (int)rm_extreme_mean_excess(dp, n, v_threshold, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_mean_excess_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[1 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_mean_excess_f32(dp, n, v_threshold, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_return_level_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_period = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gev_return_level(v_period, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_return_level_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_period = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_return_level_f32(v_period, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_return_level_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 5) return -1;
  size_t n = na - 5; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_period = (double)a[0];
  double v_rate = (double)a[1];
  double v_threshold = (double)a[2];
  double v_scale = (double)a[3];
  double v_shape = (double)a[4];
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_return_level(v_period, v_rate, v_threshold, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_return_level_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 5) return -1;
  size_t n = na - 5; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_period = (float)a[0];
  float v_rate = (float)a[1];
  float v_threshold = (float)a[2];
  float v_scale = (float)a[3];
  float v_shape = (float)a[4];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_return_level_f32(v_period, v_rate, v_threshold, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_mean_excess_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_level = (double)a[0];
  double v_threshold = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_mean_excess(v_level, v_threshold, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_mean_excess_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_level = (float)a[0];
  float v_threshold = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_mean_excess_f32(v_level, v_threshold, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_return_level_gradient_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_period = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double gv[3] = {0, 0, 0};
  rc = (int)rm_extreme_gev_return_level_gradient(v_period, v_loc, v_scale, v_shape, &gv[0], &gv[1], &gv[2], d);
  if (rc != 0) return rc;
  for (int j = 0; j < 3; j++) ov[j] = gv[j];
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gev_return_level_gradient_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_period = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float gv[3] = {0, 0, 0};
  rc = (int)rm_extreme_gev_return_level_gradient_f32(v_period, v_loc, v_scale, v_shape, &gv[0], &gv[1], &gv[2], d);
  if (rc != 0) return rc;
  for (int j = 0; j < 3; j++) ov[j] = gv[j];
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gev_return_level_variance_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 13) return -1;
  size_t n = na - 13; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_period = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  const double *cv = a + 4;
  double ov0 = 0;
  rc = (int)rm_extreme_gev_return_level_variance(v_period, v_loc, v_scale, v_shape, cv, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_return_level_variance_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 13) return -1;
  size_t n = na - 13; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_period = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float cv[9]; for (int j = 0; j < 9; j++) cv[j] = (float)a[4 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_return_level_variance_f32(v_period, v_loc, v_scale, v_shape, cv, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_return_level_gradient_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 5) return -1;
  size_t n = na - 5; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_period = (double)a[0];
  double v_rate = (double)a[1];
  double v_threshold = (double)a[2];
  double v_scale = (double)a[3];
  double v_shape = (double)a[4];
  double gv[3] = {0, 0, 0};
  rc = (int)rm_extreme_gpd_return_level_gradient(v_period, v_rate, v_threshold, v_scale, v_shape, &gv[0], &gv[1], &gv[2], d);
  if (rc != 0) return rc;
  for (int j = 0; j < 3; j++) ov[j] = gv[j];
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gpd_return_level_gradient_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 5) return -1;
  size_t n = na - 5; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_period = (float)a[0];
  float v_rate = (float)a[1];
  float v_threshold = (float)a[2];
  float v_scale = (float)a[3];
  float v_shape = (float)a[4];
  float gv[3] = {0, 0, 0};
  rc = (int)rm_extreme_gpd_return_level_gradient_f32(v_period, v_rate, v_threshold, v_scale, v_shape, &gv[0], &gv[1], &gv[2], d);
  if (rc != 0) return rc;
  for (int j = 0; j < 3; j++) ov[j] = gv[j];
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gpd_return_level_variance_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 14) return -1;
  size_t n = na - 14; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_period = (double)a[0];
  double v_rate = (double)a[1];
  double v_threshold = (double)a[2];
  double v_scale = (double)a[3];
  double v_shape = (double)a[4];
  const double *cv = a + 5;
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_return_level_variance(v_period, v_rate, v_threshold, v_scale, v_shape, cv, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_return_level_variance_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 14) return -1;
  size_t n = na - 14; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_period = (float)a[0];
  float v_rate = (float)a[1];
  float v_threshold = (float)a[2];
  float v_scale = (float)a[3];
  float v_shape = (float)a[4];
  float cv[9]; for (int j = 0; j < 9; j++) cv[j] = (float)a[5 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_return_level_variance_f32(v_period, v_rate, v_threshold, v_scale, v_shape, cv, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_pdf_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_x = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gev_pdf(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_pdf_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_x = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_pdf_f32(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_ln_pdf_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_x = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gev_ln_pdf(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_ln_pdf_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_x = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_ln_pdf_f32(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_cdf_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_x = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gev_cdf(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_cdf_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_x = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_cdf_f32(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_sf_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_x = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gev_sf(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_sf_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_x = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_sf_f32(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_quantile_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_p = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gev_quantile(v_p, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_quantile_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_p = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_quantile_f32(v_p, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_pdf_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_x = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_pdf(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_pdf_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_x = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_pdf_f32(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_ln_pdf_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_x = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_ln_pdf(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_ln_pdf_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_x = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_ln_pdf_f32(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_cdf_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_x = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_cdf(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_cdf_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_x = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_cdf_f32(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_sf_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_x = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_sf(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_sf_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_x = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_sf_f32(v_x, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_quantile_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_p = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_quantile(v_p, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_quantile_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_p = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_quantile_f32(v_p, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_mean_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_loc = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  double ov0 = 0;
  rc = (int)rm_extreme_gev_mean(v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_mean_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_loc = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_mean_f32(v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_variance_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_loc = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  double ov0 = 0;
  rc = (int)rm_extreme_gev_variance(v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_variance_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_loc = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_variance_f32(v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_mean_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_loc = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_mean(v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_mean_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_loc = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_mean_f32(v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_variance_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_loc = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_variance(v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_variance_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_loc = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_variance_f32(v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_l_moments_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_loc = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  rm_extreme_l_moments sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gev_l_moments(v_loc, v_scale, v_shape, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.l1; ov[1] = sv.l2; ov[2] = sv.l3; ov[3] = sv.t3;
  for (int j = 0; j < 4; j++) o[j] = ov[j];
  *no = 4;
  return 0;
}

static int w_gev_l_moments_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_loc = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  rm_extreme_l_moments_f32 sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gev_l_moments_f32(v_loc, v_scale, v_shape, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.l1; ov[1] = sv.l2; ov[2] = sv.l3; ov[3] = sv.t3;
  for (int j = 0; j < 4; j++) o[j] = ov[j];
  *no = 4;
  return 0;
}

static int w_gpd_l_moments_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_loc = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  rm_extreme_l_moments sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gpd_l_moments(v_loc, v_scale, v_shape, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.l1; ov[1] = sv.l2; ov[2] = sv.l3; ov[3] = sv.t3;
  for (int j = 0; j < 4; j++) o[j] = ov[j];
  *no = 4;
  return 0;
}

static int w_gpd_l_moments_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_loc = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  rm_extreme_l_moments_f32 sv; memset(&sv, 0, sizeof sv);
  rc = (int)rm_extreme_gpd_l_moments_f32(v_loc, v_scale, v_shape, &sv, d);
  if (rc != 0) return rc;
  ov[0] = sv.l1; ov[1] = sv.l2; ov[2] = sv.l3; ov[3] = sv.t3;
  for (int j = 0; j < 4; j++) o[j] = ov[j];
  *no = 4;
  return 0;
}

static int w_gev_r_largest_log_likelihood_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  size_t v_r; if (!to_size(a[0], &v_r)) return -2;
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  const double *dp = n ? a + 4 : dummy_d;
  double ov0 = 0;
  rc = (int)rm_extreme_gev_r_largest_log_likelihood(dp, n, v_r, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_r_largest_log_likelihood_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  size_t v_r; if (!to_size(a[0], &v_r)) return -2;
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[4 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_r_largest_log_likelihood_f32(dp, n, v_r, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_point_process_log_likelihood_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 5) return -1;
  size_t n = na - 5; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  double v_blocks = (double)a[1];
  double v_loc = (double)a[2];
  double v_scale = (double)a[3];
  double v_shape = (double)a[4];
  const double *dp = n ? a + 5 : dummy_d;
  double ov0 = 0;
  rc = (int)rm_extreme_point_process_log_likelihood(dp, n, v_threshold, v_blocks, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_point_process_log_likelihood_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 5) return -1;
  size_t n = na - 5; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  float v_blocks = (float)a[1];
  float v_loc = (float)a[2];
  float v_scale = (float)a[3];
  float v_shape = (float)a[4];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[5 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_point_process_log_likelihood_f32(dp, n, v_threshold, v_blocks, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_score_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_loc = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  const double *dp = n ? a + 3 : dummy_d;
  rc = (int)rm_extreme_gev_score(dp, n, v_loc, v_scale, v_shape, ov, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gev_score_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_loc = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[3 + j];
  float fo[16]; memset(fo, 0, sizeof fo);
  rc = (int)rm_extreme_gev_score_f32(dp, n, v_loc, v_scale, v_shape, fo, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 3; j++) ov[j] = fo[j];
  for (int j = 0; j < 3; j++) o[j] = ov[j];
  *no = 3;
  return 0;
}

static int w_gev_observed_information_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_loc = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  const double *dp = n ? a + 3 : dummy_d;
  rc = (int)rm_extreme_gev_observed_information(dp, n, v_loc, v_scale, v_shape, ov, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 9; j++) o[j] = ov[j];
  *no = 9;
  return 0;
}

static int w_gev_observed_information_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_loc = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[3 + j];
  float fo[16]; memset(fo, 0, sizeof fo);
  rc = (int)rm_extreme_gev_observed_information_f32(dp, n, v_loc, v_scale, v_shape, fo, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 9; j++) ov[j] = fo[j];
  for (int j = 0; j < 9; j++) o[j] = ov[j];
  *no = 9;
  return 0;
}

static int w_gpd_score_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  const double *dp = n ? a + 3 : dummy_d;
  rc = (int)rm_extreme_gpd_score(dp, n, v_threshold, v_scale, v_shape, ov, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 2; j++) o[j] = ov[j];
  *no = 2;
  return 0;
}

static int w_gpd_score_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[3 + j];
  float fo[16]; memset(fo, 0, sizeof fo);
  rc = (int)rm_extreme_gpd_score_f32(dp, n, v_threshold, v_scale, v_shape, fo, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 2; j++) ov[j] = fo[j];
  for (int j = 0; j < 2; j++) o[j] = ov[j];
  *no = 2;
  return 0;
}

static int w_gpd_observed_information_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  double v_scale = (double)a[1];
  double v_shape = (double)a[2];
  const double *dp = n ? a + 3 : dummy_d;
  rc = (int)rm_extreme_gpd_observed_information(dp, n, v_threshold, v_scale, v_shape, ov, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 4; j++) o[j] = ov[j];
  *no = 4;
  return 0;
}

static int w_gpd_observed_information_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 3) return -1;
  size_t n = na - 3; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  float v_scale = (float)a[1];
  float v_shape = (float)a[2];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[3 + j];
  float fo[16]; memset(fo, 0, sizeof fo);
  rc = (int)rm_extreme_gpd_observed_information_f32(dp, n, v_threshold, v_scale, v_shape, fo, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 4; j++) ov[j] = fo[j];
  for (int j = 0; j < 4; j++) o[j] = ov[j];
  *no = 4;
  return 0;
}

static int w_gpd_profile_log_likelihood_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 2) return -1;
  size_t n = na - 2; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  double v_shape = (double)a[1];
  const double *dp = n ? a + 2 : dummy_d;
  rc = (int)rm_extreme_gpd_profile_log_likelihood(dp, n, v_threshold, v_shape, ov, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 2; j++) o[j] = ov[j];
  *no = 2;
  return 0;
}

static int w_gpd_profile_log_likelihood_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 2) return -1;
  size_t n = na - 2; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  float v_shape = (float)a[1];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[2 + j];
  float fo[16]; memset(fo, 0, sizeof fo);
  rc = (int)rm_extreme_gpd_profile_log_likelihood_f32(dp, n, v_threshold, v_shape, fo, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 2; j++) ov[j] = fo[j];
  for (int j = 0; j < 2; j++) o[j] = ov[j];
  *no = 2;
  return 0;
}

static int w_gpd_shape_profile_interval_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 2) return -1;
  size_t n = na - 2; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  double v_critical = (double)a[1];
  const double *dp = n ? a + 2 : dummy_d;
  rc = (int)rm_extreme_gpd_shape_profile_interval(dp, n, v_threshold, v_critical, ov, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 2; j++) o[j] = ov[j];
  *no = 2;
  return 0;
}

static int w_gpd_shape_profile_interval_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 2) return -1;
  size_t n = na - 2; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  float v_critical = (float)a[1];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[2 + j];
  float fo[16]; memset(fo, 0, sizeof fo);
  rc = (int)rm_extreme_gpd_shape_profile_interval_f32(dp, n, v_threshold, v_critical, fo, d);
  if (rc != 0) return rc;
  for (int j = 0; j < 2; j++) ov[j] = fo[j];
  for (int j = 0; j < 2; j++) o[j] = ov[j];
  *no = 2;
  return 0;
}

static int w_gev_l_kurtosis_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_shape = (double)a[0];
  double ov0 = 0;
  rc = (int)rm_extreme_gev_l_kurtosis(v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_l_kurtosis_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_shape = (float)a[0];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_l_kurtosis_f32(v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_l_kurtosis_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_shape = (double)a[0];
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_l_kurtosis(v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_l_kurtosis_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_shape = (float)a[0];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_l_kurtosis_f32(v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_return_period_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_level = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  double ov0 = 0;
  rc = (int)rm_extreme_gev_return_period(v_level, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_return_period_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 4) return -1;
  size_t n = na - 4; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_level = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float ov0 = 0;
  rc = (int)rm_extreme_gev_return_period_f32(v_level, v_loc, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_return_period_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 5) return -1;
  size_t n = na - 5; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_level = (double)a[0];
  double v_rate = (double)a[1];
  double v_threshold = (double)a[2];
  double v_scale = (double)a[3];
  double v_shape = (double)a[4];
  double ov0 = 0;
  rc = (int)rm_extreme_gpd_return_period(v_level, v_rate, v_threshold, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gpd_return_period_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 5) return -1;
  size_t n = na - 5; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_level = (float)a[0];
  float v_rate = (float)a[1];
  float v_threshold = (float)a[2];
  float v_scale = (float)a[3];
  float v_shape = (float)a[4];
  float ov0 = 0;
  rc = (int)rm_extreme_gpd_return_period_f32(v_level, v_rate, v_threshold, v_scale, v_shape, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_gev_return_level_interval_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 14) return -1;
  size_t n = na - 14; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_period = (double)a[0];
  double v_loc = (double)a[1];
  double v_scale = (double)a[2];
  double v_shape = (double)a[3];
  const double *cv = a + 4;
  double v_z = (double)a[13];
  double iv[2] = {0, 0};
  rc = (int)rm_extreme_gev_return_level_interval(v_period, v_loc, v_scale, v_shape, cv, v_z, iv, d);
  if (rc != 0) return rc;
  ov[0] = iv[0]; ov[1] = iv[1];
  for (int j = 0; j < 2; j++) o[j] = ov[j];
  *no = 2;
  return 0;
}

static int w_gev_return_level_interval_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 14) return -1;
  size_t n = na - 14; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_period = (float)a[0];
  float v_loc = (float)a[1];
  float v_scale = (float)a[2];
  float v_shape = (float)a[3];
  float cv[9]; for (int j = 0; j < 9; j++) cv[j] = (float)a[4 + j];
  float v_z = (float)a[13];
  float iv[2] = {0, 0};
  rc = (int)rm_extreme_gev_return_level_interval_f32(v_period, v_loc, v_scale, v_shape, cv, v_z, iv, d);
  if (rc != 0) return rc;
  ov[0] = iv[0]; ov[1] = iv[1];
  for (int j = 0; j < 2; j++) o[j] = ov[j];
  *no = 2;
  return 0;
}

static int w_gpd_return_level_interval_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 15) return -1;
  size_t n = na - 15; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_period = (double)a[0];
  double v_rate = (double)a[1];
  double v_threshold = (double)a[2];
  double v_scale = (double)a[3];
  double v_shape = (double)a[4];
  const double *cv = a + 5;
  double v_z = (double)a[14];
  double iv[2] = {0, 0};
  rc = (int)rm_extreme_gpd_return_level_interval(v_period, v_rate, v_threshold, v_scale, v_shape, cv, v_z, iv, d);
  if (rc != 0) return rc;
  ov[0] = iv[0]; ov[1] = iv[1];
  for (int j = 0; j < 2; j++) o[j] = ov[j];
  *no = 2;
  return 0;
}

static int w_gpd_return_level_interval_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 15) return -1;
  size_t n = na - 15; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_period = (float)a[0];
  float v_rate = (float)a[1];
  float v_threshold = (float)a[2];
  float v_scale = (float)a[3];
  float v_shape = (float)a[4];
  float cv[9]; for (int j = 0; j < 9; j++) cv[j] = (float)a[5 + j];
  float v_z = (float)a[14];
  float iv[2] = {0, 0};
  rc = (int)rm_extreme_gpd_return_level_interval_f32(v_period, v_rate, v_threshold, v_scale, v_shape, cv, v_z, iv, d);
  if (rc != 0) return rc;
  ov[0] = iv[0]; ov[1] = iv[1];
  for (int j = 0; j < 2; j++) o[j] = ov[j];
  *no = 2;
  return 0;
}

static int w_runs_cluster_count_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 2) return -1;
  size_t n = na - 2; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  size_t v_run; if (!to_size(a[1], &v_run)) return -2;
  const double *dp = n ? a + 2 : dummy_d;
  size_t zo = 0;
  rc = (int)rm_extreme_runs_cluster_count(dp, n, v_threshold, v_run, &zo, d);
  if (rc != 0) return rc;
  ov[0] = (double)zo;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_runs_cluster_count_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 2) return -1;
  size_t n = na - 2; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  size_t v_run; if (!to_size(a[1], &v_run)) return -2;
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[2 + j];
  size_t zo = 0;
  rc = (int)rm_extreme_runs_cluster_count_f32(dp, n, v_threshold, v_run, &zo, d);
  if (rc != 0) return rc;
  ov[0] = (double)zo;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_runs_extremal_index_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 2) return -1;
  size_t n = na - 2; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  size_t v_run; if (!to_size(a[1], &v_run)) return -2;
  const double *dp = n ? a + 2 : dummy_d;
  double ov0 = 0;
  rc = (int)rm_extreme_runs_extremal_index(dp, n, v_threshold, v_run, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_runs_extremal_index_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 2) return -1;
  size_t n = na - 2; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  size_t v_run; if (!to_size(a[1], &v_run)) return -2;
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[2 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_runs_extremal_index_f32(dp, n, v_threshold, v_run, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_intervals_extremal_index_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  double v_threshold = (double)a[0];
  const double *dp = n ? a + 1 : dummy_d;
  double ov0 = 0;
  rc = (int)rm_extreme_intervals_extremal_index(dp, n, v_threshold, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_intervals_extremal_index_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  float v_threshold = (float)a[0];
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[1 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_intervals_extremal_index_f32(dp, n, v_threshold, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_hill_estimator_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  size_t v_k; if (!to_size(a[0], &v_k)) return -2;
  const double *dp = n ? a + 1 : dummy_d;
  double ov0 = 0;
  rc = (int)rm_extreme_hill_estimator(dp, n, v_k, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_hill_estimator_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  size_t v_k; if (!to_size(a[0], &v_k)) return -2;
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[1 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_hill_estimator_f32(dp, n, v_k, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_moment_estimator_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  size_t v_k; if (!to_size(a[0], &v_k)) return -2;
  const double *dp = n ? a + 1 : dummy_d;
  double ov0 = 0;
  rc = (int)rm_extreme_moment_estimator(dp, n, v_k, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_moment_estimator_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  size_t v_k; if (!to_size(a[0], &v_k)) return -2;
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[1 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_moment_estimator_f32(dp, n, v_k, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_pickands_estimator_64(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  size_t v_k; if (!to_size(a[0], &v_k)) return -2;
  const double *dp = n ? a + 1 : dummy_d;
  double ov0 = 0;
  rc = (int)rm_extreme_pickands_estimator(dp, n, v_k, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

static int w_pickands_estimator_32(const double *a, size_t na, double *o, size_t *no, rm_extreme_error_detail *d) {
  if (na < 1) return -1;
  size_t n = na - 1; (void)n; double ov[16]; memset(ov, 0, sizeof ov); int rc;
  size_t v_k; if (!to_size(a[0], &v_k)) return -2;
  float *dp = n ? (float *)R_alloc(n, sizeof(float)) : dummy_f;
  for (size_t j = 0; j < n; j++) dp[j] = (float)a[1 + j];
  float ov0 = 0;
  rc = (int)rm_extreme_pickands_estimator_f32(dp, n, v_k, &ov0, d);
  if (rc != 0) return rc;
  ov[0] = ov0;
  for (int j = 0; j < 1; j++) o[j] = ov[j];
  *no = 1;
  return 0;
}

typedef int (*wfn)(const double *, size_t, double *, size_t *, rm_extreme_error_detail *);
static const struct { const char *name; wfn f64; wfn f32; } table[] = {
  {"sample_l_moments", w_sample_l_moments_64, w_sample_l_moments_32},
  {"gev_fit_pwm", w_gev_fit_pwm_64, w_gev_fit_pwm_32},
  {"gpd_fit_pwm", w_gpd_fit_pwm_64, w_gpd_fit_pwm_32},
  {"gev_fit_mle", w_gev_fit_mle_64, w_gev_fit_mle_32},
  {"gpd_fit_mle", w_gpd_fit_mle_64, w_gpd_fit_mle_32},
  {"gev_log_likelihood", w_gev_log_likelihood_64, w_gev_log_likelihood_32},
  {"gpd_log_likelihood", w_gpd_log_likelihood_64, w_gpd_log_likelihood_32},
  {"mean_excess", w_mean_excess_64, w_mean_excess_32},
  {"gev_return_level", w_gev_return_level_64, w_gev_return_level_32},
  {"gpd_return_level", w_gpd_return_level_64, w_gpd_return_level_32},
  {"gpd_mean_excess", w_gpd_mean_excess_64, w_gpd_mean_excess_32},
  {"gev_return_level_gradient", w_gev_return_level_gradient_64, w_gev_return_level_gradient_32},
  {"gev_return_level_variance", w_gev_return_level_variance_64, w_gev_return_level_variance_32},
  {"gpd_return_level_gradient", w_gpd_return_level_gradient_64, w_gpd_return_level_gradient_32},
  {"gpd_return_level_variance", w_gpd_return_level_variance_64, w_gpd_return_level_variance_32},
  {"gev_pdf", w_gev_pdf_64, w_gev_pdf_32},
  {"gev_ln_pdf", w_gev_ln_pdf_64, w_gev_ln_pdf_32},
  {"gev_cdf", w_gev_cdf_64, w_gev_cdf_32},
  {"gev_sf", w_gev_sf_64, w_gev_sf_32},
  {"gev_quantile", w_gev_quantile_64, w_gev_quantile_32},
  {"gpd_pdf", w_gpd_pdf_64, w_gpd_pdf_32},
  {"gpd_ln_pdf", w_gpd_ln_pdf_64, w_gpd_ln_pdf_32},
  {"gpd_cdf", w_gpd_cdf_64, w_gpd_cdf_32},
  {"gpd_sf", w_gpd_sf_64, w_gpd_sf_32},
  {"gpd_quantile", w_gpd_quantile_64, w_gpd_quantile_32},
  {"gev_mean", w_gev_mean_64, w_gev_mean_32},
  {"gev_variance", w_gev_variance_64, w_gev_variance_32},
  {"gpd_mean", w_gpd_mean_64, w_gpd_mean_32},
  {"gpd_variance", w_gpd_variance_64, w_gpd_variance_32},
  {"gev_l_moments", w_gev_l_moments_64, w_gev_l_moments_32},
  {"gpd_l_moments", w_gpd_l_moments_64, w_gpd_l_moments_32},
  {"gev_r_largest_log_likelihood", w_gev_r_largest_log_likelihood_64, w_gev_r_largest_log_likelihood_32},
  {"point_process_log_likelihood", w_point_process_log_likelihood_64, w_point_process_log_likelihood_32},
  {"gev_score", w_gev_score_64, w_gev_score_32},
  {"gev_observed_information", w_gev_observed_information_64, w_gev_observed_information_32},
  {"gpd_score", w_gpd_score_64, w_gpd_score_32},
  {"gpd_observed_information", w_gpd_observed_information_64, w_gpd_observed_information_32},
  {"gpd_profile_log_likelihood", w_gpd_profile_log_likelihood_64, w_gpd_profile_log_likelihood_32},
  {"gpd_shape_profile_interval", w_gpd_shape_profile_interval_64, w_gpd_shape_profile_interval_32},
  {"gev_l_kurtosis", w_gev_l_kurtosis_64, w_gev_l_kurtosis_32},
  {"gpd_l_kurtosis", w_gpd_l_kurtosis_64, w_gpd_l_kurtosis_32},
  {"gev_return_period", w_gev_return_period_64, w_gev_return_period_32},
  {"gpd_return_period", w_gpd_return_period_64, w_gpd_return_period_32},
  {"gev_return_level_interval", w_gev_return_level_interval_64, w_gev_return_level_interval_32},
  {"gpd_return_level_interval", w_gpd_return_level_interval_64, w_gpd_return_level_interval_32},
  {"runs_cluster_count", w_runs_cluster_count_64, w_runs_cluster_count_32},
  {"runs_extremal_index", w_runs_extremal_index_64, w_runs_extremal_index_32},
  {"intervals_extremal_index", w_intervals_extremal_index_64, w_intervals_extremal_index_32},
  {"hill_estimator", w_hill_estimator_64, w_hill_estimator_32},
  {"moment_estimator", w_moment_estimator_64, w_moment_estimator_32},
  {"pickands_estimator", w_pickands_estimator_64, w_pickands_estimator_32},
};
#define RM_COUNT 51
