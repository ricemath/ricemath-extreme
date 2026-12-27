# Methods of src/moments

## gev_mean

What it calculates: The mean of the GEV curve.

Equation: mean = loc + scale (Gamma(1 - xi) - 1)/xi for xi < 1; loc + scale EULER at xi = 0.

Steps: Check inputs; xi >= 1 gives NoValue. For |xi| <= 1/4 use r = ln_gamma_1p_ratio(-xi) and (g_1 - 1)/xi = -r exprel(-xi r); else exp_m1(lgamma(1 - xi))/xi. Add loc + scale times that.

Range and errors: loc, shape finite; scale finite > 0; shape < 1. Errors: InvalidInput, NoValue.

Derivation: Let z = (x - loc)/scale and E = (1 + xi z)^(-1/xi). Since F(x) = exp(-E), the variable E has P(E > e) = P(F < exp(-e)) = 1 - exp(-e): E is exponential with mean 1. Solving E = (1 + xi z)^(-1/xi) for x gives x = loc + scale (E^(-xi) - 1)/xi. For an exponential E, the integral of e^(-k xi ln e) exp(-e) de is Gamma(1 - k xi), so E[E^(-k xi)] = Gamma(1 - k xi) for k xi < 1. With k = 1: mean = loc + scale (Gamma(1 - xi) - 1)/xi, finite only for xi < 1 (the code returns NoValue for xi >= 1). At xi -> 0 the series Gamma(1 - xi) = 1 + EULER xi + (EULER^2 + pi^2/6) xi^2/2 + ... gives (Gamma(1 - xi) - 1)/xi -> EULER, so mean = loc + scale EULER. The code evaluates the same value as (g_1 - 1)/xi = -r exprel(-xi r) with r = ln Gamma(1 - xi) for small |xi|, to avoid the loss of digits in the difference; this is an algebraic rewrite with exprel(u) = (exp(u) - 1)/u.

## gev_variance

What it calculates: The variance of the GEV curve.

Equation: variance = scale^2 (Gamma(1 - 2 xi) - Gamma(1 - xi)^2)/xi^2 for xi < 1/2; scale^2 pi^2/6 at xi = 0.

Steps: For |xi| <= 1/4 use D/xi^2 = gamma_variance_ratio(xi) and variance = scale^2 exp(2 l)(D/xi^2) exprel(D), l = ln Gamma(1 - xi). Else D = lgamma(1 - 2 xi) - 2 l and variance = scale^2 exp(2 l) exp_m1(D)/xi^2.

Range and errors: shape < 1/2; scale > 0. Errors: InvalidInput, NoValue.

Derivation: Let z = (x - loc)/scale and E = (1 + xi z)^(-1/xi). Since F(x) = exp(-E), the variable E has P(E > e) = P(F < exp(-e)) = 1 - exp(-e): E is exponential with mean 1. Solving E = (1 + xi z)^(-1/xi) for x gives x = loc + scale (E^(-xi) - 1)/xi. For an exponential E, the integral of e^(-k xi ln e) exp(-e) de is Gamma(1 - k xi), so E[E^(-k xi)] = Gamma(1 - k xi) for k xi < 1. With k = 1 and k = 2: Var[x] = (scale/xi)^2 Var[E^(-xi)] = (scale/xi)^2 (Gamma(1 - 2 xi) - Gamma(1 - xi)^2), finite for xi < 1/2 (NoValue otherwise); loc does not change the spread. At xi -> 0 the series above give Gamma(1 - 2 xi) = 1 + 2 EULER xi + 2 (EULER^2 + pi^2/6) xi^2 + ... and Gamma(1 - xi)^2 = 1 + 2 EULER xi + (2 EULER^2 + pi^2/6) xi^2 + ...; the terms of degree 0 and 1 cancel and the xi^2 term of the difference is (pi^2/6) xi^2, so the variance is scale^2 pi^2/6. The code uses D = ln Gamma(1 - 2 xi) - 2 ln Gamma(1 - xi) and exp_m1(D) so that Gamma(1 - xi)^2 (exp(D) - 1) is formed without the subtraction; this is an algebraic rewrite.

## gpd_mean

What it calculates: The mean of the GPD curve.

Equation: mean = loc + scale/(1 - xi) for xi < 1.

Steps: Check inputs; xi >= 1 gives NoValue; evaluate the formula.

Range and errors: shape < 1. Errors: InvalidInput, NoValue.

Derivation: For the GPD, 1 - F(x) = (1 + xi z)^(-1/xi) = U with z = (x - loc)/scale. U is uniform on (0, 1), because P(U <= u) = P(F >= 1 - u) = u. Solving for x gives x = loc + scale (U^(-xi) - 1)/xi. The integral of u^(-k xi) over (0, 1) is 1/(1 - k xi) for k xi < 1, so E[U^(-xi)] = 1/(1 - xi) and mean = loc + scale (1/(1 - xi) - 1)/xi = loc + scale/(1 - xi). The function returns NoValue for xi >= 1, where the integral diverges. The case xi = 0 (exponential) is the limit: mean = loc + scale.

## gpd_variance

What it calculates: The variance of the GPD curve.

Equation: variance = (scale/(1 - xi))^2/(1 - 2 xi) for xi < 1/2.

Steps: Check inputs; xi >= 1/2 gives NoValue; evaluate the formula.

Range and errors: shape < 1/2. Errors: InvalidInput, NoValue.

Derivation: With U and x as in gpd_mean, x = loc + scale (U^(-xi) - 1)/xi, so Var[x] = (scale/xi)^2 (E[U^(-2 xi)] - E[U^(-xi)]^2). The integral of u^(-k xi) over (0, 1) is 1/(1 - k xi) for k xi < 1, so E[U^(-2 xi)] = 1/(1 - 2 xi) and E[U^(-xi)] = 1/(1 - xi). The difference is 1/(1 - 2 xi) - 1/(1 - xi)^2 = ((1 - xi)^2 - (1 - 2 xi))/((1 - 2 xi)(1 - xi)^2) = xi^2/((1 - 2 xi)(1 - xi)^2). Thus variance = (scale/(1 - xi))^2/(1 - 2 xi), as the code computes with s = scale/(1 - xi). The code returns NoValue for xi >= 1/2; loc has no effect.
