\name{ricemathextreme-functions}
\alias{ricemathextreme-functions}
\alias{sample_l_moments}
\alias{sample_l_moments_f32}
\alias{gev_fit_pwm}
\alias{gev_fit_pwm_f32}
\alias{gpd_fit_pwm}
\alias{gpd_fit_pwm_f32}
\alias{gev_fit_mle}
\alias{gev_fit_mle_f32}
\alias{gpd_fit_mle}
\alias{gpd_fit_mle_f32}
\alias{gev_log_likelihood}
\alias{gev_log_likelihood_f32}
\alias{gpd_log_likelihood}
\alias{gpd_log_likelihood_f32}
\alias{mean_excess}
\alias{mean_excess_f32}
\alias{gev_return_level}
\alias{gev_return_level_f32}
\alias{gpd_return_level}
\alias{gpd_return_level_f32}
\alias{gpd_mean_excess}
\alias{gpd_mean_excess_f32}
\alias{gev_return_level_gradient}
\alias{gev_return_level_gradient_f32}
\alias{gev_return_level_variance}
\alias{gev_return_level_variance_f32}
\alias{gpd_return_level_gradient}
\alias{gpd_return_level_gradient_f32}
\alias{gpd_return_level_variance}
\alias{gpd_return_level_variance_f32}
\alias{gev_pdf}
\alias{gev_pdf_f32}
\alias{gev_ln_pdf}
\alias{gev_ln_pdf_f32}
\alias{gev_cdf}
\alias{gev_cdf_f32}
\alias{gev_sf}
\alias{gev_sf_f32}
\alias{gev_quantile}
\alias{gev_quantile_f32}
\alias{gpd_pdf}
\alias{gpd_pdf_f32}
\alias{gpd_ln_pdf}
\alias{gpd_ln_pdf_f32}
\alias{gpd_cdf}
\alias{gpd_cdf_f32}
\alias{gpd_sf}
\alias{gpd_sf_f32}
\alias{gpd_quantile}
\alias{gpd_quantile_f32}
\alias{gev_mean}
\alias{gev_mean_f32}
\alias{gev_variance}
\alias{gev_variance_f32}
\alias{gpd_mean}
\alias{gpd_mean_f32}
\alias{gpd_variance}
\alias{gpd_variance_f32}
\alias{gev_l_moments}
\alias{gev_l_moments_f32}
\alias{gpd_l_moments}
\alias{gpd_l_moments_f32}
\alias{gev_r_largest_log_likelihood}
\alias{gev_r_largest_log_likelihood_f32}
\alias{point_process_log_likelihood}
\alias{point_process_log_likelihood_f32}
\alias{gev_score}
\alias{gev_score_f32}
\alias{gev_observed_information}
\alias{gev_observed_information_f32}
\alias{gpd_score}
\alias{gpd_score_f32}
\alias{gpd_observed_information}
\alias{gpd_observed_information_f32}
\alias{gpd_profile_log_likelihood}
\alias{gpd_profile_log_likelihood_f32}
\alias{gpd_shape_profile_interval}
\alias{gpd_shape_profile_interval_f32}
\alias{gev_l_kurtosis}
\alias{gev_l_kurtosis_f32}
\alias{gpd_l_kurtosis}
\alias{gpd_l_kurtosis_f32}
\alias{gev_return_period}
\alias{gev_return_period_f32}
\alias{gpd_return_period}
\alias{gpd_return_period_f32}
\alias{gev_return_level_interval}
\alias{gev_return_level_interval_f32}
\alias{gpd_return_level_interval}
\alias{gpd_return_level_interval_f32}
\alias{runs_cluster_count}
\alias{runs_cluster_count_f32}
\alias{runs_extremal_index}
\alias{runs_extremal_index_f32}
\alias{intervals_extremal_index}
\alias{intervals_extremal_index_f32}
\alias{hill_estimator}
\alias{hill_estimator_f32}
\alias{moment_estimator}
\alias{moment_estimator_f32}
\alias{pickands_estimator}
\alias{pickands_estimator_f32}
\title{Extreme value functions of the ricemath library}
\description{
Each function has a version for 64-bit numbers and a version with the suffix \code{_f32} that rounds its inputs to 32-bit numbers first.
}
\usage{
sample_l_moments(data)
sample_l_moments_f32(data)
gev_fit_pwm(data)
gev_fit_pwm_f32(data)
gpd_fit_pwm(data, threshold)
gpd_fit_pwm_f32(data, threshold)
gev_fit_mle(data)
gev_fit_mle_f32(data)
gpd_fit_mle(data, threshold)
gpd_fit_mle_f32(data, threshold)
gev_log_likelihood(data, loc, scale, shape)
gev_log_likelihood_f32(data, loc, scale, shape)
gpd_log_likelihood(data, threshold, scale, shape)
gpd_log_likelihood_f32(data, threshold, scale, shape)
mean_excess(data, threshold)
mean_excess_f32(data, threshold)
gev_return_level(period, loc, scale, shape)
gev_return_level_f32(period, loc, scale, shape)
gpd_return_level(period, rate, threshold, scale, shape)
gpd_return_level_f32(period, rate, threshold, scale, shape)
gpd_mean_excess(level, threshold, scale, shape)
gpd_mean_excess_f32(level, threshold, scale, shape)
gev_return_level_gradient(period, loc, scale, shape)
gev_return_level_gradient_f32(period, loc, scale, shape)
gev_return_level_variance(period, loc, scale, shape, cov)
gev_return_level_variance_f32(period, loc, scale, shape, cov)
gpd_return_level_gradient(period, rate, threshold, scale, shape)
gpd_return_level_gradient_f32(period, rate, threshold, scale, shape)
gpd_return_level_variance(period, rate, threshold, scale, shape, cov)
gpd_return_level_variance_f32(period, rate, threshold, scale, shape, cov)
gev_pdf(x, loc, scale, shape)
gev_pdf_f32(x, loc, scale, shape)
gev_ln_pdf(x, loc, scale, shape)
gev_ln_pdf_f32(x, loc, scale, shape)
gev_cdf(x, loc, scale, shape)
gev_cdf_f32(x, loc, scale, shape)
gev_sf(x, loc, scale, shape)
gev_sf_f32(x, loc, scale, shape)
gev_quantile(p, loc, scale, shape)
gev_quantile_f32(p, loc, scale, shape)
gpd_pdf(x, loc, scale, shape)
gpd_pdf_f32(x, loc, scale, shape)
gpd_ln_pdf(x, loc, scale, shape)
gpd_ln_pdf_f32(x, loc, scale, shape)
gpd_cdf(x, loc, scale, shape)
gpd_cdf_f32(x, loc, scale, shape)
gpd_sf(x, loc, scale, shape)
gpd_sf_f32(x, loc, scale, shape)
gpd_quantile(p, loc, scale, shape)
gpd_quantile_f32(p, loc, scale, shape)
gev_mean(loc, scale, shape)
gev_mean_f32(loc, scale, shape)
gev_variance(loc, scale, shape)
gev_variance_f32(loc, scale, shape)
gpd_mean(loc, scale, shape)
gpd_mean_f32(loc, scale, shape)
gpd_variance(loc, scale, shape)
gpd_variance_f32(loc, scale, shape)
gev_l_moments(loc, scale, shape)
gev_l_moments_f32(loc, scale, shape)
gpd_l_moments(loc, scale, shape)
gpd_l_moments_f32(loc, scale, shape)
gev_r_largest_log_likelihood(data, r, loc, scale, shape)
gev_r_largest_log_likelihood_f32(data, r, loc, scale, shape)
point_process_log_likelihood(data, threshold, blocks, loc, scale, shape)
point_process_log_likelihood_f32(data, threshold, blocks, loc, scale, shape)
gev_score(data, loc, scale, shape)
gev_score_f32(data, loc, scale, shape)
gev_observed_information(data, loc, scale, shape)
gev_observed_information_f32(data, loc, scale, shape)
gpd_score(data, threshold, scale, shape)
gpd_score_f32(data, threshold, scale, shape)
gpd_observed_information(data, threshold, scale, shape)
gpd_observed_information_f32(data, threshold, scale, shape)
gpd_profile_log_likelihood(data, threshold, shape)
gpd_profile_log_likelihood_f32(data, threshold, shape)
gpd_shape_profile_interval(data, threshold, critical)
gpd_shape_profile_interval_f32(data, threshold, critical)
gev_l_kurtosis(shape)
gev_l_kurtosis_f32(shape)
gpd_l_kurtosis(shape)
gpd_l_kurtosis_f32(shape)
gev_return_period(level, loc, scale, shape)
gev_return_period_f32(level, loc, scale, shape)
gpd_return_period(level, rate, threshold, scale, shape)
gpd_return_period_f32(level, rate, threshold, scale, shape)
gev_return_level_interval(period, loc, scale, shape, cov, z)
gev_return_level_interval_f32(period, loc, scale, shape, cov, z)
gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)
gpd_return_level_interval_f32(period, rate, threshold, scale, shape, cov, z)
runs_cluster_count(data, threshold, run)
runs_cluster_count_f32(data, threshold, run)
runs_extremal_index(data, threshold, run)
runs_extremal_index_f32(data, threshold, run)
intervals_extremal_index(data, threshold)
intervals_extremal_index_f32(data, threshold)
hill_estimator(data, k)
hill_estimator_f32(data, k)
moment_estimator(data, k)
moment_estimator_f32(data, k)
pickands_estimator(data, k)
pickands_estimator_f32(data, k)
}
\arguments{
\item{data}{A numeric vector of observations, in data units.}
\item{cov}{A symmetric 3 by 3 numeric matrix of finite values.}
\item{threshold}{A single number.}
\item{loc}{A single number.}
\item{scale}{A single number.}
\item{shape}{A single number.}
\item{period}{A single number.}
\item{rate}{A single number.}
\item{level}{A single number.}
\item{x}{A single number.}
\item{p}{A single number.}
\item{r}{A single number.}
\item{blocks}{A single number.}
\item{critical}{A single number.}
\item{z}{A single number.}
\item{run}{A single number.}
\item{k}{A single number.}
}
\value{A number, a named numeric vector, or a matrix. A rejected input stops with an error of class \code{ricemath_extreme_error}.}
\details{
\code{sample_l_moments}: The sample L-moments in data units and unitless L-skewness.\cr
\code{gev_fit_pwm}: The PWM GEV fit with location and scale in data units and unitless shape.\cr
\code{gpd_fit_pwm}: The PWM GPD fit with threshold and scale in data units and unitless shape.\cr
\code{gev_fit_mle}: The maximum likelihood GEV fit with location and scale in data units and unitless shape.\cr
\code{gpd_fit_mle}: The maximum likelihood GPD fit with threshold and scale in data units and unitless shape.\cr
\code{gev_log_likelihood}: The GEV sample log-likelihood in log inverse data units.\cr
\code{gpd_log_likelihood}: The GPD sample log-likelihood in log inverse data units.\cr
\code{mean_excess}: The sample mean excess in data units.\cr
\code{gev_return_level}: The GEV return level in data units.\cr
\code{gpd_return_level}: The GPD return level in data units.\cr
\code{gpd_mean_excess}: The GPD mean excess in data units.\cr
\code{gev_return_level_gradient}: The GEV return level gradient in unitless, unitless and data units, respectively.\cr
\code{gev_return_level_variance}: The GEV return level variance in squared data units.\cr
\code{gpd_return_level_gradient}: The GPD return level gradient in data units, unitless and data units, respectively.\cr
\code{gpd_return_level_variance}: The GPD return level variance in squared data units.\cr
\code{gev_pdf}: The GEV pdf in inverse data units.\cr
\code{gev_ln_pdf}: The GEV log density in log inverse data units.\cr
\code{gev_cdf}: The GEV cdf in unitless probability.\cr
\code{gev_sf}: The GEV sf in unitless probability.\cr
\code{gev_quantile}: The GEV quantile in data units.\cr
\code{gpd_pdf}: The GPD pdf in inverse data units.\cr
\code{gpd_ln_pdf}: The GPD log density in log inverse data units.\cr
\code{gpd_cdf}: The GPD cdf in unitless probability.\cr
\code{gpd_sf}: The GPD sf in unitless probability.\cr
\code{gpd_quantile}: The GPD quantile in data units.\cr
\code{gev_mean}: The GEV mean in data units.\cr
\code{gev_variance}: The GEV variance in squared data units.\cr
\code{gpd_mean}: The GPD mean in data units.\cr
\code{gpd_variance}: The GPD variance in squared data units.\cr
\code{gev_l_moments}: The GEV L-moments in data units and unitless L-skewness.\cr
\code{gpd_l_moments}: The GPD L-moments in data units and unitless L-skewness.\cr
\code{gev_r_largest_log_likelihood}: The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values.\cr
\code{point_process_log_likelihood}: The point process log-likelihood of exceedances in log inverse data units.\cr
\code{gev_score}: The GEV score, 3 values in loc, scale, shape order.\cr
\code{gev_observed_information}: The GEV observed information, 9 values row by row in loc, scale, shape order.\cr
\code{gpd_score}: The GPD score, 2 values in scale, shape order.\cr
\code{gpd_observed_information}: The GPD observed information, 4 values row by row in scale, shape order.\cr
\code{gpd_profile_log_likelihood}: The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood.\cr
\code{gpd_shape_profile_interval}: The GPD shape profile interval, 2 values: lower and upper shape.\cr
\code{gev_l_kurtosis}: The gev l kurtosis result.\cr
\code{gpd_l_kurtosis}: The gpd l kurtosis result.\cr
\code{gev_return_period}: The gev return period result.\cr
\code{gpd_return_period}: The gpd return period result.\cr
\code{gev_return_level_interval}: The gev return level interval result.\cr
\code{gpd_return_level_interval}: The gpd return level interval result.\cr
\code{runs_cluster_count}: The runs cluster count result.\cr
\code{runs_extremal_index}: The runs extremal index result.\cr
\code{intervals_extremal_index}: The intervals extremal index result.\cr
\code{hill_estimator}: The hill estimator result.\cr
\code{moment_estimator}: The moment estimator result.\cr
\code{pickands_estimator}: The pickands estimator result.\cr
}
\examples{
rl <- gev_return_level(100, 10, 2, 0.1)
}
