# Find an extreme value statistics function

Find Rust functions for generalized extreme value (GEV) block maxima and generalized Pareto (GPD) threshold exceedances, including probabilities, return levels, moments, parameter fits and mean residual life; levels and excesses keep your data unit.

## What you can compute

- [Compute GEV and GPD densities, probabilities, and quantiles](gev-gpd-probabilities-and-quantiles.md): Compute density, lower-tail probability, exceedance probability or a quantile from supplied parameters.
- [Compute return levels from return periods](return-levels-from-return-periods.md): Convert a period in blocks or observations to a level in the data unit.
- [Compute means, variances, and sample or distribution L-moments](moments-and-l-moments.md): Summarize a distribution or sorted sample using moments and Hosking L-moments.
- [Fit GEV and GPD parameters with PWM or maximum likelihood](fit-gev-gpd-parameters.md): Estimate parameters with Hosking probability-weighted moments (the L-moment method) or maximum likelihood.
- [Compute mean excess to assess a threshold](mean-excess-for-threshold-selection.md): Compare sample mean residual life with a GPD mean-excess line.
- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Give each input a standard deviation and get the standard deviation of the result. Plain calls do not change.

## Which function do I need?

| Question or search term | Functions | Guide |
|---|---|---|
| What fraction lies below a level? CDF, cumulative distribution, lower tail | `gev_cdf`, `gpd_cdf` | [Probabilities](gev-gpd-probabilities-and-quantiles.md) |
| What fraction exceeds a level? Survival function, exceedance probability, upper tail | `gev_sf`, `gpd_sf` | [Exceedance probabilities](gev-gpd-probabilities-and-quantiles.md) |
| What is the density or log density? PDF, log PDF | `gev_pdf`, `gpd_pdf`, `gev_ln_pdf`, `gpd_ln_pdf` | [Densities](gev-gpd-probabilities-and-quantiles.md) |
| What value has a given cumulative probability? Percentile, quantile, inverse CDF | `gev_quantile`, `gpd_quantile` | [Quantiles](gev-gpd-probabilities-and-quantiles.md) |
| What is the design flood or wind level? Return period, return level | `gev_return_level`, `gpd_return_level` | [Return levels](return-levels-from-return-periods.md) |
| What are the expected value and variance? Mean, spread | `gev_mean`, `gpd_mean`, `gev_variance`, `gpd_variance` | [Moments](moments-and-l-moments.md) |
| How do I compute L-location, L-scale or L-skewness? Hosking L-moments | `sample_l_moments`, `gev_l_moments`, `gpd_l_moments` | [L-moments](moments-and-l-moments.md) |
| How do I estimate distribution parameters? PWM, probability-weighted moments, L-moment fit, MLE, maximum likelihood | `gev_fit_pwm`, `gpd_fit_pwm`, `gev_fit_mle`, `gpd_fit_mle` | [Parameter fits](fit-gev-gpd-parameters.md) |
| How do I assess a peaks-over-threshold model? Mean excess, mean residual life | `mean_excess`, `gpd_mean_excess` | [Threshold assessment](mean-excess-for-threshold-selection.md) |

Use GEV functions for block maxima and GPD functions for observations over a known threshold. The shape follows Coles: positive shape gives a heavy upper tail. Gumbel is the zero-shape GEV case; exponential is the zero-shape GPD case. For scipy comparisons, `genextreme` uses `c = -shape` and `genpareto` uses `c = shape`.

See the [README function index](../../README.md#find-a-function) for the complete root API table, including log-likelihood evaluation. Each task page lists inputs, units, errors and measured fixture results. The [validation report](../validation-report.json) records fixture coverage; it does not establish an error bound for every input.
