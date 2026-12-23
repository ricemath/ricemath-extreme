# ricemath-extreme

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library helps you estimate how large rare floods, storm gusts, and other unusual events can be.
Use it to turn measurements into chances and planning levels.

**What you can do with it:**

- Find a planning height, called a <abbr title="A level passed once per chosen period on average.">return level</abbr>, with [gev_return_level](#gev_return_level) or [gpd_return_level](#gpd_return_level).
- Find the chance of passing a height with [gev_sf](#gev_sf) or [gpd_sf](#gpd_sf).
- Find a curve that describes your measurements, called a [probability distribution](https://en.wikipedia.org/wiki/Probability_distribution), with [gev_fit_pwm](#gev_fit_pwm) or [gpd_fit_mle](#gpd_fit_mle).
- Summarize measurements with [sample_l_moments](#sample_l_moments), which returns [L-moments](https://en.wikipedia.org/wiki/L-moment).
- Explore where to start studying the largest values with [mean_excess](#mean_excess).

**Who uses it:**

- Water engineers estimate the river height that a flood wall must withstand.
- Structural engineers estimate rare wind loads on buildings.
- Climate scientists compare unusually heavy rainfall across years.

**Main topics:**

- [Extreme value theory](https://en.wikipedia.org/wiki/Extreme_value_theory) describes unusually large or small measurements.
- The [generalised extreme value distribution (GEV)](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution) describes the largest measurement in each time block.
- The [generalised Pareto distribution (GPD)](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution) describes values above a chosen high level.
- [L-moments](https://en.wikipedia.org/wiki/L-moment) summarize measurements and help fit a curve.
- [Maximum likelihood](https://en.wikipedia.org/wiki/Maximum_likelihood_estimation) fits a curve by seeking the best score for the observed measurements.
- A [return period](https://en.wikipedia.org/wiki/Return_period) describes the average wait between events above a level.

For example, `gpd_mean(10.0_f64, 2.0, 0.5)` returns `Ok(14.0)`.
If your measurements are in metres, the average value above the chosen level of 10 metres is 14 metres for this curve.

## Words to know

- **[Extreme value](https://en.wikipedia.org/wiki/Extreme_value_theory):** a very large (or very small) value in your data, such as the highest river level of a year.
- **[Block maximum](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution):** the largest value in a block of time, for example the highest level in one year.
- **[Distribution](https://en.wikipedia.org/wiki/Probability_distribution):** a rule that tells how likely each value is. You can draw it as a curve.
- **[GEV (generalised extreme value) distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution):** a curve for block maxima. It has three numbers: [location](https://en.wikipedia.org/wiki/Location_parameter), [scale](https://en.wikipedia.org/wiki/Scale_parameter) and [shape](https://en.wikipedia.org/wiki/Shape_parameter).
- **[GPD (generalised Pareto distribution)](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution):** a curve for the <abbr title="The distances of observations above a threshold.">excesses</abbr> above a high <abbr title="A chosen value above which observations are studied.">threshold</abbr>. It has a <abbr title="A chosen value above which observations are studied.">threshold</abbr>, a scale and a shape.
- **[Location (`loc`)](https://en.wikipedia.org/wiki/Location_parameter):** where the curve sits on the number line. It uses the unit of your data.
- **[Scale](https://en.wikipedia.org/wiki/Scale_parameter):** how wide the curve is. It uses the unit of your data and must be above 0.
- **[Shape](https://en.wikipedia.org/wiki/Shape_parameter):** how heavy the [tail](https://en.wikipedia.org/wiki/Survival_function) is. A shape above 0 means very large values can happen. A shape below 0 means there is a top limit. A shape of 0 is the middle case.
- **[Tail](https://en.wikipedia.org/wiki/Survival_function):** the far end of the curve, where the rare large values are.
- **<abbr title="A chosen value above which observations are studied.">Threshold</abbr>:** a high value. For the GPD, only the data above it count.
- **<abbr title="The distance of an observation above a threshold.">Excess</abbr>:** how far a value is above the threshold.
- **[Density (PDF)](https://en.wikipedia.org/wiki/Probability_density_function):** how tightly the probability is packed near a value.
- **[Cumulative probability (CDF)](https://en.wikipedia.org/wiki/Cumulative_distribution_function):** the chance that a value is at most `x`.
- **[Survival probability (SF)](https://en.wikipedia.org/wiki/Survival_function):** the chance that a value is above `x`. It is 1 minus the cumulative probability.
- **[Quantile](https://en.wikipedia.org/wiki/Quantile):** the value that has a given cumulative probability.
- **[Return period](https://en.wikipedia.org/wiki/Return_period):** the average time between events that pass a level. A 100-year level is passed once in 100 years, on average.
- **[Return level](https://en.wikipedia.org/wiki/Return_period):** the level that goes with a return period.
- **<abbr title="The fraction of observations above the threshold.">Rate</abbr>:** the share of your observations that are above the threshold. It is above 0 and at most 1.
- **[Log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function):** a score of how well a curve fits your data. A higher score is a better fit.
- **[L-moments](https://en.wikipedia.org/wiki/L-moment):** a few numbers that sum up a [sample](https://en.wikipedia.org/wiki/Sample_(statistics)). Odd large values disturb them less than they disturb the usual [moments](https://en.wikipedia.org/wiki/Moment_(mathematics)).
- **<abbr title="Averages that weight observations by their position in the sorted sample.">PWM (probability-weighted moments)</abbr>:** a way to fit a curve from the L-moments.
- **[Maximum likelihood (MLE)](https://en.wikipedia.org/wiki/Maximum_likelihood_estimation):** a way to fit a curve by looking for the numbers with the best log-likelihood score.
- **<abbr title="The average distance of observations above a chosen threshold.">Mean excess</abbr>:** the average of the excesses above a threshold. You use it to choose a threshold.
- **[Sorted data](https://en.wikipedia.org/wiki/Sorting_algorithm):** values in ascending order, smallest first.

- **[Mean](https://en.wikipedia.org/wiki/Expected_value):** the average predicted by a curve.
- **[Variance](https://en.wikipedia.org/wiki/Variance):** the average squared distance from the mean.
- **[Natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm):** the logarithm with base `e`.
- **[Gamma function](https://en.wikipedia.org/wiki/Gamma_function):** a function that extends factorials beyond whole numbers.
- **[Probability](https://en.wikipedia.org/wiki/Probability):** a chance expressed from 0 to 1.
- **<abbr title="A number that is neither infinite nor undefined.">Finite</abbr>:** a requirement for all numerical inputs.
- **[Weighted sum](https://en.wikipedia.org/wiki/Linear_combination):** a sum in which each value has its own multiplier.
- **[Numerical stability](https://en.wikipedia.org/wiki/Numerical_stability):** how a calculation controls errors from rounding.
- **[Convergence](https://en.wikipedia.org/wiki/Iterative_method):** when repeated search steps approach a solution.
- **[Gumbel distribution](https://en.wikipedia.org/wiki/Gumbel_distribution):** the GEV curve with shape 0.
- **<abbr title="The range of values where a curve can assign nonzero density.">Support</abbr>:** the allowed range of a distribution.
- **[Parameter](https://en.wikipedia.org/wiki/Statistical_parameter):** a number that selects a curve, such as its location or scale.
- **[Sample](https://en.wikipedia.org/wiki/Sample_(statistics)):** the measurements supplied to a calculation.
- **[Skewness](https://en.wikipedia.org/wiki/Skewness):** how a curve differs on its two sides; L-skewness measures this with L-moments.
- **<abbr title="A result that cannot be represented as a finite value of the chosen number type.">Overflow</abbr>:** a possible reason that a calculation has no value.

## How the parts fit together

- For one largest value per time block, sort your data and call [gev_fit_pwm](#gev_fit_pwm), or call [gev_fit_mle](#gev_fit_mle) with data in any order.
- For values above a high threshold, first compare [mean_excess](#mean_excess) at several thresholds. Choose the threshold yourself, keep the observations at or above it, then call [gpd_fit_pwm](#gpd_fit_pwm) on sorted data or [gpd_fit_mle](#gpd_fit_mle) in any order.
- Use the fitted `loc`, `scale`, and `shape` in the matching distribution functions. Call [gev_sf](#gev_sf) for a chance above a level, or [gev_quantile](#gev_quantile) for a level from a chance. Use [gpd_sf](#gpd_sf) and [gpd_quantile](#gpd_quantile) for threshold observations.
- Use [gev_return_level](#gev_return_level) or [gpd_return_level](#gpd_return_level) for a planning period. A return period is an average wait, not a schedule.
- Check the summaries with [sample_l_moments](#sample_l_moments) and [gev_l_moments](#gev_l_moments) or [gpd_l_moments](#gpd_l_moments). Compare candidate curves on the same data with [gev_log_likelihood](#gev_log_likelihood) or [gpd_log_likelihood](#gpd_log_likelihood).

![Two routes from measurements through a GEV or GPD fit to chances and planning levels.](../images/extreme-workflow.svg)

![A time series shows one maximum per block and observations above a threshold as two ways to select rare events; illustration, not to scale.](../images/event-selection.svg)

## GEV distribution

These functions work on the curve for block maxima, such as the highest level of each year.

### gev_pdf

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

**More detail:** This is the height of the [GEV distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution) density curve for block maxima. Probability over an interval comes from the area under that curve. Density is zero outside the support; it is not the chance of one exact value.

**How it fits:** Call [gev_fit_pwm](#gev_fit_pwm) to estimate the curve first. Use [gev_cdf](#gev_cdf) for a probability or [gev_ln_pdf](#gev_ln_pdf) for a log density.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 beyond the end of the curve.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type.

**Method:** Evaluates the GEV density formula.

### gev_ln_pdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**More detail:** This evaluates the natural logarithm of the [GEV distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution) density directly. Adding log densities gives a sample score without multiplying many small numbers. A zero density has no finite logarithm, so points outside the support give an error.

**How it fits:** Use [gev_log_likelihood](#gev_log_likelihood) to sum these values over a sample. Use [gev_pdf](#gev_pdf) when you need the curve height.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

**Method:** Takes the log of the GEV density in one step, so no precision is lost.

### gev_cdf

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

**More detail:** This evaluates the [cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function) for block maxima. It gives the probability at or below the supplied value. The result stays between 0 and 1, including at the support ends.

**How it fits:** Use [gev_sf](#gev_sf) for the chance above a value. Use [gev_quantile](#gev_quantile) to reverse this calculation.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GEV cumulative formula.

### gev_sf

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

**More detail:** This evaluates the [survival function](https://en.wikipedia.org/wiki/Survival_function) for block maxima. It computes the upper chance directly to avoid losing small probabilities by subtracting from 1. The result stays between 0 and 1.

**How it fits:** Use [gev_cdf](#gev_cdf) for the chance below a value. Call [gev_return_level](#gev_return_level) when you start with a return period.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

### gev_quantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**More detail:** This reverses the [cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function). The input is a probability from 0 to 1, rather than a percentage. An endpoint probability succeeds only when the corresponding support end is finite.

**How it fits:** Use [gev_cdf](#gev_cdf) to turn the result back into a chance. Use [gev_return_level](#gev_return_level) when the input is a period.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that a block maximum stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above.

**Method:** Inverts the GEV cumulative formula.

## GPD distribution

These functions work on the excesses above a threshold. Here `loc` is the threshold.

### gpd_pdf

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

**More detail:** This is the height of the [GPD distribution](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution) density curve for observations above the threshold. Probability over an interval comes from the area under that curve. Density is zero outside the support; it is not the chance of one exact value.

**How it fits:** Call [gpd_fit_pwm](#gpd_fit_pwm) to estimate the curve first. Use [gpd_cdf](#gpd_cdf) for a probability or [gpd_ln_pdf](#gpd_ln_pdf) for a log density.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD density formula.

### gpd_ln_pdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**More detail:** This evaluates the natural logarithm of the [GPD distribution](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution) density directly. Adding log densities gives a sample score without multiplying many small numbers. A zero density has no finite logarithm, so points outside the support give an error.

**How it fits:** Use [gpd_log_likelihood](#gpd_log_likelihood) to sum these values over a sample. Use [gpd_pdf](#gpd_pdf) when you need the curve height.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

**Method:** Takes the log of the GPD density in one step.

### gpd_cdf

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

**More detail:** This evaluates the [cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function) for observations above the threshold. It gives the probability at or below the supplied value. The result stays between 0 and 1, including at the support ends.

**How it fits:** Use [gpd_sf](#gpd_sf) for the chance above a value. Use [gpd_quantile](#gpd_quantile) to reverse this calculation.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD cumulative formula.

### gpd_sf

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

**More detail:** This evaluates the [survival function](https://en.wikipedia.org/wiki/Survival_function) for observations above the threshold. It computes the upper chance directly to avoid losing small probabilities by subtracting from 1. The result stays between 0 and 1.

**How it fits:** Use [gpd_cdf](#gpd_cdf) for the chance below a value. Call [gpd_return_level](#gpd_return_level) when you start with a return period.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD survival formula.

### gpd_quantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**More detail:** This reverses the [cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function). The input is a probability from 0 to 1, rather than a percentage. An endpoint probability succeeds only when the corresponding support end is finite.

**How it fits:** Use [gpd_cdf](#gpd_cdf) to turn the result back into a chance. Use [gpd_return_level](#gpd_return_level) when the input is a period.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that an excess stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above).

**Method:** Inverts the GPD cumulative formula.

## Means and variances

These functions tell you the average and the spread of a curve that you already know.

### gev_mean

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

**More detail:** This is the [expected value](https://en.wikipedia.org/wiki/Expected_value) of the [GEV distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution). It describes the long-run average, rather than a rare planning level. A finite mean requires shape below 1.

**How it fits:** Use [gev_variance](#gev_variance) for spread. Use [gev_return_level](#gev_return_level) for a rare planning level.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

**Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

### gev_variance

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

**More detail:** This is the [variance](https://en.wikipedia.org/wiki/Variance) of the [GEV distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution). It averages squared distances from the mean, so its unit is the square of the data unit. It does not depend on location, and a finite value requires shape below 1/2.

**How it fits:** Use [gev_mean](#gev_mean) for the centre of the curve. Use [gev_l_moments](#gev_l_moments) for summaries based on L-moments.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

**Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

### gpd_mean

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

**More detail:** This is the [expected value](https://en.wikipedia.org/wiki/Expected_value) of the [GPD distribution](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution). It describes the long-run average, rather than a rare planning level. A finite mean requires shape below 1.

**How it fits:** Use [gpd_variance](#gpd_variance) for spread. Use [gpd_return_level](#gpd_return_level) for a rare planning level.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

**Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

### gpd_variance

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

**More detail:** This is the [variance](https://en.wikipedia.org/wiki/Variance) of the [GPD distribution](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution). It averages squared distances from the mean, so its unit is the square of the data unit. It does not depend on location, and a finite value requires shape below 1/2.

**How it fits:** Use [gpd_mean](#gpd_mean) for the centre of the curve. Use [gpd_l_moments](#gpd_l_moments) for summaries based on L-moments.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

**Method:** Evaluates the closed formula for the GPD variance.

## L-moments

L-moments are a few numbers that sum up a curve or a sample. The result has four fields: `l1` (the centre), `l2` (the spread), `l3` and `t3` (the lopsidedness; `t3` has no unit).

### gev_l_moments

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

**More detail:** These are the [L-moments](https://en.wikipedia.org/wiki/L-moment) predicted by the [GEV distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution). They describe centre, spread, and lopsidedness through weighted combinations of values in order. The ratio `t3 = l3 / l2` has no unit; finite L-moments require shape below 1.

**How it fits:** Compare with [sample_l_moments](#sample_l_moments) of sorted data. Use [gev_fit_pwm](#gev_fit_pwm) to estimate a curve from those summaries.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

**Method:** Evaluates the closed formulas for the GEV L-moments.

### gpd_l_moments

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

**More detail:** These are the [L-moments](https://en.wikipedia.org/wiki/L-moment) predicted by the [GPD distribution](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution). They describe centre, spread, and lopsidedness through weighted combinations of values in order. The ratio `t3 = l3 / l2` has no unit; finite L-moments require shape below 1.

**How it fits:** Compare with [sample_l_moments](#sample_l_moments) of sorted data. Use [gpd_fit_pwm](#gpd_fit_pwm) to estimate a curve from those summaries.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

**Method:** Evaluates the closed formulas for the GPD L-moments.

### sample_l_moments

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

**More detail:** This computes [L-moments](https://en.wikipedia.org/wiki/L-moment) from weighted sums of sorted observations. The first value is the sample mean; the next values describe spread and lopsidedness. At least 3 finite values are needed, and a constant sample has no L-skewness.

**How it fits:** Use [gev_fit_pwm](#gev_fit_pwm) or [gpd_fit_pwm](#gpd_fit_pwm) to turn sample summaries into a fitted curve. Compare with [gev_l_moments](#gev_l_moments) or [gpd_l_moments](#gpd_l_moments).

**Inputs:**
- `data` (data unit): your sample, in ascending order. At least 3 values, all finite.

**Result:** The four L-moment fields.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal.

**Method:** Computes the sample L-moments from weighted sums of the sorted data.

## Fitting a curve to data

These functions find the `loc`, `scale` and `shape` that suit your data. The result has the three fields `loc`, `scale` and `shape`.

### gev_fit_pwm

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

**More detail:** This uses [L-moments](https://en.wikipedia.org/wiki/L-moment) through <abbr title="Averages that weight observations by their position in the sorted sample.">probability-weighted moments</abbr> to match sample summaries to a [GEV distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution). The method uses the order of the observations, so you must sort them before the call. It needs at least 3 finite values and positive spread.

**How it fits:** Inspect [sample_l_moments](#sample_l_moments) before fitting. Use [gev_fit_mle](#gev_fit_mle) for a likelihood fit, then [gev_return_level](#gev_return_level) for a planning level.

**Inputs:**
- `data` (data unit): your block maxima, in ascending order. At least 3 values, all finite.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution.

**Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

### gpd_fit_pwm

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

**More detail:** This uses [L-moments](https://en.wikipedia.org/wiki/L-moment) through <abbr title="Averages that weight observations by their position in the sorted sample.">probability-weighted moments</abbr> to match sample summaries to a [GPD distribution](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution). The method uses the order of the observations, so you must sort them before the call. It needs at least 3 finite values and positive spread.

**How it fits:** Inspect [sample_l_moments](#sample_l_moments) before fitting. Use [gpd_fit_mle](#gpd_fit_mle) for a likelihood fit, then [gpd_return_level](#gpd_return_level) for a planning level.

**Inputs:**
- `data` (data unit): your values, in ascending order. At least 3 values, all finite and all at least the threshold.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above.

**Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

### gev_fit_mle

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

**More detail:** This uses [maximum likelihood estimation](https://en.wikipedia.org/wiki/Maximum_likelihood_estimation) to search for curve parameters with a high sample score. The search uses repeated numerical steps and accepts observations in any order. It needs at least 3 finite, nonconstant values and can report failure to converge.

**How it fits:** Use [gev_fit_pwm](#gev_fit_pwm) for a fit based on sorted observations. Check the returned curve with [gev_log_likelihood](#gev_log_likelihood) and [gev_return_level](#gev_return_level).

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 3 values, all finite, not all equal.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge.

**Method:** Maximum likelihood, with a numerical search.

### gpd_fit_mle

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

**More detail:** This uses [maximum likelihood estimation](https://en.wikipedia.org/wiki/Maximum_likelihood_estimation) to search for curve parameters with a high sample score. The search uses repeated numerical steps and accepts observations in any order. It needs at least 3 finite, nonconstant values and can report failure to converge.

**How it fits:** Use [gpd_fit_pwm](#gpd_fit_pwm) for a fit based on sorted observations. Check the returned curve with [gpd_log_likelihood](#gpd_log_likelihood) and [gpd_return_level](#gpd_return_level).

**Inputs:**
- `data` (data unit): your values, in any order. At least 3 values, all finite and all at least the threshold, not all equal.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge.

**Method:** Maximum likelihood, with a numerical search.

## Log-likelihood scores

A log-likelihood is a score of how well a curve fits your data. Use it to compare two curves.

### gev_log_likelihood

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

**More detail:** This adds the [log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function) contributions of the observations for supplied parameters. Compare scores on the same sample and in the same units. Each observation must have a finite log density inside the support.

**How it fits:** Use [gev_fit_mle](#gev_fit_mle) to estimate parameters. Use [gev_ln_pdf](#gev_ln_pdf) for a single contribution.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 1 value, all finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve.

**Method:** Adds up the log density of each value.

### gpd_log_likelihood

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

**More detail:** This adds the [log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function) contributions of the observations for supplied parameters. Compare scores on the same sample and in the same units. Each observation must have a finite log density inside the support.

**How it fits:** Use [gpd_fit_mle](#gpd_fit_mle) to estimate parameters. Use [gpd_ln_pdf](#gpd_ln_pdf) for a single contribution.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite and all inside the range of the curve.
- `threshold` (data unit): the high value that you chose. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve.

**Method:** Adds up the log density of each value.

## Return levels

A return level is the level that your data pass once in a given period, on average.

### gev_return_level

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

**More detail:** This uses the [return period](https://en.wikipedia.org/wiki/Return_period) to choose a GEV quantile. The chance of passing the result in one block is `1 / period`. The period must exceed 1 and is measured in the blocks used to select the maxima.

**How it fits:** First estimate parameters with [gev_fit_pwm](#gev_fit_pwm) or [gev_fit_mle](#gev_fit_mle). Use [gev_sf](#gev_sf) to find the chance above the result.

**Inputs:**
- `period` (number of blocks, such as years): finite, above 1.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type.

**Method:** Takes the quantile at `1 - 1 / period`.

### gpd_return_level

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

**More detail:** This combines the [return period](https://en.wikipedia.org/wiki/Return_period) with the rate of observations above the threshold. The conditional chance above the result is `1 / (period * rate)`. The period counts all observations, and `period * rate` must be at least 1.

**How it fits:** First select a threshold with help from [mean_excess](#mean_excess), then fit with [gpd_fit_pwm](#gpd_fit_pwm) or [gpd_fit_mle](#gpd_fit_mle). Use [gpd_sf](#gpd_sf) for the conditional chance above a level.

**Inputs:**
- `period` (number of observations): finite, above 0.
- `rate` (no unit): the share of observations above the threshold. Finite, above 0, at most 1.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold.

**Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

## Mean excess

The mean excess helps you to choose a threshold.

### mean_excess

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

**More detail:** This computes the average remaining distance above a threshold, a [conditional expectation](https://en.wikipedia.org/wiki/Conditional_expectation), from your measurements. It averages only the distances of values strictly above the supplied threshold. Values equal to the threshold do not count, and no exceedances gives an error.

**How it fits:** Compare several thresholds before calling [gpd_fit_pwm](#gpd_fit_pwm) or [gpd_fit_mle](#gpd_fit_mle). Compare the sample result with [gpd_mean_excess](#gpd_mean_excess) for a fitted curve.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite.
- `threshold` (data unit): finite.

**Result:** The average excess (data unit).

**It fails when:** `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold.

**Method:** Averages `x - threshold` over the values above the threshold.

### gpd_mean_excess

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

**More detail:** This computes the average remaining distance above a level, a [conditional expectation](https://en.wikipedia.org/wiki/Conditional_expectation), for a GPD curve. The remaining average distance varies linearly with that level while the level stays inside the support. A finite answer requires shape below 1 and a level at least as high as the threshold.

**How it fits:** Compare with [mean_excess](#mean_excess) on your observations. Use [gpd_mean](#gpd_mean) for the average observation including the threshold.

**Inputs:**
- `level` (data unit): finite, at least the threshold.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The average excess (data unit).

**It fails when:** An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`.

**Method:** Evaluates the closed formula `(scale + shape * (level - threshold)) / (1 - shape)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
