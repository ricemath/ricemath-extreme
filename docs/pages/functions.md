# ricemath-extreme

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

## In plain words

This library helps you plan for rare, large events, such as a flood or a storm gust, when your records hold only a few of them. It fits a simple curve to your measurements, and the curve gives you numbers about the rare events.

**What you can do with it:**
- Find the [return level](https://en.wikipedia.org/wiki/Return_period): the height that a flood or a gust passes once in 100 years. Use [gev_return_level](#gev_return_level) for <abbr title="The largest value in each block of time, such as the highest river level of each year.">yearly maxima</abbr>. Use [gpd_return_level](#gpd_return_level) for all values above a high <abbr title="A high value that you choose. Only the data above it count for the GPD fit.">threshold</abbr>.
- Fit a curve to your yearly maxima: [gev_fit_pwm](#gev_fit_pwm) is quick and stable, and [gev_fit_mle](#gev_fit_mle) gives the best fit when you have enough data.
- Fit a curve to the values above a threshold: [gpd_fit_pwm](#gpd_fit_pwm) or [gpd_fit_mle](#gpd_fit_mle).
- Choose the threshold: look at the <abbr title="The average distance of the values above a threshold. Where it grows in a straight line, a GPD curve fits.">mean excess</abbr> from [mean_excess](#mean_excess) for several thresholds.
- Find how likely a level is, or find the level that goes with a chosen chance: [gev_cdf](#gev_cdf), [gev_sf](#gev_sf), [gev_quantile](#gev_quantile), and [gpd_cdf](#gpd_cdf), [gpd_sf](#gpd_sf), [gpd_quantile](#gpd_quantile) for the values above a threshold.
- Draw a curve, or get its average and spread: [gev_pdf](#gev_pdf), [gpd_pdf](#gpd_pdf), [gev_mean](#gev_mean), [gev_variance](#gev_variance), [gpd_mean](#gpd_mean), [gpd_variance](#gpd_variance).
- Sum up your sample in a few numbers, the [L-moments](https://en.wikipedia.org/wiki/L-moment): [sample_l_moments](#sample_l_moments).
- Score how well a curve fits your data, to compare two curves: [gev_log_likelihood](#gev_log_likelihood), [gpd_log_likelihood](#gpd_log_likelihood).

**Who uses it:**
- Hydrologists and civil engineers: they size a levee, a spillway or a bridge for the flood that comes once in 100 years.
- Wind and structural engineers: they find the wind speed that a mast or a building must hold once in 100 years.
- Climate and weather scientists: they judge how rare a heavy rain or a heat wave is.
- Insurers and risk analysts: they price the risk of rare, very large losses.

**Main topics:**
- [Extreme value theory](https://en.wikipedia.org/wiki/Extreme_value_theory): the part of statistics that studies the rare, largest values of a data set.
- [Generalized extreme value (GEV) distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution): the curve for block maxima, such as the highest level of each year. The [Fisher–Tippett–Gnedenko theorem](https://en.wikipedia.org/wiki/Fisher%E2%80%93Tippett%E2%80%93Gnedenko_theorem) says why this curve fits.
- [Generalized Pareto distribution (GPD)](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution): the curve for the amounts by which values pass a high threshold. The [Pickands–Balkema–de Haan theorem](https://en.wikipedia.org/wiki/Pickands%E2%80%93Balkema%E2%80%93De_Haan_theorem) says why this curve fits.
- [Return period](https://en.wikipedia.org/wiki/Return_period): the average time between events that pass a level. The level is the return level.
- [L-moments](https://en.wikipedia.org/wiki/L-moment): a few numbers that sum up a sample, which odd large values disturb less than the usual moments. The library fits a curve from them (<abbr title="Probability-weighted moments: sums of the sorted data with weights that depend on the rank of each value. The L-moments come from them.">PWM</abbr> fit).
- [Maximum likelihood estimation](https://en.wikipedia.org/wiki/Maximum_likelihood_estimation): fit a curve by looking for the numbers that make your data most likely.
- [Probability density](https://en.wikipedia.org/wiki/Probability_density_function), [cumulative distribution](https://en.wikipedia.org/wiki/Cumulative_distribution_function), [survival](https://en.wikipedia.org/wiki/Survival_function) and [quantile](https://en.wikipedia.org/wiki/Quantile_function) functions: four ways to read the same curve.

![Two charts of one made-up series of daily river levels over three years. The top chart circles the highest value of each year. The bottom chart marks every value above a high threshold.](../images/blocks-and-threshold.svg)

The two ways to pick the rare values from one series: the highest value of each block (then use the GEV functions) or every value above a threshold (then use the GPD functions). Illustration, not to scale.

**A small example.** Yearly maxima follow a GEV curve with `loc` 10, `scale` 2 and `shape` 0.1. What level does a yearly maximum pass once in 100 years? And how likely is it that one year passes that level?

```rust
use ricemath_extreme::{gev_return_level, gev_sf};
let level = gev_return_level(100.0_f64, 10.0, 2.0, 0.1)?;
let chance = gev_sf(level, 10.0, 2.0, 0.1)?;
println!("100-block return level: {level:.4}");
println!("exceedance probability: {chance:.4}");
```

```text
100-block return level: 21.6820
exceedance probability: 0.0100
```

The answer is 21.6820 in the unit of your data. A yearly maximum passes this level with a chance of 0.0100, which is 1 in 100.

## Words to know

- **[Extreme value](https://en.wikipedia.org/wiki/Extreme_value_theory):** a very large (or very small) value in your data, such as the highest river level of a year.
- **Block maximum:** the largest value in a block of time, for example the highest level in one year.
- **[Distribution](https://en.wikipedia.org/wiki/Probability_distribution):** a rule that tells how likely each value is. You can draw it as a curve.
- **[GEV (generalised extreme value) distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution):** a curve for block maxima. It has three numbers: location, scale and shape.
- **[GPD (generalised Pareto distribution)](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution):** a curve for the excesses above a high threshold. It has a threshold, a scale and a shape.
- **[Location](https://en.wikipedia.org/wiki/Location_parameter) (`loc`):** where the curve sits on the number line. It uses the unit of your data.
- **[Scale](https://en.wikipedia.org/wiki/Scale_parameter):** how wide the curve is. It uses the unit of your data and must be above 0.
- **[Shape](https://en.wikipedia.org/wiki/Shape_parameter):** how heavy the tail is. A shape above 0 means very large values can happen (a [heavy tail](https://en.wikipedia.org/wiki/Heavy-tailed_distribution)). A shape below 0 means there is a top limit. A shape of 0 is the middle case, the [Gumbel distribution](https://en.wikipedia.org/wiki/Gumbel_distribution).
- **Tail:** the far end of the curve, where the rare large values are.
- **Threshold:** a high value. For the GPD, only the data above it count.
- **Excess:** how far a value is above the threshold.
- **[Density (PDF)](https://en.wikipedia.org/wiki/Probability_density_function):** how tightly the probability is packed near a value.
- **[Cumulative probability (CDF)](https://en.wikipedia.org/wiki/Cumulative_distribution_function):** the chance that a value is at most `x`.
- **[Survival probability (SF)](https://en.wikipedia.org/wiki/Survival_function):** the chance that a value is above `x`. It is 1 minus the cumulative probability.
- **[Quantile](https://en.wikipedia.org/wiki/Quantile_function):** the value that has a given cumulative probability.
- **[Return period](https://en.wikipedia.org/wiki/Return_period):** the average time between events that pass a level. A 100-year level is passed once in 100 years, on average.
- **Return level:** the level that goes with a return period.
- **Rate:** the share of your observations that are above the threshold. It is above 0 and at most 1.
- **[Log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Log-likelihood):** a score of how well a curve fits your data. A higher score is a better fit.
- **[L-moments](https://en.wikipedia.org/wiki/L-moment):** a few numbers that sum up a sample. Odd large values disturb them less than they disturb the usual moments.
- **PWM (probability-weighted moments):** a way to fit a curve from the L-moments.
- **[L-skewness](https://en.wikipedia.org/wiki/L-moment) (`t3`):** an L-moment number for how lopsided a curve or a sample is. It is between -1 and 1 and has no unit. See also [skewness](https://en.wikipedia.org/wiki/Skewness).
- **[Maximum likelihood](https://en.wikipedia.org/wiki/Maximum_likelihood_estimation):** a way to fit a curve by looking for the numbers with the best log-likelihood score.
- **[Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method_in_optimization):** a step-by-step search that uses the slope and the bend of a score to move to its top.
- **Mean excess:** the average of the excesses above a threshold. You use it to choose a threshold.
- **[Mean](https://en.wikipedia.org/wiki/Expected_value):** the average value of a curve.
- **[Variance](https://en.wikipedia.org/wiki/Variance):** how much a curve spreads around its mean. It uses the square of the data unit.
- **[Gamma function](https://en.wikipedia.org/wiki/Gamma_function):** a smooth extension of the factorial. The formulas for the GEV mean and variance use it.
- **Sorted data:** values in ascending order, smallest first.

## How the parts fit together

![A flow chart. Block maxima go to sample_l_moments for a first look, then to gev_fit_pwm or gev_fit_mle, which give loc, scale and shape. Those feed the GEV functions. Values above a threshold go to gpd_fit_pwm or gpd_fit_mle, then to the GPD functions. mean_excess helps to choose the threshold, and the log-likelihood functions score a fit in either lane.](../images/call-map.svg)

- **Pick your data first.** Take the largest value of each block (a year, for example) and use the GEV functions. Or take every value above a high threshold and use the GPD functions. Use [mean_excess](#mean_excess) to help you choose the threshold.
- **Look at the sample.** [sample_l_moments](#sample_l_moments) sums up sorted data in four numbers before you fit anything.
- **Fit a curve.** [gev_fit_pwm](#gev_fit_pwm) and [gpd_fit_pwm](#gpd_fit_pwm) need ascending data and are quick. [gev_fit_mle](#gev_fit_mle) and [gpd_fit_mle](#gpd_fit_mle) take data in any order and use a numerical search. Each fit gives `loc`, `scale` and `shape`.
- **Use the fitted numbers.** Pass `loc`, `scale` and `shape` to any other function: [gev_return_level](#gev_return_level) and [gpd_return_level](#gpd_return_level) for return levels; [gev_cdf](#gev_cdf), [gev_sf](#gev_sf) and [gev_quantile](#gev_quantile) (and the three GPD twins) for chances and levels; [gev_pdf](#gev_pdf) and [gpd_pdf](#gpd_pdf) to draw the curve; [gev_mean](#gev_mean) and its relatives for the average and the spread.
- **Compare curves.** [gev_log_likelihood](#gev_log_likelihood) and [gpd_log_likelihood](#gpd_log_likelihood) give a score for any curve, for example one that you fixed by hand and one that a fit found. The log-density functions [gev_ln_pdf](#gev_ln_pdf) and [gpd_ln_pdf](#gpd_ln_pdf) are the terms of that score.
- **Check a fit.** Compare the L-moments of the curve ([gev_l_moments](#gev_l_moments), [gpd_l_moments](#gpd_l_moments)) with the L-moments of your data. For a GPD, compare [gpd_mean_excess](#gpd_mean_excess) with [mean_excess](#mean_excess).
- **Use instead of:** [gev_return_level](#gev_return_level) instead of [gev_quantile](#gev_quantile) when you think in return periods and not in probabilities. [gev_sf](#gev_sf) instead of `1 - gev_cdf` for very small chances.

Each function has a plain `f64` form; for example, `gpd_mean(10.0, 2.0, 0.5)` returns `14.0`. A function with a native generic number type also accepts `f32`; `gpd_mean(10.0_f32, 2.0, 0.5)` returns `14.0_f32`. The `_u` form takes measured numbers, and the `_ratio` form takes integers and exact ratios. A ratio result is exact when the list says `exact`; otherwise the function gives the plain result after one rounding to `f64`. A 64-bit integer that `f64` cannot hold is an error. See `docs/number-forms.tsv` for the complete list.

## Numbers with an uncertainty

The plain functions take plain numbers. Each function below that has an uncertain form says so in its **Uncertain form** line. How to use it is in [the guide](https://github.com/ricemath/ricemath-extreme/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## GEV distribution

These functions work on the curve for block maxima, such as the highest level of each year. The shape number changes the form of the curve a lot, as the drawing shows.

![Three GEV density curves with location 0 and scale 1. Shape 0.3 has a long right tail, shape 0 is the Gumbel case, and shape -0.3 stops at 3.33.](../images/gev-shapes.svg)

The three curves use `loc` 0 and `scale` 1. The curves come from the GEV density formula.

### gev_pdf

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

**More detail:** The density is the height of the curve at `x`. The area under the curve between two values is the chance that a block maximum falls between them, so a density is not a probability itself. With `z = (x - loc) / scale`, the curve exists where `1 + shape * z > 0`. There it equals `exp(-(1 + shape) * L - t) / scale`, where `L = ln(1 + shape * z) / shape` and `t = exp(-L)`. One formula covers the three families of the [GEV distribution](https://en.wikipedia.org/wiki/Generalized_extreme_value_distribution): [Gumbel](https://en.wikipedia.org/wiki/Gumbel_distribution) (shape 0), [Fréchet](https://en.wikipedia.org/wiki/Fr%C3%A9chet_distribution) (shape above 0) and [Weibull](https://en.wikipedia.org/wiki/Weibull_distribution) (shape below 0). For example, `gev_pdf(12, 10, 2, 0.1)` gives 0.119182.

**How it fits:** Use [gev_cdf](#gev_cdf) to turn the curve into probabilities. Use [gev_ln_pdf](#gev_ln_pdf) when you add the scores of many values. [gpd_pdf](#gpd_pdf) is the matching curve for values above a threshold.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 beyond the end of the curve.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type.

**Method:** Evaluates the GEV density formula.

**Sources:** no outside source. Method: docs/methods/gev.md#gev_pdf.

**Uncertain form:** [gev_pdf_u](#gev_pdf_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0) or when a corner is near (a nominal point near the join at shape 0). An output is unavailable, with the reason, near a jump: at the edge of the support, where the density drops or grows without limit.

### gev_ln_pdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**More detail:** This is the natural logarithm of the density: `-ln(scale) - (1 + shape) * L - t`, with `L` and `t` as in [gev_pdf](#gev_pdf). The code takes the logarithm in one step. A value far out in the tail then still gives a finite number, while the density itself could round to 0. The sum of these logarithms over a sample is its [log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Log-likelihood), the score that a maximum likelihood fit makes as large as it can. A value outside the curve has density 0, so its logarithm does not exist and the call fails.

**How it fits:** [gev_log_likelihood](#gev_log_likelihood) adds these logarithms for a whole sample, and [gev_fit_mle](#gev_fit_mle) looks for the numbers that make that sum largest. For the density itself, use [gev_pdf](#gev_pdf).

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

**Method:** Takes the log of the GEV density in one step, so no precision is lost.

**Sources:** no outside source. Method: docs/methods/gev.md#gev_ln_pdf.

**Uncertain form:** [gev_ln_pdf_u](#gev_ln_pdf_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0) or when a corner is near (a nominal point near the join at shape 0). An output is unavailable, with the reason, near a jump: at the edge of the support, where the log density is not defined.

### gev_cdf

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

**More detail:** The [cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function) gives the chance that a block maximum is at most `x`. It is the area under the density curve to the left of `x`. The code evaluates `exp(-t)`, with `t` as in [gev_pdf](#gev_pdf). The value rises from 0 to 1 as `x` grows. At `x = loc` it is `exp(-1)`, about 0.3679, for every shape. A level with a return period of `T` blocks has the cumulative probability `1 - 1 / T`.

**How it fits:** [gev_sf](#gev_sf) gives the chance above `x`, and [gev_quantile](#gev_quantile) goes the other way, from a probability to a level. To ask for a level by return period, use [gev_return_level](#gev_return_level).

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GEV cumulative formula.

**Sources:** no outside source. Method: docs/methods/gev.md#gev_cdf.

**Uncertain form:** [gev_cdf_u](#gev_cdf_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0) or when a corner is near (a nominal point near the join at shape 0 or near the edge of the support). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

### gev_sf

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

**More detail:** The [survival function](https://en.wikipedia.org/wiki/Survival_function) gives the chance that a block maximum is above `x`. It equals 1 minus the cumulative probability, and the code evaluates it as `-exp_m1(-t)`, a precise way to compute `1 - exp(-t)`. Subtracting from 1 would lose digits when the chance is tiny, and this form does not. Tiny chances are the ones that matter for rare events. For example, with `loc` 10, `scale` 2 and `shape` 0.1, the 100-block return level has the survival probability 0.0100, one chance in 100 for each block.

**How it fits:** It is the upper tail of [gev_cdf](#gev_cdf). A return period of `T` blocks means a survival probability of `1 / T`; [gev_return_level](#gev_return_level) finds the level for it. [gpd_sf](#gpd_sf) does the same for values above a threshold.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

**Sources:** no outside source. Method: docs/methods/gev.md#gev_sf.

**Uncertain form:** [gev_sf_u](#gev_sf_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0) or when a corner is near (a nominal point near the join at shape 0 or near the edge of the support). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

### gev_quantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**More detail:** The [quantile function](https://en.wikipedia.org/wiki/Quantile_function) is the inverse of [gev_cdf](#gev_cdf): it gives the value that a block maximum stays below with probability `p`. For `p` of 0.5 you get the median. The code computes `loc + scale * w`, with `y = -ln(p)` and `w = -ln(y)` for shape 0, and a formula that tends to this one when the shape is near 0. A `p` of 0 gives the lower end of the curve when the shape is above 0. A `p` of 1 gives the upper end when the shape is below 0. When that end does not exist, the call fails.

**How it fits:** [gev_return_level](#gev_return_level) is this function at `p = 1 - 1 / period`, with better rounding. [gev_cdf](#gev_cdf) maps a value back to its probability. [gpd_quantile](#gpd_quantile) is the twin for values above a threshold.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that a block maximum stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above.

**Method:** Inverts the GEV cumulative formula.

**Sources:** no outside source. Method: docs/methods/gev.md#gev_quantile.

**Uncertain form:** [gev_quantile_u](#gev_quantile_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0 and `p` between 0 and 1) or when a corner is near (a nominal point near the join at shape 0 (GEV: also near `p = exp(-1)`)). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

## GPD distribution

These functions work on the excesses above a threshold. Here `loc` is the threshold.

### gpd_pdf

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

**More detail:** The density is the height of the curve at `x`, for values above the threshold `loc`. With `z = (x - loc) / scale`, the curve exists where `z >= 0` and `1 + shape * z > 0`. There it equals `exp(-(1 + shape) * L) / scale`, with `L = ln(1 + shape * z) / shape`. At the threshold the density is `1 / scale`. The [generalized Pareto distribution](https://en.wikipedia.org/wiki/Generalized_Pareto_distribution) describes how far values pass a high threshold, by the [Pickands–Balkema–de Haan theorem](https://en.wikipedia.org/wiki/Pickands%E2%80%93Balkema%E2%80%93De_Haan_theorem). A shape of 0 gives the [exponential distribution](https://en.wikipedia.org/wiki/Exponential_distribution).

**How it fits:** [gpd_cdf](#gpd_cdf) turns this curve into probabilities, and [gpd_ln_pdf](#gpd_ln_pdf) gives the logarithm for sums of scores. For block maxima, use the curve of [gev_pdf](#gev_pdf).

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD density formula.

**Sources:** no outside source. Method: docs/methods/gpd.md#gpd_pdf.

**Uncertain form:** [gpd_pdf_u](#gpd_pdf_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0) or when a corner is near (a nominal point near the join at shape 0). An output is unavailable, with the reason, near a jump: at the edge of the support, where the density drops or grows without limit.

### gpd_ln_pdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**More detail:** This is the natural logarithm of the density: `-ln(scale) - (1 + shape) * L`, with `L` as in [gpd_pdf](#gpd_pdf). The code takes the logarithm in one step, so a value far out in the tail still gives a finite number. The sum of these logarithms over a sample is its [log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Log-likelihood). A value below the threshold or beyond the top limit has density 0, so its logarithm does not exist and the call fails.

**How it fits:** [gpd_log_likelihood](#gpd_log_likelihood) adds these logarithms for a whole sample, and [gpd_fit_mle](#gpd_fit_mle) looks for the numbers that make that sum largest. For the density itself, use [gpd_pdf](#gpd_pdf).

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

**Method:** Takes the log of the GPD density in one step.

**Sources:** no outside source. Method: docs/methods/gpd.md#gpd_ln_pdf.

**Uncertain form:** [gpd_ln_pdf_u](#gpd_ln_pdf_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0) or when a corner is near (a nominal point near the join at shape 0). An output is unavailable, with the reason, near a jump: at the edge of the support, where the log density is not defined.

### gpd_cdf

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

**More detail:** The [cumulative distribution function](https://en.wikipedia.org/wiki/Cumulative_distribution_function) gives the chance that a value above the threshold is at most `x`. The code evaluates `1 - exp(-L)` as `-exp_m1(-L)`, a precise way that keeps small chances exact. The value is 0 at the threshold and rises to 1. With a negative shape it reaches 1 at the top limit `loc - scale / shape`. The chance is conditional: it assumes that the value is already above the threshold.

**How it fits:** [gpd_sf](#gpd_sf) gives the chance above `x`, and [gpd_quantile](#gpd_quantile) goes from a probability back to a level. For block maxima, use [gev_cdf](#gev_cdf).

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD cumulative formula.

**Sources:** no outside source. Method: docs/methods/gpd.md#gpd_cdf.

**Uncertain form:** [gpd_cdf_u](#gpd_cdf_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0) or when a corner is near (a nominal point near the join at shape 0 or near the edge of the support). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

### gpd_sf

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

**More detail:** The [survival function](https://en.wikipedia.org/wiki/Survival_function) gives the chance that a value above the threshold is also above `x`. The code evaluates `exp(-L)`. With shape 0, `L` is the excess divided by `scale`, so the chance falls as `exp(-excess / scale)`. A bigger shape makes it fall more slowly, which is what a heavy tail means. The chance is conditional on the value being above the threshold. Multiply it by the rate of exceedance to get the chance for one observation.

**How it fits:** It is the upper tail of [gpd_cdf](#gpd_cdf). [gpd_return_level](#gpd_return_level) turns a return period and a rate into a level. For block maxima, use [gev_sf](#gev_sf).

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

**Method:** Evaluates the GPD survival formula.

**Sources:** no outside source. Method: docs/methods/gpd.md#gpd_sf.

**Uncertain form:** [gpd_sf_u](#gpd_sf_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0) or when a corner is near (a nominal point near the join at shape 0 or near the edge of the support). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

### gpd_quantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**More detail:** The [quantile function](https://en.wikipedia.org/wiki/Quantile_function) is the inverse of [gpd_cdf](#gpd_cdf): it gives the value that an excess stays below with probability `p`. The code computes `loc + scale * w`, with `y = -ln(1 - p)` and `w = y` for shape 0, and a formula that tends to this one when the shape is near 0. A `p` of 0 gives the threshold. A `p` of 1 gives the top limit `loc - scale / shape` when the shape is below 0. Without a top limit, the call fails.

**How it fits:** [gpd_return_level](#gpd_return_level) uses this idea with a return period and a rate. [gpd_cdf](#gpd_cdf) maps a value back to its probability. For block maxima, use [gev_quantile](#gev_quantile).

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that an excess stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above).

**Method:** Inverts the GPD cumulative formula.

**Sources:** no outside source. Method: docs/methods/gpd.md#gpd_quantile.

**Uncertain form:** [gpd_quantile_u](#gpd_quantile_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0 and `p` between 0 and 1) or when a corner is near (a nominal point near the join at shape 0 (GEV: also near `p = exp(-1)`)). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

## Means and variances

These functions tell you the average and the spread of a curve that you already know.

### gev_mean

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

**More detail:** The [mean](https://en.wikipedia.org/wiki/Expected_value) is the long-run average of block maxima. For a shape below 1 it is `loc + scale * (Γ(1 - shape) - 1) / shape`, where Γ is the [gamma function](https://en.wikipedia.org/wiki/Gamma_function). For shape 0 it is `loc + scale * γ`, where γ, about 0.5772, is the [Euler–Mascheroni constant](https://en.wikipedia.org/wiki/Euler%E2%80%93Mascheroni_constant). The code keeps its accuracy for a shape near 0. A shape of 1 or above gives an infinite mean, so the call fails.

**How it fits:** The mean equals `l1` of [gev_l_moments](#gev_l_moments). [gev_variance](#gev_variance) tells you the spread around it. [gpd_mean](#gpd_mean) is the twin for values above a threshold.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

**Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

**Sources:** no outside source. Method: docs/methods/moments.md#gev_mean.

**Uncertain form:** [gev_mean_u](#gev_mean_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0 and `shape` below 1) or when a corner is near (a nominal point near `shape = 0` (GEV)). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

### gev_variance

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

**More detail:** The [variance](https://en.wikipedia.org/wiki/Variance) measures the spread of block maxima around their mean. For a shape below 1/2 it is `scale^2 * (Γ(1 - 2 * shape) - Γ(1 - shape)^2) / shape^2`, where Γ is the [gamma function](https://en.wikipedia.org/wiki/Gamma_function). For shape 0 it is `scale^2 * π^2 / 6`. Its unit is the square of the data unit, so take the square root to get a spread in the data unit. A shape of 1/2 or above gives an infinite variance, so the call fails.

**How it fits:** Use it with [gev_mean](#gev_mean). [gpd_variance](#gpd_variance) is the twin for values above a threshold.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

**Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

**Sources:** no outside source. Method: docs/methods/moments.md#gev_variance.

**Uncertain form:** [gev_variance_u](#gev_variance_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0 and `shape` below 1/2) or when a corner is near (a nominal point near `shape = 0` (GEV)). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

### gpd_mean

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

**More detail:** The [mean](https://en.wikipedia.org/wiki/Expected_value) is the long-run average of the values above the threshold `loc`. It is `loc + scale / (1 - shape)` for a shape below 1. So the average excess above the threshold is `scale / (1 - shape)`. A shape of 1 or above gives an infinite mean, so the call fails.

**How it fits:** The mean equals `l1` of [gpd_l_moments](#gpd_l_moments). [gpd_variance](#gpd_variance) tells you the spread, and [gpd_mean_excess](#gpd_mean_excess) gives the average excess above any level. For block maxima, use [gev_mean](#gev_mean).

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

**Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

**Sources:** no outside source. Method: docs/methods/moments.md#gpd_mean.

**Uncertain form:** [gpd_mean_u](#gpd_mean_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0 and `shape` below 1) or when a corner is near (none beyond the input limits). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

### gpd_variance

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

**More detail:** The [variance](https://en.wikipedia.org/wiki/Variance) measures the spread of the values above the threshold. For a shape below 1/2 it is `(scale / (1 - shape))^2 / (1 - 2 * shape)`. Its unit is the square of the data unit. A shape of 1/2 or above gives an infinite variance, so the call fails. The variance becomes infinite at a smaller shape (1/2) than the mean does (1).

**How it fits:** Use it with [gpd_mean](#gpd_mean). For block maxima, use [gev_variance](#gev_variance).

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

**Method:** Evaluates the closed formula for the GPD variance.

**Sources:** no outside source. Method: docs/methods/moments.md#gpd_variance.

**Uncertain form:** [gpd_variance_u](#gpd_variance_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0 and `shape` below 1/2) or when a corner is near (none beyond the input limits). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

## L-moments

L-moments are a few numbers that sum up a curve or a sample. The result has four fields: `l1` (the centre), `l2` (the spread), `l3` and `t3` (the lopsidedness; `t3` has no unit).

### gev_l_moments

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

**More detail:** [L-moments](https://en.wikipedia.org/wiki/L-moment) describe a curve with sums of sorted values. `l1` is the mean, `l2` measures the spread, and `t3 = l3 / l2` measures how lopsided the curve is. For shape below 1, `l1` is the mean of [gev_mean](#gev_mean), `l2 = scale * Γ(1 - shape) * (2^shape - 1) / shape` and `t3 = 2 * (3^shape - 1) / (2^shape - 1) - 3`. At shape 0, `l2 = scale * ln(2)` and `t3 = 2 * ln(3) / ln(2) - 3`. The code keeps its accuracy for a shape near 0. `t3` is between -1 and 1.

**How it fits:** Compare these numbers with [sample_l_moments](#sample_l_moments) of your data to check a fit. [gev_fit_pwm](#gev_fit_pwm) does the reverse: it finds the curve whose L-moments match your sample. [gpd_l_moments](#gpd_l_moments) is the twin for values above a threshold.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

**Method:** Evaluates the closed formulas for the GEV L-moments.

**Sources:** no outside source. Method: docs/methods/lmoments.md#gev_l_moments.

**Uncertain form:** [gev_l_moments_u](#gev_l_moments_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0 and `shape` below 1) or when a corner is near (a nominal point near `shape = 0` (GEV)). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

### gpd_l_moments

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

**More detail:** [L-moments](https://en.wikipedia.org/wiki/L-moment) describe a curve with sums of sorted values. `l1` is the mean, `l2` measures the spread, and `t3 = l3 / l2` measures how lopsided the curve is. For shape below 1, `l1 = loc + scale / (1 - shape)`, `l2 = scale / ((1 - shape) * (2 - shape))` and `t3 = (1 + shape) / (3 - shape)`. The formulas are simple, so you can fit a GPD from sample L-moments by hand: that is what [gpd_fit_pwm](#gpd_fit_pwm) does.

**How it fits:** Compare these numbers with [sample_l_moments](#sample_l_moments) of the excesses to check a fit. [gev_l_moments](#gev_l_moments) is the twin for block maxima.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

**Method:** Evaluates the closed formulas for the GPD L-moments.

**Sources:** no outside source. Method: docs/methods/lmoments.md#gpd_l_moments.

**Uncertain form:** [gpd_l_moments_u](#gpd_l_moments_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0 and `shape` below 1) or when a corner is near (none beyond the input limits). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

### sample_l_moments

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

**More detail:** The [L-moments](https://en.wikipedia.org/wiki/L-moment) of a sample are the same four numbers as for a curve, found from your data. The code first forms three weighted averages `b0`, `b1` and `b2` of the sorted values, where the weight of a value depends on its rank. Then `l1 = b0`, `l2 = 2 * b1 - b0`, `l3 = 6 * b2 - 6 * b1 + b0` and `t3 = l3 / l2`. The sums are unbiased probability-weighted moments. A few odd large values disturb them less than they disturb the usual mean and variance. For this reason they suit samples of extreme values.

**How it fits:** Call it before you fit, to see the centre, spread and lopsidedness of your data. [gev_fit_pwm](#gev_fit_pwm) and [gpd_fit_pwm](#gpd_fit_pwm) use the same sums. To check a fit, compare with [gev_l_moments](#gev_l_moments) or [gpd_l_moments](#gpd_l_moments).

**Inputs:**
- `data` (data unit): your sample, in ascending order. At least 3 values, all finite.

**Result:** The four L-moment fields.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal.

**Method:** Computes the sample L-moments from weighted sums of the sorted data.

**Sources:** no outside source. Method: docs/methods/sample.md#sample_l_moments.

**Uncertain form:** none. This function takes plain numbers only.

## Fitting a curve to data

These functions find the `loc`, `scale` and `shape` that suit your data. The result has the three fields `loc`, `scale` and `shape`.

### gev_fit_pwm

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

**More detail:** This is the L-moment method, also called the method of probability-weighted moments. The code finds `l1`, `l2` and `l3` of your data, as [sample_l_moments](#sample_l_moments) does. The ratio `t3 = l3 / l2` depends on the shape only, and it rises with the shape. The code searches for the shape whose curve has the same `t3`, between -20 and 0.999, with at most 200 steps. Then `scale` follows from `l2`, and `loc` follows from `l1`. For 12 yearly river maxima from 8.1 m to 18.9 m, this gives `loc` 10.1850, `scale` 2.0718 and `shape` 0.1715.

**How it fits:** Call it after you sort the data. It is a good first fit, and [gev_fit_mle](#gev_fit_mle) uses it as its start for sorted data. Use the numbers in [gev_return_level](#gev_return_level) or [gev_cdf](#gev_cdf); for values above a threshold, use [gpd_fit_pwm](#gpd_fit_pwm).

**Inputs:**
- `data` (data unit): your block maxima, in ascending order. At least 3 values, all finite.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution.

**Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

**Sources:** no outside source. Method: docs/methods/pwm_fit.md#gev_fit_pwm.

**Uncertain form:** none. This function takes plain numbers only.

### gpd_fit_pwm

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

**More detail:** This is the L-moment method, also called the method of probability-weighted moments. The code subtracts the threshold from each value to get the excesses, then finds their `l1` and `l2`. For a GPD these two numbers give the answer at once: `shape = 2 - l1 / l2` and `scale = l1 * (1 - shape)`. The location is the threshold. A fitted shape of 1 or above has no mean, so the call fails.

**How it fits:** Call it after you sort the data and choose a threshold with [mean_excess](#mean_excess). Then use the numbers in [gpd_return_level](#gpd_return_level) or [gpd_cdf](#gpd_cdf). For a fit that needs no sorting, use [gpd_fit_mle](#gpd_fit_mle).

**Inputs:**
- `data` (data unit): your values, in ascending order. At least 3 values, all finite and all at least the threshold.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above.

**Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

**Sources:** no outside source. Method: docs/methods/pwm_fit.md#gpd_fit_pwm.

**Uncertain form:** none. This function takes plain numbers only.

### gev_fit_mle

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

**More detail:** [Maximum likelihood](https://en.wikipedia.org/wiki/Maximum_likelihood_estimation) picks the `loc`, `scale` and `shape` that make your data most likely. That means the largest value of the sum of the log densities, which [gev_log_likelihood](#gev_log_likelihood) gives. The code uses a damped [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method_in_optimization) with exact first and second derivatives. It searches on `ln(scale)`, so `scale` stays above 0, and it stops after at most 100 steps. The start is the PWM fit when the data are sorted, and Gumbel estimates otherwise. For the 12 yearly maxima of [gev_fit_pwm](#gev_fit_pwm), it gives `loc` 10.3078, `scale` 1.9512 and `shape` 0.1723.

**How it fits:** It takes data in any order, but it needs 3 values that are not all equal. [gev_fit_pwm](#gev_fit_pwm) is quicker and a good check. Use the result in [gev_return_level](#gev_return_level); for values above a threshold, use [gpd_fit_mle](#gpd_fit_mle).

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 3 values, all finite, not all equal.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge.

**Method:** Maximum likelihood, with a numerical search.

**Sources:** no outside source. Method: docs/methods/gev_mle.md#gev_fit_mle.

**Uncertain form:** none. This function takes plain numbers only.

### gpd_fit_mle

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

**More detail:** [Maximum likelihood](https://en.wikipedia.org/wiki/Maximum_likelihood_estimation) picks the `scale` and `shape` that make the excesses most likely. That means the largest value of the sum of the log densities, which [gpd_log_likelihood](#gpd_log_likelihood) gives. The code uses a damped [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method_in_optimization) with exact first and second derivatives. It searches on `ln(scale)` and stops after at most 100 steps. The start comes from the mean and variance of the excesses, with the shape kept in the range -0.4 to 0.4. The returned `loc` is exactly your threshold.

**How it fits:** Pass the values in their original unit, not as excesses. [gpd_fit_pwm](#gpd_fit_pwm) is quicker and a good check. Use the result in [gpd_return_level](#gpd_return_level); for block maxima, use [gev_fit_mle](#gev_fit_mle).

**Inputs:**
- `data` (data unit): your values, in any order. At least 3 values, all finite and all at least the threshold, not all equal.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge.

**Method:** Maximum likelihood, with a numerical search.

**Sources:** no outside source. Method: docs/methods/gpd_mle.md#gpd_fit_mle.

**Uncertain form:** none. This function takes plain numbers only.

## Log-likelihood scores

A log-likelihood is a score of how well a curve fits your data. Use it to compare two curves.

### gev_log_likelihood

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

**More detail:** The [log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Log-likelihood) is the sum of the log densities of your values, each from [gev_ln_pdf](#gev_ln_pdf). A higher (less negative) score means that the curve makes your data more likely. The score has no fixed scale, and it depends on the unit of your data. So compare scores only for the same data. For example, 12 yearly maxima with `loc` 10, `scale` 2 and `shape` 0.1 get a score of -28.4285. One value outside the curve makes the likelihood 0, so the call fails.

**How it fits:** [gev_fit_mle](#gev_fit_mle) finds the curve with the best score. Use this function to score a curve that you chose, for example to compare shape 0 with the fitted shape. For values above a threshold, use [gpd_log_likelihood](#gpd_log_likelihood).

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 1 value, all finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve.

**Method:** Adds up the log density of each value.

**Sources:** no outside source. Method: docs/methods/likelihood.md#gev_log_likelihood.

**Uncertain form:** none. This function takes plain numbers only.

### gpd_log_likelihood

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

**More detail:** The [log-likelihood](https://en.wikipedia.org/wiki/Likelihood_function#Log-likelihood) is the sum of the log densities of your values, each from [gpd_ln_pdf](#gpd_ln_pdf). A higher (less negative) score means that the curve makes your data more likely. The score depends on the unit of your data, so compare scores only for the same data and the same threshold. Pass the values in their original unit, not as excesses. A value below the threshold or beyond the top limit makes the likelihood 0, so the call fails.

**How it fits:** [gpd_fit_mle](#gpd_fit_mle) finds the curve with the best score. Use this function to score a curve that you chose. For block maxima, use [gev_log_likelihood](#gev_log_likelihood).

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite and all inside the range of the curve.
- `threshold` (data unit): the high value that you chose. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve.

**Method:** Adds up the log density of each value.

**Sources:** no outside source. Method: docs/methods/likelihood.md#gpd_log_likelihood.

**Uncertain form:** none. This function takes plain numbers only.

## Return levels

A return level is the level that your data pass once in a given period, on average. The drawing shows it as a tail area: for a period of 100 blocks, the area under the curve to the right of the level is 1 in 100.

![A GEV density curve with location 10, scale 2 and shape 0.1. A dashed line marks the return level 21.6820. The small area to the right of the line is 0.0100.](../images/return-level-tail.svg)

The curve is the one of the example at the top of the page. The tail area is drawn larger than its size, so that you can see it.

### gev_return_level

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

**More detail:** The [return level](https://en.wikipedia.org/wiki/Return_period) for a period of `T` blocks is the level that one block maximum passes with chance `1 / T`. It is the GEV quantile at `1 - 1 / T`. The code sets `y = -ln_1p(-1 / T)` and evaluates the quantile formula at `y`. This form avoids rounding `1 - 1 / T` to 1 for a large `T`, and it also works at shape 0. If a block is a year, `T = 100` gives the 100-year level (21.6820 for `loc` 10, `scale` 2 and `shape` 0.1). The period must be above 1.

**How it fits:** Use it after [gev_fit_pwm](#gev_fit_pwm) or [gev_fit_mle](#gev_fit_mle). To check the answer, call [gev_sf](#gev_sf) at the level: it gives `1 / T`. To start from a probability, use [gev_quantile](#gev_quantile); for values above a threshold, use [gpd_return_level](#gpd_return_level).

**Inputs:**
- `period` (number of blocks, such as years): finite, above 1.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type.

**Method:** Takes the quantile at `1 - 1 / period`.

**Sources:** no outside source. Method: docs/methods/return_level.md#gev_return_level.

**Uncertain form:** [gev_return_level_u](#gev_return_level_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0, `period` above 1 for GEV (`period * rate` at least 1 for GPD)) or when a corner is near (a nominal point near the join at shape 0 or near the point where the level equals `loc`). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

### gpd_return_level

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

**More detail:** With `m = period * rate`, the level is the one that one observation out of `period` passes, on average. The formula is `threshold + scale * (m^shape - 1) / shape`, and `threshold + scale * ln(m)` for shape 0. The `period` counts observations, not years, so convert first: 365 observations a year with a rate of 0.05 over 100 years gives `period` 36500. With `threshold` 10, `scale` 2 and `shape` 0.1, this gives 32.3795. If `m` is 1, the level is the threshold. If `m` is below 1, the level would be below the threshold, so the call fails.

**How it fits:** Use it after [gpd_fit_pwm](#gpd_fit_pwm) or [gpd_fit_mle](#gpd_fit_mle). Take `rate` from your data: the number of values above the threshold, divided by the number of all values. For the chance below a level, use [gpd_cdf](#gpd_cdf); for block maxima, use [gev_return_level](#gev_return_level).

**Inputs:**
- `period` (number of observations): finite, above 0.
- `rate` (no unit): the share of observations above the threshold. Finite, above 0, at most 1.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold.

**Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

**Sources:** no outside source. Method: docs/methods/return_level.md#gpd_return_level.

**Uncertain form:** [gpd_return_level_u](#gpd_return_level_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0, `period` above 1 for GEV (`period * rate` at least 1 for GPD)) or when a corner is near (a nominal point near the join at shape 0 or near the point where the level equals `loc`). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

## Mean excess

The mean excess helps you to choose a threshold.

### mean_excess

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

**More detail:** The mean excess is the average of `x - threshold` over the values that are strictly above the threshold (a value equal to the threshold does not count). For example, for the values 1, 2, 3 and 6 and a threshold of 2, the values 3 and 6 count. Their excesses are 1 and 4, so the mean excess is 2.5. Plot the mean excess against the threshold. A GPD gives a straight line, so you choose the lowest threshold from which the plot looks straight. This is the mean residual life plot.

**How it fits:** Use it before [gpd_fit_pwm](#gpd_fit_pwm) or [gpd_fit_mle](#gpd_fit_mle) to choose a threshold. After the fit, compare it with [gpd_mean_excess](#gpd_mean_excess) of the fitted curve.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite.
- `threshold` (data unit): finite.

**Result:** The average excess (data unit).

**It fails when:** `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold.

**Method:** Averages `x - threshold` over the values above the threshold.

**Sources:** no outside source. Method: docs/methods/threshold.md#mean_excess.

**Uncertain form:** none. This function takes plain numbers only.

### gpd_mean_excess

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

**More detail:** For a GPD, the average excess above a level is `(scale + shape * (level - threshold)) / (1 - shape)`. It grows in a straight line with the level, and the slope is `shape / (1 - shape)`. This is the line that the plot of [mean_excess](#mean_excess) should follow. The shape must be below 1, or the mean is infinite and the call fails. The call also fails when the curve has no values above `level`. For example, `level` 14, `threshold` 10, `scale` 2 and `shape` 0.1 give 2.6667.

**How it fits:** Compare it with [mean_excess](#mean_excess) of your data at the same level to check a fit from [gpd_fit_pwm](#gpd_fit_pwm) or [gpd_fit_mle](#gpd_fit_mle). [gpd_mean](#gpd_mean) is the mean of the values themselves, with the threshold included.

**Inputs:**
- `level` (data unit): finite, at least the threshold.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The average excess (data unit).

**It fails when:** An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`.

**Method:** Evaluates the closed formula `(scale + shape * (level - threshold)) / (1 - shape)`.

**Sources:** no outside source. Method: docs/methods/threshold.md#gpd_mean_excess.

**Uncertain form:** [gpd_mean_excess_u](#gpd_mean_excess_u) takes one measured number (value, `std_dev`) for each input, in the order above. A `near_limit` warning names an input when its value plus or minus 2 `std_dev` leaves its range (`scale` above 0, `shape` below 1, `level` at least `threshold`) or when a corner is near (none beyond the input limits). An output is unavailable, with the reason, near a jump: none: the seams of this function are corners or limits of the input.

## Numbers with an uncertainty

You can skip this section: the calls above work as they are. Use it when your inputs are measured and you want to know how sure the answer is.

Each function below has a `_u` form. Give each input as a pair (value, `std_dev`), in the order of the plain function. The value of the answer is the same as the plain answer. The answer also has a `std_dev` and, sometimes, a warning. Set `std_dev` to 0 for an input that is exact. A `std_dev` that is negative, infinite or NaN is an error.

The `Measured` type is shared by the ricemath libraries (it is the type of the crate `ricemath-core`), so a measured value of one library goes into a `_u` function of another with no conversion.

Plain call and uncertain call side by side:

```rust
let plain = gev_cdf(1.0, 0.0, 1.0, 0.1)?;
let m = |v, s| Measured::new(v, s).unwrap();
let r = gev_cdf_u(m(1.0, 0.05), m(0.0, 0.02), m(1.0, 0.03), m(0.1, 0.01))?;
// r.value equals plain; r.std_dev is the spread of the answer; r.warning may name an input
```

- gev_pdf_u, gev_ln_pdf_u, gev_cdf_u, gev_sf_u, gev_quantile_u: the GEV curve, its logarithm, the share below a value, the share above a value, and the value for a share.
- gpd_pdf_u, gpd_ln_pdf_u, gpd_cdf_u, gpd_sf_u, gpd_quantile_u: the same for the GPD.
- gev_mean_u, gev_variance_u, gpd_mean_u: the average and the spread of a curve.

Each also has a `_propagate` form. It takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient (the effect of each input on the answer).

**Warnings.** The warning `near_limit` names an input when the value plus or minus 2 standard deviations leaves its range (`scale` at 0 or below, `p` outside 0 to 1, `shape` at 1 or above, or at 1/2 or above for the variances). The answer is still full. The same warning is given for `x` when the point is near the end of the support, where the curve changes its formula.

**Corners.** At the threshold of a GPD the distribution function and the survival function change slope but not value. The answer takes the larger of the two slopes and has the warning for `x`. At the upper end of the support the same holds when the slope there is 0.

**Jumps.** Where the answer is not a single smooth number the call is an error and the reason says why: the GPD density at its threshold (it jumps from 0 to 1/scale), the log density near an end of the support, a density that is infinite at the upper end (shape below -1/2 with the point on the end), and a quantile at p = 0 or p = 1 when `p` has a `std_dev` above 0 (the slope in `p` is infinite). When two such places are both near, the call is also an error.

### gev_pdf_u

**In plain words:** Same as [gev_pdf](#gev_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gev_pdf_propagate

**In plain words:** Same as [gev_pdf_u](#gev_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gev_ln_pdf_u

**In plain words:** Same as [gev_ln_pdf](#gev_ln_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gev_ln_pdf_propagate

**In plain words:** Same as [gev_ln_pdf_u](#gev_ln_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gev_cdf_u

**In plain words:** Same as [gev_cdf](#gev_cdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gev_cdf_propagate

**In plain words:** Same as [gev_cdf_u](#gev_cdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gev_sf_u

**In plain words:** Same as [gev_sf](#gev_sf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gev_sf_propagate

**In plain words:** Same as [gev_sf_u](#gev_sf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gev_quantile_u

**In plain words:** Same as [gev_quantile](#gev_quantile), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gev_quantile_propagate

**In plain words:** Same as [gev_quantile_u](#gev_quantile_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gev_mean_u

**In plain words:** Same as [gev_mean](#gev_mean), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gev_mean_propagate

**In plain words:** Same as [gev_mean_u](#gev_mean_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gev_variance_u

**In plain words:** Same as [gev_variance](#gev_variance), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gev_variance_propagate

**In plain words:** Same as [gev_variance_u](#gev_variance_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_pdf_u

**In plain words:** Same as [gpd_pdf](#gpd_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpd_pdf_propagate

**In plain words:** Same as [gpd_pdf_u](#gpd_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_ln_pdf_u

**In plain words:** Same as [gpd_ln_pdf](#gpd_ln_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpd_ln_pdf_propagate

**In plain words:** Same as [gpd_ln_pdf_u](#gpd_ln_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_cdf_u

**In plain words:** Same as [gpd_cdf](#gpd_cdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpd_cdf_propagate

**In plain words:** Same as [gpd_cdf_u](#gpd_cdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_sf_u

**In plain words:** Same as [gpd_sf](#gpd_sf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpd_sf_propagate

**In plain words:** Same as [gpd_sf_u](#gpd_sf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_quantile_u

**In plain words:** Same as [gpd_quantile](#gpd_quantile), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpd_quantile_propagate

**In plain words:** Same as [gpd_quantile_u](#gpd_quantile_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_mean_u

**In plain words:** Same as [gpd_mean](#gpd_mean), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpd_mean_propagate

**In plain words:** Same as [gpd_mean_u](#gpd_mean_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

- gpd_variance_u, gev_l_moments_u, gpd_l_moments_u, gev_l_kurtosis_u, gpd_l_kurtosis_u, gev_return_level_u, gpd_return_level_u, gev_return_level_gradient_u, gpd_return_level_gradient_u, gev_return_period_u, gpd_return_period_u, gpd_mean_excess_u: the same uncertain form for the variance, L-moments, return levels, the gradients of the return levels (each component of the gradient is one output with its own `std_dev`), return periods and mean excess. Each also has a `_propagate` form. The `near_limit` warning names an input whose value plus or minus 2 standard deviations leaves its range (period at 1, or period times rate at 1 or rate above 1). The gradient components have no corner at shape 0 and no jump: an output is unavailable only where its slope is infinite.

### gev_l_kurtosis_propagate

**In plain words:** Same as [gev_l_kurtosis_u](#gev_l_kurtosis_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gev_l_kurtosis_u

**In plain words:** Same as [gev_l_kurtosis](#gev_l_kurtosis), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gev_l_moments_propagate

**In plain words:** Same as [gev_l_moments_u](#gev_l_moments_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gev_l_moments_u

**In plain words:** Same as [gev_l_moments](#gev_l_moments), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gev_return_level_propagate

**In plain words:** Same as [gev_return_level_u](#gev_return_level_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gev_return_level_u

**In plain words:** Same as [gev_return_level](#gev_return_level), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gev_return_period_propagate

**In plain words:** Same as [gev_return_period_u](#gev_return_period_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gev_return_period_u

**In plain words:** Same as [gev_return_period](#gev_return_period), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpd_l_kurtosis_propagate

**In plain words:** Same as [gpd_l_kurtosis_u](#gpd_l_kurtosis_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_l_kurtosis_u

**In plain words:** Same as [gpd_l_kurtosis](#gpd_l_kurtosis), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpd_l_moments_propagate

**In plain words:** Same as [gpd_l_moments_u](#gpd_l_moments_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_l_moments_u

**In plain words:** Same as [gpd_l_moments](#gpd_l_moments), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpd_mean_excess_propagate

**In plain words:** Same as [gpd_mean_excess_u](#gpd_mean_excess_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_mean_excess_u

**In plain words:** Same as [gpd_mean_excess](#gpd_mean_excess), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpd_return_level_propagate

**In plain words:** Same as [gpd_return_level_u](#gpd_return_level_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_return_level_u

**In plain words:** Same as [gpd_return_level](#gpd_return_level), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gev_return_level_gradient_propagate

**In plain words:** Same as [gev_return_level_gradient_u](#gev_return_level_gradient_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient of each component.

### gev_return_level_gradient_u

**In plain words:** Same as [gev_return_level_gradient](#gev_return_level_gradient), but each input comes with its `std_dev` and each of the three gradient components is one answer that also tells you how sure it is.

### gpd_return_level_gradient_propagate

**In plain words:** Same as [gpd_return_level_gradient_u](#gpd_return_level_gradient_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient of each component.

### gpd_return_level_gradient_u

**In plain words:** Same as [gpd_return_level_gradient](#gpd_return_level_gradient), but each input comes with its `std_dev` and each of the three gradient components is one answer that also tells you how sure it is.

### gpd_return_period_propagate

**In plain words:** Same as [gpd_return_period_u](#gpd_return_period_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_return_period_u

**In plain words:** Same as [gpd_return_period](#gpd_return_period), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### gpd_variance_propagate

**In plain words:** Same as [gpd_variance_u](#gpd_variance_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### gpd_variance_u

**In plain words:** Same as [gpd_variance](#gpd_variance), but each input comes with its `std_dev` and the answer also tells you how sure it is.

## COBOL: additional plain calls

The [COBOL page](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md#additional-plain-calls) gives the CALL forms for L-kurtosis, scores, observed information, return-period and return-level uncertainty calculations, profile likelihood, r-largest and point-process likelihoods, tail estimators, declustering and the version string. The `rmextra` copybook supplies their result storage and call references.

## Ada: new functions

Some Ada packages need the C library: the GEV and GPD, moments, return level and threshold calls do. The [Ada page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) names them and gives the link line.

The [Ada page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) now has seven more functions: `gev_l_kurtosis`, `gpd_l_kurtosis`, `gev_return_level_gradient`, `gpd_return_level_gradient`, `hill_estimator`, `moment_estimator` and `pickands_estimator`. Units and errors are as for the C functions. Example: `gev_l_kurtosis` with shape 0.1 gives 0.1797434512. A gradient is an array of three values (location, scale, shape; for the GPD rate, scale, shape). Ada has no uncertain form of the two gradients. In Ada the L-moments are `Sample_L_Moments` and the GPD fit is `Gpd_Fit_Mle`; `gev_l_moments` and `gpd_l_moments` are not offered in Ada yet. `gev_fit_pwm`, `gpd_fit_pwm` and `gev_fit_mle` are offered in Ada as `Gev_Fit_Pwm`, `Gpd_Fit_Pwm` and `Gev_Fit_Mle`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
