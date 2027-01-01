# ricemath-extreme-capi

The C library of ricemath-extreme. The page `docs/c-api.md` is the full guide.

## Number types

Each function with real numbers has a `double` call. Three more forms exist for the scalar functions that the list `docs/number-forms.tsv` marks.

- `_f32` takes and gives `float`. Every function has it.
- `_ratio` takes the struct `rm_ratio { int64_t num; int64_t den; }` for each real parameter. A ratio is rounded one time to `double`. A result that is exact is an `rm_ratio`. A result that does not fit in it is an error. A denominator of 0 is an error. A ratio with an integer value that `double` cannot hold is an error when the result is rounded; exact-result forms retain that integer.
- `_i64` takes an `int64_t` for each real parameter and gives what `_ratio` gives. It is necessary because C changes an `int64_t` to `double` with no message, also above 2^53. `_i64` refuses an integer that `double` cannot hold, for example 2^53 + 1, with kind 1 and the position of the parameter. An `int32_t` goes into `_i64` with no loss.

```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    float single;
    double rounded;
    rm_ratio exact;
    const rm_ratio ten = {10, 1}, two = {2, 1}, half = {1, 2};
    rm_extreme_gev_cdf_f32(0.0f, 0.0f, 1.0f, 0.0f, &single, NULL);
    printf("f32: %.7g\n", (double)single);
    rm_extreme_gev_cdf_i64(0, 0, 1, 0, &rounded, NULL);
    printf("i64: %.15g\n", rounded);
    rm_extreme_gpd_mean_ratio(ten, two, half, &exact, NULL);
    printf("ratio: %lld/%lld\n", (long long)exact.num, (long long)exact.den);
    printf("2^53 + 1: code=%d\n", (int)rm_extreme_gev_cdf_i64(9007199254740993LL, 0, 1, 0, &rounded, NULL));
    return 0;
}
```

Output:

```text
f32: 0.3678795
i64: 0.367879441171442
ratio: 14/1
2^53 + 1: code=257
```

These functions have no `_ratio` or `_i64` form, because their input is a list, a structure or an array that the binding cannot carry without an allocation by the library, or because their result is not one number: `rm_extreme_gev_fit_mle`, `rm_extreme_gpd_fit_mle`, `rm_extreme_gpd_profile_log_likelihood`, `rm_extreme_gpd_shape_profile_interval`, `rm_extreme_gev_log_likelihood`, `rm_extreme_gpd_log_likelihood`, `rm_extreme_gev_r_largest_log_likelihood`, `rm_extreme_point_process_log_likelihood`, `rm_extreme_gev_score`, `rm_extreme_gev_observed_information`, `rm_extreme_gpd_score`, `rm_extreme_gpd_observed_information`, `rm_extreme_gev_l_moments`, `rm_extreme_gpd_l_moments`, `rm_extreme_gev_fit_pwm`, `rm_extreme_gpd_fit_pwm`, `rm_extreme_gev_return_level_gradient`, `rm_extreme_gev_return_level_variance`, `rm_extreme_gpd_return_level_gradient`, `rm_extreme_gpd_return_level_variance`, `rm_extreme_gev_return_level_interval`, `rm_extreme_gpd_return_level_interval`, `rm_extreme_sample_l_moments`, `rm_extreme_runs_cluster_count`, `rm_extreme_runs_extremal_index`, `rm_extreme_intervals_extremal_index`, `rm_extreme_mean_excess`, `rm_extreme_hill_estimator`, `rm_extreme_moment_estimator`, `rm_extreme_pickands_estimator`.
