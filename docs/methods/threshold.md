# Methods of src/threshold

## mean_excess

What it calculates: The mean of x_i - threshold over the x_i above the threshold.

Equation: mean_excess = (1/k) sum over x_i > threshold of (x_i - threshold), k = number of such x_i.

Steps: Check data and threshold; sum in data order with a float counter for k; no exceedance gives NoValue.

Range and errors: Errors: InvalidInput, NoValue.

Definition: The sample mean excess is the mean of the excesses over the threshold, as in the equation.

## gpd_mean_excess

What it calculates: The mean excess of a GPD above a level.

Equation: (scale + xi (level - threshold))/(1 - xi) for xi < 1.

Steps: Check inputs; xi >= 1 gives NoValue; evaluate.

Range and errors: shape < 1. Errors: InvalidInput, NoValue.

Source: not traced; no derivation is written here, so the function stays a gap.

## runs_cluster_count

What it calculates: The number of clusters of the runs method.

Equation: The count of clusters of exceedances separated by at least run non-exceedances.

Steps: Check the inputs, then evaluate as the rustdoc says.

Range and errors: Errors: InvalidInput, NoValue.

Source: the rustdoc names the author of the method; no publication data were checked, so no work is registered and the function stays a gap.

## runs_extremal_index

What it calculates: The runs estimate of the extremal index.

Equation: clusters / strict exceedances.

Steps: Check the inputs, then evaluate as the rustdoc says.

Range and errors: Errors: InvalidInput, NoValue.

Source: the rustdoc names the author of the method; no publication data were checked, so no work is registered and the function stays a gap.

## intervals_extremal_index

What it calculates: The intervals estimate of the extremal index.

Equation: See the rustdoc; it uses the gaps between exceedances.

Steps: Check the inputs, then evaluate as the rustdoc says.

Range and errors: Errors: InvalidInput, NoValue.

Source: the rustdoc names the author of the method; no publication data were checked, so no work is registered and the function stays a gap.

## hill_estimator

What it calculates: The Hill tail index of the k largest values.

Equation: See the rustdoc.

Steps: Check the inputs, then evaluate as the rustdoc says.

Range and errors: Errors: InvalidInput, NoValue.

Source: the rustdoc names the author of the method; no publication data were checked, so no work is registered and the function stays a gap.

## moment_estimator

What it calculates: The moment tail index of the k largest values.

Equation: See the rustdoc.

Steps: Check the inputs, then evaluate as the rustdoc says.

Range and errors: Errors: InvalidInput, NoValue.

Source: the rustdoc names the author of the method; no publication data were checked, so no work is registered and the function stays a gap.

## pickands_estimator

What it calculates: The Pickands tail index from ranks k, 2k, 4k.

Equation: See the rustdoc.

Steps: Check the inputs, then evaluate as the rustdoc says.

Range and errors: Errors: InvalidInput, NoValue.

Source: the rustdoc names the author of the method; no publication data were checked, so no work is registered and the function stays a gap.
