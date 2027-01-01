# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### gpd_profile_log_likelihood

**In plain words:** Finds the best fit score for readings above a chosen cutoff while holding fixed how quickly very large values become rare. Use it to compare possible descriptions of large flood readings.

### gpd_shape_profile_interval

**In plain words:** Gives a range for how quickly very large readings become rare, based on how well different choices fit the data. Use it to show uncertainty about the largest floods when fitting readings above a chosen cutoff.

### gev_r_largest_log_likelihood

**In plain words:** Gives a fit score using several of the largest readings from each fixed time span. Use it when your flood records keep several high readings per year and you want the fit to use them together.

### point_process_log_likelihood

**In plain words:** Gives a fit score that accounts for both the number and size of readings above a chosen cutoff. Use it when studying how often high river readings occur as well as how high they reach.

### gev_score

**In plain words:** Tells you how small changes to a fitted curve affect its fit score for the largest readings from fixed time spans. Use it when adjusting a curve fitted to yearly flood peaks.

### gev_observed_information

**In plain words:** Tells you how sharply the fit score bends as you adjust a curve for the largest readings from fixed time spans. Use it when assessing how firmly yearly flood peaks pin down a fit.

### gpd_score

**In plain words:** Tells you how small changes to a fitted curve affect its fit score for readings above a fixed cutoff. Use it when adjusting a description of high river readings while leaving the cutoff unchanged.

### gpd_observed_information

**In plain words:** Tells you how sharply the fit score bends as you adjust a curve for readings above a fixed cutoff. Use it when assessing how firmly high river readings pin down a fit without changing the cutoff.

### gev_l_kurtosis

**In plain words:** Gives a measure of how much extreme readings stand out in a fitted curve for the largest readings from fixed time spans. Use it alongside a measure of unevenness to check a curve fitted to yearly flood peaks.

### gpd_l_kurtosis

**In plain words:** Gives a measure of how much the highest readings stand out in a fitted curve for readings above a chosen cutoff. Use it alongside a measure of unevenness to check a description of high river readings.

### gev_return_level_gradient

**In plain words:** Tells you how small changes to a fitted curve change its estimate of a rarely passed level for the largest readings from fixed time spans. Use it to see which adjustments most affect an estimate based on yearly flood peaks.

### gev_return_level_variance

**In plain words:** Gives a measure of uncertainty in a rarely passed level estimated from the largest readings in fixed time spans. Use it when working out error bars for a flood estimate from uncertain fitted values.

### gpd_return_level_gradient

**In plain words:** Tells you how a rarely passed level changes when you adjust how often high readings occur or how their sizes are described. Use it to see which adjustments affect a flood estimate while keeping the cutoff fixed.

### gpd_return_level_variance

**In plain words:** Gives a measure of uncertainty in a rarely passed level estimated from readings above a fixed cutoff. Use it when working out flood estimate error bars that include uncertainty about how often high readings occur.

### gev_return_period

**In plain words:** Gives the average number of fixed time spans between largest readings that pass a chosen level. Use it with yearly flood peaks to express how often a river level is passed on average.

### gpd_return_period

**In plain words:** Gives the average number of observations between readings that pass a chosen high level, accounting for how often readings exceed a lower cutoff. Use it to express how often a river level is passed when fitting high readings.

### gev_return_level_interval

**In plain words:** Gives an approximate range around a rarely passed level estimated from the largest readings in fixed time spans. Use it to report uncertainty around a flood estimate from yearly peaks; the range can extend beyond the fitted curve.

### gpd_return_level_interval

**In plain words:** Gives an approximate range around a rarely passed level estimated from readings above a fixed cutoff. Use it to report uncertainty around a flood estimate; the range can extend below the cutoff or beyond the fitted curve.

### runs_cluster_count

**In plain words:** Counts separate bursts of readings above a chosen cutoff, starting a new burst after enough readings stay at or below it. Use it to group high river readings in time order, such as during a storm.

### runs_extremal_index

**In plain words:** Gives a measure of how much high readings bunch together by comparing the number of bursts with the number of high readings. Use it for storm records when you choose how many quiet readings separate bursts.

### intervals_extremal_index

**In plain words:** Gives a measure of how much high readings bunch together from the gaps between readings above a chosen cutoff. Use it for storm records when you want to assess bunching without choosing how many quiet readings separate bursts.

### hill_estimator

**In plain words:** Estimates how slowly very large values become rare using the largest readings in sorted positive data. Use it to examine high river readings when the values have no upper limit.

### moment_estimator

**In plain words:** Estimates how the chance of very large values falls away using the largest readings above a positive cutoff in sorted data. Use it to check a fitted description of high river readings, including cases where values have an upper limit.

### pickands_estimator

**In plain words:** Estimates how the chance of very large values falls away using gaps between selected high readings in sorted data. Use it to check the extremes of a measurement record even when some readings are negative.
