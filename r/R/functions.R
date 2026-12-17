# Generated from capi/include/ricemath_extreme.h. Do not edit by hand.

sample_l_moments <- function(data) {
  .rm_run(0L, 64L, "sample_l_moments", c(.rm_data(data)), "vector", c("l1", "l2", "l3", "t3"))
}

sample_l_moments_f32 <- function(data) {
  .rm_run(0L, 32L, "sample_l_moments_f32", c(.rm_data(data)), "vector", c("l1", "l2", "l3", "t3"))
}

gev_fit_pwm <- function(data) {
  .rm_run(1L, 64L, "gev_fit_pwm", c(.rm_data(data)), "vector", c("loc", "scale", "shape"))
}

gev_fit_pwm_f32 <- function(data) {
  .rm_run(1L, 32L, "gev_fit_pwm_f32", c(.rm_data(data)), "vector", c("loc", "scale", "shape"))
}

gpd_fit_pwm <- function(data, threshold) {
  .rm_run(2L, 64L, "gpd_fit_pwm", c(.rm_scalar(threshold, "threshold"), .rm_data(data)), "vector", c("loc", "scale", "shape"))
}

gpd_fit_pwm_f32 <- function(data, threshold) {
  .rm_run(2L, 32L, "gpd_fit_pwm_f32", c(.rm_scalar(threshold, "threshold"), .rm_data(data)), "vector", c("loc", "scale", "shape"))
}

gev_fit_mle <- function(data) {
  .rm_run(3L, 64L, "gev_fit_mle", c(.rm_data(data)), "vector", c("loc", "scale", "shape"))
}

gev_fit_mle_f32 <- function(data) {
  .rm_run(3L, 32L, "gev_fit_mle_f32", c(.rm_data(data)), "vector", c("loc", "scale", "shape"))
}

gpd_fit_mle <- function(data, threshold) {
  .rm_run(4L, 64L, "gpd_fit_mle", c(.rm_scalar(threshold, "threshold"), .rm_data(data)), "vector", c("loc", "scale", "shape"))
}

gpd_fit_mle_f32 <- function(data, threshold) {
  .rm_run(4L, 32L, "gpd_fit_mle_f32", c(.rm_scalar(threshold, "threshold"), .rm_data(data)), "vector", c("loc", "scale", "shape"))
}

gev_log_likelihood <- function(data, loc, scale, shape) {
  .rm_run(5L, 64L, "gev_log_likelihood", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "scalar", NULL)
}

gev_log_likelihood_f32 <- function(data, loc, scale, shape) {
  .rm_run(5L, 32L, "gev_log_likelihood_f32", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "scalar", NULL)
}

gpd_log_likelihood <- function(data, threshold, scale, shape) {
  .rm_run(6L, 64L, "gpd_log_likelihood", c(.rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "scalar", NULL)
}

gpd_log_likelihood_f32 <- function(data, threshold, scale, shape) {
  .rm_run(6L, 32L, "gpd_log_likelihood_f32", c(.rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "scalar", NULL)
}

mean_excess <- function(data, threshold) {
  .rm_run(7L, 64L, "mean_excess", c(.rm_scalar(threshold, "threshold"), .rm_data(data)), "scalar", NULL)
}

mean_excess_f32 <- function(data, threshold) {
  .rm_run(7L, 32L, "mean_excess_f32", c(.rm_scalar(threshold, "threshold"), .rm_data(data)), "scalar", NULL)
}

gev_return_level <- function(period, loc, scale, shape) {
  .rm_run(8L, 64L, "gev_return_level", c(.rm_scalar(period, "period"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_return_level_f32 <- function(period, loc, scale, shape) {
  .rm_run(8L, 32L, "gev_return_level_f32", c(.rm_scalar(period, "period"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_return_level <- function(period, rate, threshold, scale, shape) {
  .rm_run(9L, 64L, "gpd_return_level", c(.rm_scalar(period, "period"), .rm_scalar(rate, "rate"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_return_level_f32 <- function(period, rate, threshold, scale, shape) {
  .rm_run(9L, 32L, "gpd_return_level_f32", c(.rm_scalar(period, "period"), .rm_scalar(rate, "rate"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_mean_excess <- function(level, threshold, scale, shape) {
  .rm_run(10L, 64L, "gpd_mean_excess", c(.rm_scalar(level, "level"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_mean_excess_f32 <- function(level, threshold, scale, shape) {
  .rm_run(10L, 32L, "gpd_mean_excess_f32", c(.rm_scalar(level, "level"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_return_level_gradient <- function(period, loc, scale, shape) {
  .rm_run(11L, 64L, "gev_return_level_gradient", c(.rm_scalar(period, "period"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "vector", c("loc", "scale", "shape"))
}

gev_return_level_gradient_f32 <- function(period, loc, scale, shape) {
  .rm_run(11L, 32L, "gev_return_level_gradient_f32", c(.rm_scalar(period, "period"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "vector", c("loc", "scale", "shape"))
}

gev_return_level_variance <- function(period, loc, scale, shape, cov) {
  .rm_run(12L, 64L, "gev_return_level_variance", c(.rm_scalar(period, "period"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_cov(cov)), "scalar", NULL)
}

gev_return_level_variance_f32 <- function(period, loc, scale, shape, cov) {
  .rm_run(12L, 32L, "gev_return_level_variance_f32", c(.rm_scalar(period, "period"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_cov(cov)), "scalar", NULL)
}

gpd_return_level_gradient <- function(period, rate, threshold, scale, shape) {
  .rm_run(13L, 64L, "gpd_return_level_gradient", c(.rm_scalar(period, "period"), .rm_scalar(rate, "rate"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "vector", c("rate", "scale", "shape"))
}

gpd_return_level_gradient_f32 <- function(period, rate, threshold, scale, shape) {
  .rm_run(13L, 32L, "gpd_return_level_gradient_f32", c(.rm_scalar(period, "period"), .rm_scalar(rate, "rate"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "vector", c("rate", "scale", "shape"))
}

gpd_return_level_variance <- function(period, rate, threshold, scale, shape, cov) {
  .rm_run(14L, 64L, "gpd_return_level_variance", c(.rm_scalar(period, "period"), .rm_scalar(rate, "rate"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_cov(cov)), "scalar", NULL)
}

gpd_return_level_variance_f32 <- function(period, rate, threshold, scale, shape, cov) {
  .rm_run(14L, 32L, "gpd_return_level_variance_f32", c(.rm_scalar(period, "period"), .rm_scalar(rate, "rate"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_cov(cov)), "scalar", NULL)
}

gev_pdf <- function(x, loc, scale, shape) {
  .rm_run(15L, 64L, "gev_pdf", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_pdf_f32 <- function(x, loc, scale, shape) {
  .rm_run(15L, 32L, "gev_pdf_f32", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_ln_pdf <- function(x, loc, scale, shape) {
  .rm_run(16L, 64L, "gev_ln_pdf", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_ln_pdf_f32 <- function(x, loc, scale, shape) {
  .rm_run(16L, 32L, "gev_ln_pdf_f32", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_cdf <- function(x, loc, scale, shape) {
  .rm_run(17L, 64L, "gev_cdf", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_cdf_f32 <- function(x, loc, scale, shape) {
  .rm_run(17L, 32L, "gev_cdf_f32", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_sf <- function(x, loc, scale, shape) {
  .rm_run(18L, 64L, "gev_sf", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_sf_f32 <- function(x, loc, scale, shape) {
  .rm_run(18L, 32L, "gev_sf_f32", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_quantile <- function(p, loc, scale, shape) {
  .rm_run(19L, 64L, "gev_quantile", c(.rm_scalar(p, "p"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_quantile_f32 <- function(p, loc, scale, shape) {
  .rm_run(19L, 32L, "gev_quantile_f32", c(.rm_scalar(p, "p"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_pdf <- function(x, loc, scale, shape) {
  .rm_run(20L, 64L, "gpd_pdf", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_pdf_f32 <- function(x, loc, scale, shape) {
  .rm_run(20L, 32L, "gpd_pdf_f32", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_ln_pdf <- function(x, loc, scale, shape) {
  .rm_run(21L, 64L, "gpd_ln_pdf", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_ln_pdf_f32 <- function(x, loc, scale, shape) {
  .rm_run(21L, 32L, "gpd_ln_pdf_f32", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_cdf <- function(x, loc, scale, shape) {
  .rm_run(22L, 64L, "gpd_cdf", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_cdf_f32 <- function(x, loc, scale, shape) {
  .rm_run(22L, 32L, "gpd_cdf_f32", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_sf <- function(x, loc, scale, shape) {
  .rm_run(23L, 64L, "gpd_sf", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_sf_f32 <- function(x, loc, scale, shape) {
  .rm_run(23L, 32L, "gpd_sf_f32", c(.rm_scalar(x, "x"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_quantile <- function(p, loc, scale, shape) {
  .rm_run(24L, 64L, "gpd_quantile", c(.rm_scalar(p, "p"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_quantile_f32 <- function(p, loc, scale, shape) {
  .rm_run(24L, 32L, "gpd_quantile_f32", c(.rm_scalar(p, "p"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_mean <- function(loc, scale, shape) {
  .rm_run(25L, 64L, "gev_mean", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_mean_f32 <- function(loc, scale, shape) {
  .rm_run(25L, 32L, "gev_mean_f32", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_variance <- function(loc, scale, shape) {
  .rm_run(26L, 64L, "gev_variance", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_variance_f32 <- function(loc, scale, shape) {
  .rm_run(26L, 32L, "gev_variance_f32", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_mean <- function(loc, scale, shape) {
  .rm_run(27L, 64L, "gpd_mean", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_mean_f32 <- function(loc, scale, shape) {
  .rm_run(27L, 32L, "gpd_mean_f32", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_variance <- function(loc, scale, shape) {
  .rm_run(28L, 64L, "gpd_variance", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_variance_f32 <- function(loc, scale, shape) {
  .rm_run(28L, 32L, "gpd_variance_f32", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_l_moments <- function(loc, scale, shape) {
  .rm_run(29L, 64L, "gev_l_moments", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "vector", c("l1", "l2", "l3", "t3"))
}

gev_l_moments_f32 <- function(loc, scale, shape) {
  .rm_run(29L, 32L, "gev_l_moments_f32", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "vector", c("l1", "l2", "l3", "t3"))
}

gpd_l_moments <- function(loc, scale, shape) {
  .rm_run(30L, 64L, "gpd_l_moments", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "vector", c("l1", "l2", "l3", "t3"))
}

gpd_l_moments_f32 <- function(loc, scale, shape) {
  .rm_run(30L, 32L, "gpd_l_moments_f32", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "vector", c("l1", "l2", "l3", "t3"))
}

gev_r_largest_log_likelihood <- function(data, r, loc, scale, shape) {
  .rm_run(31L, 64L, "gev_r_largest_log_likelihood", c(.rm_scalar(r, "r"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "scalar", NULL)
}

gev_r_largest_log_likelihood_f32 <- function(data, r, loc, scale, shape) {
  .rm_run(31L, 32L, "gev_r_largest_log_likelihood_f32", c(.rm_scalar(r, "r"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "scalar", NULL)
}

point_process_log_likelihood <- function(data, threshold, blocks, loc, scale, shape) {
  .rm_run(32L, 64L, "point_process_log_likelihood", c(.rm_scalar(threshold, "threshold"), .rm_scalar(blocks, "blocks"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "scalar", NULL)
}

point_process_log_likelihood_f32 <- function(data, threshold, blocks, loc, scale, shape) {
  .rm_run(32L, 32L, "point_process_log_likelihood_f32", c(.rm_scalar(threshold, "threshold"), .rm_scalar(blocks, "blocks"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "scalar", NULL)
}

gev_score <- function(data, loc, scale, shape) {
  .rm_run(33L, 64L, "gev_score", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "vector", c("loc", "scale", "shape"))
}

gev_score_f32 <- function(data, loc, scale, shape) {
  .rm_run(33L, 32L, "gev_score_f32", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "vector", c("loc", "scale", "shape"))
}

gev_observed_information <- function(data, loc, scale, shape) {
  .rm_run(34L, 64L, "gev_observed_information", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "matrix3", NULL)
}

gev_observed_information_f32 <- function(data, loc, scale, shape) {
  .rm_run(34L, 32L, "gev_observed_information_f32", c(.rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "matrix3", NULL)
}

gpd_score <- function(data, threshold, scale, shape) {
  .rm_run(35L, 64L, "gpd_score", c(.rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "vector", c("scale", "shape"))
}

gpd_score_f32 <- function(data, threshold, scale, shape) {
  .rm_run(35L, 32L, "gpd_score_f32", c(.rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "vector", c("scale", "shape"))
}

gpd_observed_information <- function(data, threshold, scale, shape) {
  .rm_run(36L, 64L, "gpd_observed_information", c(.rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "matrix2", NULL)
}

gpd_observed_information_f32 <- function(data, threshold, scale, shape) {
  .rm_run(36L, 32L, "gpd_observed_information_f32", c(.rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_data(data)), "matrix2", NULL)
}

gpd_profile_log_likelihood <- function(data, threshold, shape) {
  .rm_run(37L, 64L, "gpd_profile_log_likelihood", c(.rm_scalar(threshold, "threshold"), .rm_scalar(shape, "shape"), .rm_data(data)), "vector", c("scale", "log_likelihood"))
}

gpd_profile_log_likelihood_f32 <- function(data, threshold, shape) {
  .rm_run(37L, 32L, "gpd_profile_log_likelihood_f32", c(.rm_scalar(threshold, "threshold"), .rm_scalar(shape, "shape"), .rm_data(data)), "vector", c("scale", "log_likelihood"))
}

gpd_shape_profile_interval <- function(data, threshold, critical) {
  .rm_run(38L, 64L, "gpd_shape_profile_interval", c(.rm_scalar(threshold, "threshold"), .rm_scalar(critical, "critical"), .rm_data(data)), "vector", c("lower", "upper"))
}

gpd_shape_profile_interval_f32 <- function(data, threshold, critical) {
  .rm_run(38L, 32L, "gpd_shape_profile_interval_f32", c(.rm_scalar(threshold, "threshold"), .rm_scalar(critical, "critical"), .rm_data(data)), "vector", c("lower", "upper"))
}

gev_l_kurtosis <- function(shape) {
  .rm_run(39L, 64L, "gev_l_kurtosis", c(.rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_l_kurtosis_f32 <- function(shape) {
  .rm_run(39L, 32L, "gev_l_kurtosis_f32", c(.rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_l_kurtosis <- function(shape) {
  .rm_run(40L, 64L, "gpd_l_kurtosis", c(.rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_l_kurtosis_f32 <- function(shape) {
  .rm_run(40L, 32L, "gpd_l_kurtosis_f32", c(.rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_return_period <- function(level, loc, scale, shape) {
  .rm_run(41L, 64L, "gev_return_period", c(.rm_scalar(level, "level"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_return_period_f32 <- function(level, loc, scale, shape) {
  .rm_run(41L, 32L, "gev_return_period_f32", c(.rm_scalar(level, "level"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_return_period <- function(level, rate, threshold, scale, shape) {
  .rm_run(42L, 64L, "gpd_return_period", c(.rm_scalar(level, "level"), .rm_scalar(rate, "rate"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gpd_return_period_f32 <- function(level, rate, threshold, scale, shape) {
  .rm_run(42L, 32L, "gpd_return_period_f32", c(.rm_scalar(level, "level"), .rm_scalar(rate, "rate"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape")), "scalar", NULL)
}

gev_return_level_interval <- function(period, loc, scale, shape, cov, z) {
  .rm_run(43L, 64L, "gev_return_level_interval", c(.rm_scalar(period, "period"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_cov(cov), .rm_scalar(z, "z")), "vector", c("lower", "upper"))
}

gev_return_level_interval_f32 <- function(period, loc, scale, shape, cov, z) {
  .rm_run(43L, 32L, "gev_return_level_interval_f32", c(.rm_scalar(period, "period"), .rm_scalar(loc, "loc"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_cov(cov), .rm_scalar(z, "z")), "vector", c("lower", "upper"))
}

gpd_return_level_interval <- function(period, rate, threshold, scale, shape, cov, z) {
  .rm_run(44L, 64L, "gpd_return_level_interval", c(.rm_scalar(period, "period"), .rm_scalar(rate, "rate"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_cov(cov), .rm_scalar(z, "z")), "vector", c("lower", "upper"))
}

gpd_return_level_interval_f32 <- function(period, rate, threshold, scale, shape, cov, z) {
  .rm_run(44L, 32L, "gpd_return_level_interval_f32", c(.rm_scalar(period, "period"), .rm_scalar(rate, "rate"), .rm_scalar(threshold, "threshold"), .rm_scalar(scale, "scale"), .rm_scalar(shape, "shape"), .rm_cov(cov), .rm_scalar(z, "z")), "vector", c("lower", "upper"))
}

runs_cluster_count <- function(data, threshold, run) {
  .rm_run(45L, 64L, "runs_cluster_count", c(.rm_scalar(threshold, "threshold"), .rm_scalar(run, "run"), .rm_data(data)), "scalar", NULL)
}

runs_cluster_count_f32 <- function(data, threshold, run) {
  .rm_run(45L, 32L, "runs_cluster_count_f32", c(.rm_scalar(threshold, "threshold"), .rm_scalar(run, "run"), .rm_data(data)), "scalar", NULL)
}

runs_extremal_index <- function(data, threshold, run) {
  .rm_run(46L, 64L, "runs_extremal_index", c(.rm_scalar(threshold, "threshold"), .rm_scalar(run, "run"), .rm_data(data)), "scalar", NULL)
}

runs_extremal_index_f32 <- function(data, threshold, run) {
  .rm_run(46L, 32L, "runs_extremal_index_f32", c(.rm_scalar(threshold, "threshold"), .rm_scalar(run, "run"), .rm_data(data)), "scalar", NULL)
}

intervals_extremal_index <- function(data, threshold) {
  .rm_run(47L, 64L, "intervals_extremal_index", c(.rm_scalar(threshold, "threshold"), .rm_data(data)), "scalar", NULL)
}

intervals_extremal_index_f32 <- function(data, threshold) {
  .rm_run(47L, 32L, "intervals_extremal_index_f32", c(.rm_scalar(threshold, "threshold"), .rm_data(data)), "scalar", NULL)
}

hill_estimator <- function(data, k) {
  .rm_run(48L, 64L, "hill_estimator", c(.rm_scalar(k, "k"), .rm_data(data)), "scalar", NULL)
}

hill_estimator_f32 <- function(data, k) {
  .rm_run(48L, 32L, "hill_estimator_f32", c(.rm_scalar(k, "k"), .rm_data(data)), "scalar", NULL)
}

moment_estimator <- function(data, k) {
  .rm_run(49L, 64L, "moment_estimator", c(.rm_scalar(k, "k"), .rm_data(data)), "scalar", NULL)
}

moment_estimator_f32 <- function(data, k) {
  .rm_run(49L, 32L, "moment_estimator_f32", c(.rm_scalar(k, "k"), .rm_data(data)), "scalar", NULL)
}

pickands_estimator <- function(data, k) {
  .rm_run(50L, 64L, "pickands_estimator", c(.rm_scalar(k, "k"), .rm_data(data)), "scalar", NULL)
}

pickands_estimator_f32 <- function(data, k) {
  .rm_run(50L, 32L, "pickands_estimator_f32", c(.rm_scalar(k, "k"), .rm_data(data)), "scalar", NULL)
}

