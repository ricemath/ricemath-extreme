# Methods of src/return_level

## gev_return_level

What it calculates: The GEV level that a block maximum passes with probability 1/period.

Equation: y = -ln_1p(-1/period); ly = ln(y); level = loc + scale (-ly) exprel(-xi ly).

Steps: Check period > 1 and parameters; compute y, ly; evaluate.

Range and errors: period finite > 1. Errors: InvalidInput, NoValue.

Derivation: The return level for the return period T is the level that is passed with the probability 1/T in one block: F(x) = 1 - 1/T. With F(x) = exp(-(1 + xi z)^(-1/xi)), set y = -ln(1 - 1/T): (1 + xi z)^(-1/xi) = y, so 1 + xi z = y^(-xi) and x = loc + scale (y^(-xi) - 1)/xi. With ly = ln y, y^(-xi) = exp(-xi ly), so x = loc + scale (-ly) exprel(-xi ly), the form of the code; the limit xi -> 0 is loc - scale ln y. The code takes y = -ln_1p(-1/T), which is the same number without the rounding of 1 - 1/T for large T, and needs T > 1.

## gpd_return_level

What it calculates: The GPD level that one of period observations passes on average.

Equation: m = period rate; lm = ln(m); level = threshold + scale lm exprel(xi lm).

Steps: Check period > 0, 0 < rate <= 1, threshold, scale, shape; m < 1 gives NoValue; evaluate.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The m-observation level is the level that one of m = period observations passes on average. With the exceedance rate p per observation (the probability of being above the threshold) the probability that an observation passes x > threshold is p (1 - F(x)), so m p (1 - F(x)) = 1. For the GPD, 1 - F(x) = (1 + xi (x - threshold)/scale)^(-1/xi), so (m p)^xi = 1 + xi (x - threshold)/scale, that is x = threshold + scale ((m p)^xi - 1)/xi. With lm = ln(m p) the code writes this as threshold + scale lm exprel(xi lm); the limit xi -> 0 is threshold + scale ln(m p). If m p < 1 the level is below the threshold (the model does not apply) and the code returns NoValue.

## gev_return_level_gradient

What it calculates: The gradient of the GEV return level in (loc, scale, shape).

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The gradient is the vector of the partial derivatives of the level function, and the variance is by the first-order rule (the delta method) g^T V g, where V is the covariance matrix of the estimated parameters. Level x = loc + scale (y^(-xi) - 1)/xi with y fixed by the period. d x/d loc = 1. d x/d scale = (y^(-xi) - 1)/xi. d x/d xi = scale d/d xi[(y^(-xi) - 1)/xi] = scale (-ln(y) y^(-xi) xi - (y^(-xi) - 1))/xi^2 by the quotient rule. With w = -xi ln y this is scale (ln y)^2 (w e^w - e^w + 1)/w^2, a function that is 1/2 at w = 0, so the code uses a series for small |w| and the closed form otherwise. The order of the result is (loc, scale, shape).

## gev_return_level_variance

What it calculates: The delta-method variance g' cov g of the GEV return level.

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The gradient is the vector of the partial derivatives of the level function, and the variance is by the first-order rule (the delta method) g^T V g, where V is the covariance matrix of the estimated parameters. The code calls gev_return_level_gradient for g = (d x/d loc, d x/d scale, d x/d xi) and returns g^T V g with V the 3 by 3 covariance of (loc, scale, shape), which must be finite and symmetric. A negative or non-finite result gives NoValue. The first-order rule is the first-order Taylor expansion of the level around the estimate: Var[x(theta_hat)] = g^T V g + o(|theta_hat - theta|^2).

## gpd_return_level_gradient

What it calculates: The gradient of the GPD return level in (rate, scale, shape).

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The gradient is the vector of the partial derivatives of the level function, and the variance is by the first-order rule (the delta method) g^T V g, where V is the covariance matrix of the estimated parameters. Level x = threshold + scale ((m p)^xi - 1)/xi with m = period, p = rate, lm = ln(m p). The partial derivatives are: d x/d p = scale (m p)^xi / p (by the chain rule, d (m p)^xi/d p = xi (m p)^xi / p, divided by xi); d x/d scale = ((m p)^xi - 1)/xi = lm exprel(xi lm); d x/d xi = scale lm^2 h(xi lm) with h(u) = (u e^u - e^u + 1)/u^2 (by the quotient rule as for the GEV; h(0) = 1/2). The order of the result is (rate, scale, shape); the threshold is not a fitted parameter here, so it has no entry. NoValue when m p < 1.

## gpd_return_level_variance

What it calculates: The delta-method variance g' cov g of the GPD return level.

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The gradient is the vector of the partial derivatives of the level function, and the variance is by the first-order rule (the delta method) g^T V g, where V is the covariance matrix of the estimated parameters. The code calls gpd_return_level_gradient for g = (d x/d rate, d x/d scale, d x/d xi) and returns g^T V g with V the 3 by 3 covariance of (rate, scale, shape), which must be finite and symmetric. The rate is a part of V: when it is estimated as the number of exceedances k in n observations, its variance is p (1 - p)/n (binomial), and the caller puts it in V; the function does not add it. A negative or non-finite result gives NoValue.

## gev_return_period

What it calculates: The period of a GEV level (the inverse of gev_return_level).

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The return period of a level x is the inverse of the probability that a block maximum passes x: T = 1/(1 - F(x)), the inverse of gev_return_level (solve F(x) = 1 - 1/T for T). With F(x) = exp(-L) and L = (1 + xi z)^(-1/xi), 1 - F = -expm1(-L), so T = 1/(-expm1(-L)); the code computes it so that the result is exact for large T. A level at or below the lower end of the support has F = 0, so the period is one block (the code returns 1); at or above the upper end (xi < 0) F = 1 and the code returns NoValue.

## gpd_return_period

What it calculates: The period of a GPD level (the inverse of gpd_return_level).

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The inverse of gpd_return_level. From m p (1 - F(x)) = 1, the number of observations that one passes is m = 1/(p (1 - F(x))) with 1 - F(x) = (1 + xi (x - threshold)/scale)^(-1/xi). The code returns m, the return period in observations, from this formula with exprel/log forms for small xi; at xi = 0 it is exp((x - threshold)/scale)/p. A level at or below the threshold has no exceedance model and gives NoValue.

## gev_return_level_interval

What it calculates: The interval level +/- z sqrt(variance) of the GEV return level.

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The gradient is the vector of the partial derivatives of the level function, and the variance is by the first-order rule (the delta method) g^T V g, where V is the covariance matrix of the estimated parameters. The interval is level +- z sqrt(Var), where Var is gev_return_level_variance and z is a positive normal quantile that the caller gives (1.96 for 95 percent). The normal law of the estimate is the large-sample result of maximum likelihood theory, used here and not proved. The bounds may lie outside the support of the fitted curve.

## gpd_return_level_interval

What it calculates: The interval level +/- z sqrt(variance) of the GPD return level.

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The gradient is the vector of the partial derivatives of the level function, and the variance is by the first-order rule (the delta method) g^T V g, where V is the covariance matrix of the estimated parameters. The interval is level +- z sqrt(Var), where level is gpd_return_level and Var is gpd_return_level_variance; z is a positive normal quantile that the caller gives. The normal law of the estimate is the large-sample result of maximum likelihood theory, used here and not proved. The bounds may lie outside the support of the fitted curve.
