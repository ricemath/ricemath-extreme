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

Derivation: Let the GPD have threshold loc, scale and shape xi, and let t be a level above loc. The tail function is S(x) = (1 + xi (x - loc)/scale)^(-1/xi). For x > t, S(x)/S(t) = ((scale + xi (x - loc))/(scale + xi (t - loc)))^(-1/xi) = (1 + xi (x - t)/s_t)^(-1/xi) with s_t = scale + xi (t - loc). This is the tail function of a GPD with scale s_t, the same xi and threshold t. By the gpd_mean derivation its mean excess is s_t/(1 - xi) for xi < 1. So E[x - t | x > t] = (scale + xi (t - loc))/(1 - xi), which is the code with level = t and threshold = loc. The code returns NoValue for xi >= 1.

## runs_cluster_count

What it calculates: The number of clusters of the runs method.

Equation: The count of clusters of exceedances separated by at least run non-exceedances.

Steps: Check the inputs, then evaluate as the rustdoc says.

Range and errors: Errors: InvalidInput, NoValue.

Definition: Take the data in time order. A value is an exceedance when it is strictly above the threshold. A cluster ends when at least run values in a row are not above the threshold. The code scans the data once with the counter quiet (the number of non-exceedances since the last exceedance, started at run so that the first exceedance starts a cluster): an exceedance with quiet >= run starts a new cluster and is counted; then quiet is set to 0; a non-exceedance adds 1 to quiet. The result is the number of clusters (0 if there is no exceedance). Edge cases: data need at least two finite values, the threshold must be finite and run >= 1; a value equal to the threshold is not an exceedance.

## runs_extremal_index

What it calculates: The runs estimate of the extremal index.

Equation: clusters / strict exceedances.

Steps: Check the inputs, then evaluate as the rustdoc says.

Range and errors: Errors: InvalidInput, NoValue.

Definition: The runs estimate of the extremal index is the number of clusters (runs_cluster_count with the same threshold and run) divided by the number of strict exceedances: index = clusters/exceedances. It is 1 when every exceedance is its own cluster and falls toward 0 when exceedances come in long groups. Edge cases: no value above the threshold gives NoValue (division by zero); the inputs are checked as in runs_cluster_count (data of at least two finite values, finite threshold, run >= 1).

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

Definition: For data sorted ascending and k with 1 <= k < n, let x_(1) >= ... >= x_(n) be the values in descending order. The Hill estimate is the mean of ln(x_(i)/x_(k+1)) over the k largest values, i = 1 .. k. This is the maximum likelihood estimate of xi for the pure power tail 1 - F = (x/u)^(-1/xi), u = x_(k+1): the log-likelihood of the k values above u is -k ln xi - (1 + 1/xi) sum ln(x_i/u); its derivative -k/xi + (1/xi^2) sum ln(x_i/u) is 0 at xi = (1/k) sum ln(x_i/u). The code takes u = data[n - k - 1] and computes each log as ln_1p((x - u)/u) (or ln x - ln u when the ratio is not finite). Edge cases: unsorted or non-finite data and k outside 1 <= k < n give InvalidInput; u <= 0 or a non-finite result gives NoValue. The interval, moment and Pickands estimators are not covered here.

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
