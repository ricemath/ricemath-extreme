# Methods of src/gev_mle

## gev_fit_mle

What it calculates: Maximum likelihood fit of the GEV.

Equation: Maximize l(m, s, xi) = sum( -s - (1 + xi) L_i - exp(-L_i) ) with m = loc, s = ln(scale), z_i = (x_i - m) exp(-s), L_i = z_i log1p_ratio(xi z_i).

Steps: Check data (n >= 3, not all equal). Start: PWM fit with shape clamped to [-0.4, 0.4] when the data are sorted, else Gumbel moments with xi0 = 0.1 (xi0 = 0 when the start leaves the support). Run newton_max with the analytic gradient and Hessian (series of r', r'' for |u| < 1/8): Newton step, gradient step when the Hessian is singular, step halving up to 60 times, at most 100 steps.

Range and errors: Errors: InvalidInput, NoValue, NoConvergence.

Derivation: The estimate is the maximum of the GEV log-likelihood l(m, s, xi) = sum ( -s - (1 + xi) L_i - exp(-L_i) ), with m = loc, s = ln(scale) and z_i = (x_i - m) exp(-s) (derived in gev_log_likelihood; the parameter s keeps the scale positive). Method of the code: the start is the PWM fit of gev_fit_pwm with the shape clamped to [-0.4, 0.4] when the data are sorted, else Gumbel moments with xi0 = 0.1 (xi0 = 0 if that start leaves the support). Then newton_max: each step solves H d = -g with the analytic gradient g and Hessian H of l (series for |u| < 1/8 near xi = 0); when H is singular a gradient step is used; the step is halved up to 60 times until l rises and the point stays in the support; the iteration stops after at most 100 steps or when the step and the gradient are small. The data need n >= 3 and not all equal.
