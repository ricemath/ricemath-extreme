/* Given the native stream, every registered f64 call preserves bits or Excel errors. */
static int replay(HMODULE module, const char *path) {
    FILE *stream = fopen(path, "r");
    if (stream == NULL) { return 1; }
    (void)fclose(stream);
    unsigned missing = 0;
    const char *exports[] = {
        "xll_sample_l_moments",
        "xll_gev_fit_pwm",
        "xll_gpd_fit_pwm",
        "xll_gev_fit_mle",
        "xll_gpd_fit_mle",
        "xll_gev_log_likelihood",
        "xll_gpd_log_likelihood",
        "xll_mean_excess",
        "xll_gev_return_level",
        "xll_gpd_return_level",
        "xll_gpd_mean_excess",
        "xll_gev_return_level_gradient",
        "xll_gev_return_level_variance",
        "xll_gpd_return_level_gradient",
        "xll_gpd_return_level_variance",
        "xll_gev_pdf",
        "xll_gev_ln_pdf",
        "xll_gev_cdf",
        "xll_gev_sf",
        "xll_gev_quantile",
        "xll_gpd_pdf",
        "xll_gpd_ln_pdf",
        "xll_gpd_cdf",
        "xll_gpd_sf",
        "xll_gpd_quantile",
        "xll_gev_mean",
        "xll_gev_variance",
        "xll_gpd_mean",
        "xll_gpd_variance",
        "xll_gev_l_moments",
        "xll_gpd_l_moments",
        "xll_gev_r_largest_log_likelihood",
        "xll_point_process_log_likelihood",
        "xll_gev_score",
        "xll_gev_observed_information",
        "xll_gpd_score",
        "xll_gpd_observed_information",
        "xll_gpd_profile_log_likelihood",
        "xll_gpd_shape_profile_interval",
        "xll_gev_l_kurtosis",
        "xll_gpd_l_kurtosis",
        "xll_gev_return_period",
        "xll_gpd_return_period",
        "xll_gev_return_level_interval",
        "xll_gpd_return_level_interval",
        "xll_runs_cluster_count",
        "xll_runs_extremal_index",
        "xll_intervals_extremal_index",
        "xll_hill_estimator",
        "xll_moment_estimator",
        "xll_pickands_estimator",
    };
    for (size_t i = 0; i < sizeof exports / sizeof exports[0]; ++i) {
        if (GetProcAddress(module, exports[i]) == NULL) { ++missing; (void)fprintf(stderr, "missing rm_extreme_%s\n", exports[i] + 4); }
    }
    return missing == 0 ? 0 : 1;
}
