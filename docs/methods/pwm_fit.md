# Methods of src/pwm_fit

## gev_fit_pwm

What it calculates: Fit of the GEV by probability-weighted moments.

Equation: t3 = l3/l2; solve tau3(xi) = 2 a(3)/a(2) - 3 = t3 on [-20, 0.999]; scale = l2/(Gamma(1 - xi) a(2)); loc = l1 - scale (Gamma(1 - xi) - 1)/xi.

Steps: Check sorted data (n >= 3). Compute l1, l2, l3 as in sample_l_moments. Solve for xi with solve_monotone (Illinois with bisection, at most 200 steps). Then scale and loc by the formulas, with continuous limits at xi = 0.

Range and errors: n >= 3, sorted, l2 > 0, a root in [-20, 0.999]. Errors: InvalidInput, NoValue, NoConvergence.

Derivation: The sample L-moments l1, l2, l3 of sample_l_moments estimate the population ones, which for the GEV are (derivation in gev_l_moments): t3(xi) = 2 (3^xi - 1)/(2^xi - 1) - 3, l2 = scale Gamma(1 - xi)(2^xi - 1)/xi, l1 = loc + scale (Gamma(1 - xi) - 1)/xi. Set t3(xi) = l3/l2 (a function of the shape alone) and solve: t3 rises with xi, so there is one root. The code solves it on [-20, 0.999] by an Illinois step with bisection (solve_monotone, at most 200 steps). Then scale = l2/(Gamma(1 - xi) a(2)) with a(2) = (2^xi - 1)/xi, and loc = l1 - scale (Gamma(1 - xi) - 1)/xi; at xi = 0 the limits are a(2) = ln 2, scale = l2/ln 2 and loc = l1 - EULER scale. These are the moment equations solved for the parameters, so the fit returns parameters whose L-moments equal the sample L-moments.

## gpd_fit_pwm

What it calculates: Fit of the GPD above a known threshold by probability-weighted moments.

Equation: y = x - threshold; shape = 2 - l1/l2; scale = l1 (1 - shape); loc = threshold.

Steps: Check threshold and sorted data (n >= 3, each value >= threshold). Compute l1 and l2 of the excesses with the weights of sample_l_moments. Apply the formulas.

Range and errors: n >= 3, sorted, l2 > 0. Errors: InvalidInput, NoValue.

Derivation: Let y = x - threshold be the excesses, with threshold the location of the GPD. By gpd_l_moments, l1 - threshold = scale/(1 - xi) and l2 = scale/((1 - xi)(2 - xi)). The ratio is (l1 - threshold)/l2 = 2 - xi, so xi = 2 - l1/l2 in the sample values of the excesses, and then scale = (l1 - threshold)(1 - xi). The code computes l1 and l2 of the excesses with the weights of sample_l_moments, applies these two formulas, and returns loc = threshold. The excesses must be at least 0 and n >= 3.
