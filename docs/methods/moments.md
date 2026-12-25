# Methods of src/moments

## gev_mean

What it calculates: The mean of the GEV curve.

Equation: mean = loc + scale (Gamma(1 - xi) - 1)/xi for xi < 1; loc + scale EULER at xi = 0.

Steps: Check inputs; xi >= 1 gives NoValue. For |xi| <= 1/4 use r = ln_gamma_1p_ratio(-xi) and (g_1 - 1)/xi = -r exprel(-xi r); else exp_m1(lgamma(1 - xi))/xi. Add loc + scale times that.

Range and errors: loc, shape finite; scale finite > 0; shape < 1. Errors: InvalidInput, NoValue.

Source: not traced. The formula is the textbook one; the series branch is written in the module header of src/moments.rs. No derivation is written here, so the function stays a gap.

## gev_variance

What it calculates: The variance of the GEV curve.

Equation: variance = scale^2 (Gamma(1 - 2 xi) - Gamma(1 - xi)^2)/xi^2 for xi < 1/2; scale^2 pi^2/6 at xi = 0.

Steps: For |xi| <= 1/4 use D/xi^2 = gamma_variance_ratio(xi) and variance = scale^2 exp(2 l)(D/xi^2) exprel(D), l = ln Gamma(1 - xi). Else D = lgamma(1 - 2 xi) - 2 l and variance = scale^2 exp(2 l) exp_m1(D)/xi^2.

Range and errors: shape < 1/2; scale > 0. Errors: InvalidInput, NoValue.

Source: not traced; no derivation is written here, so the function stays a gap.

## gpd_mean

What it calculates: The mean of the GPD curve.

Equation: mean = loc + scale/(1 - xi) for xi < 1.

Steps: Check inputs; xi >= 1 gives NoValue; evaluate the formula.

Range and errors: shape < 1. Errors: InvalidInput, NoValue.

Source: not traced; no derivation is written here, so the function stays a gap.

## gpd_variance

What it calculates: The variance of the GPD curve.

Equation: variance = (scale/(1 - xi))^2/(1 - 2 xi) for xi < 1/2.

Steps: Check inputs; xi >= 1/2 gives NoValue; evaluate the formula.

Range and errors: shape < 1/2. Errors: InvalidInput, NoValue.

Source: not traced; no derivation is written here, so the function stays a gap.
