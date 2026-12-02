/* C99 example; tools/gate.sh compares its output with docs/c-api.md. */
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    const double loc = 10.0;
    const double scale = 2.0;
    const double shape = 0.1;
    const double cov[9] = {0.04, 0, 0, 0, 0.02, 0, 0, 0, 0.01};
    const double sample[8] = {8.1, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8};
    const double excess[4] = {1, 2, 3, 6};
    double level;
    double out;
    double a;
    double b;
    double c;
    float single;
    rm_extreme_l_moments lm;
    rm_extreme_params fit;
    rm_extreme_error_detail detail;
    int32_t code;
    if (rm_extreme_gev_quantile(0.99, loc, scale, shape, &level, NULL)) {
        return 1;
    }
    printf("gev_quantile: %.15g\n", level);
    if (rm_extreme_gev_cdf(level, loc, scale, shape, &out, NULL)) {
        return 1;
    }
    printf("gev_cdf: %.15g\n", out);
    if (rm_extreme_gev_return_level(100, loc, scale, shape, &out, NULL)) {
        return 1;
    }
    printf("gev_return_level: %.15g\n", out);
    if (rm_extreme_gev_return_level_gradient(100, loc, scale, shape,
                                           &a, &b, &c, NULL)) {
        return 1;
    }
    printf("gev_return_level_gradient: %.15g %.15g %.15g\n", a, b, c);
    if (rm_extreme_gev_return_level_variance(100, loc, scale, shape,
                                           cov, &out, NULL)) {
        return 1;
    }
    printf("gev_return_level_variance: %.15g\n", out);
    if (rm_extreme_gev_l_moments(loc, scale, shape, &lm, NULL)) {
        return 1;
    }
    printf("gev_l_moments: %.15g %.15g %.15g %.15g\n", lm.l1, lm.l2, lm.l3, lm.t3);
    if (rm_extreme_sample_l_moments(sample, 8, &lm, NULL)) {
        return 1;
    }
    printf("sample_l_moments: %.15g %.15g %.15g %.15g\n", lm.l1, lm.l2, lm.l3, lm.t3);
    if (rm_extreme_gev_fit_pwm(sample, 8, &fit, NULL)) {
        return 1;
    }
    printf("gev_fit_pwm: %.15g %.15g %.15g\n", fit.loc, fit.scale, fit.shape);
    if (rm_extreme_mean_excess(excess, 4, 2, &out, NULL)) {
        return 1;
    }
    printf("mean_excess: %.15g\n", out);
    if (rm_extreme_gev_quantile_f32(0.99f, 10.0f, 2.0f, 0.1f, &single, NULL)) {
        return 1;
    }
    printf("gev_quantile_f32: %.9g\n", (double)single);
    code = rm_extreme_gev_mean(loc, scale, 1, &out, NULL);
    printf("gev_mean error: code=%" PRId32 " kind=%" PRId32 " %s\n",
           code, rm_extreme_error_kind(code), rm_extreme_error_kind_name(code));
    if (code != RM_EXTREME_NO_VALUE) {
        return 1;
    }
    code = rm_extreme_gev_cdf(level, loc, -1, shape, &out, &detail);
    printf("gev_cdf error: code=%" PRId32 " kind=%" PRId32 " %s position=%" PRId32
           " field=%s reason=%s\n", code, rm_extreme_error_kind(code),
           rm_extreme_error_kind_name(code), code / 256 - 1, detail.field, detail.reason);
    if (code != 769) {
        return 1;
    }
    return 0;
}
