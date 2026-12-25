# Methods of src/gev_mle

## gev_fit_mle

What it calculates: Maximum likelihood fit of the GEV.

Equation: Maximize l(m, s, xi) = sum( -s - (1 + xi) L_i - exp(-L_i) ) with m = loc, s = ln(scale), z_i = (x_i - m) exp(-s), L_i = z_i log1p_ratio(xi z_i).

Steps: Check data (n >= 3, not all equal). Start: PWM fit with shape clamped to [-0.4, 0.4] when the data are sorted, else Gumbel moments with xi0 = 0.1 (xi0 = 0 when the start leaves the support). Run newton_max with the analytic gradient and Hessian (series of r', r'' for |u| < 1/8): Newton step, gradient step when the Hessian is singular, step halving up to 60 times, at most 100 steps.

Range and errors: Errors: InvalidInput, NoValue, NoConvergence.

Source: not traced; the algorithm is written from the likelihood definition. The gap stays.
