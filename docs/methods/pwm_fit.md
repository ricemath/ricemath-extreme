# Methods of src/pwm_fit

## gev_fit_pwm

What it calculates: Fit of the GEV by probability-weighted moments.

Equation: t3 = l3/l2; solve tau3(xi) = 2 a(3)/a(2) - 3 = t3 on [-20, 0.999]; scale = l2/(Gamma(1 - xi) a(2)); loc = l1 - scale (Gamma(1 - xi) - 1)/xi.

Steps: Check sorted data (n >= 3). Compute l1, l2, l3 as in sample_l_moments. Solve for xi with solve_monotone (Illinois with bisection, at most 200 steps). Then scale and loc by the formulas, with continuous limits at xi = 0.

Range and errors: n >= 3, sorted, l2 > 0, a root in [-20, 0.999]. Errors: InvalidInput, NoValue, NoConvergence.

Source: Hosking, Wallis and Wood (1985) is named by the spec and not read. The gap stays.

## gpd_fit_pwm

What it calculates: Fit of the GPD above a known threshold by probability-weighted moments.

Equation: y = x - threshold; shape = 2 - l1/l2; scale = l1 (1 - shape); loc = threshold.

Steps: Check threshold and sorted data (n >= 3, each value >= threshold). Compute l1 and l2 of the excesses with the weights of sample_l_moments. Apply the formulas.

Range and errors: n >= 3, sorted, l2 > 0. Errors: InvalidInput, NoValue.

Source: Hosking and Wallis (1987) is named by the spec and not read. The gap stays.
