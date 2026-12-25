# Methods of src/gpd_mle

## gpd_fit_mle

What it calculates: Maximum likelihood fit of the GPD above a known threshold.

Equation: Maximize l(s, xi) = sum( -s - (1 + xi) v_i r(xi v_i) ), s = ln(scale), v_i = y_i exp(-s), r(u) = ln(1 + u)/u, y_i = x_i - threshold.

Steps: Check threshold, data (n >= 3), values >= threshold, not all equal. Start from moments of the excesses, xi0 = (1 - mean^2/var)/2 clamped to [-0.4, 0.4]. Run newton_max as for gev_fit_mle (stop weights [1, 1]).

Range and errors: Errors: InvalidInput, NoValue, NoConvergence.

Source: not traced. The gap stays.

## gpd_profile_log_likelihood

What it calculates: Profile log-likelihood of the GPD for a fixed shape: the best value over the scale.

Equation: l_p(xi) = max over s of l(s, xi); the result is [scale_hat, l_p].

Steps: Check threshold, data, shape (in this order). Start at max(mean (1 - shape), -2 shape max_excess). Maximize over ln(scale) by Newton iteration.

Range and errors: shape finite and > -1; data not constant. Errors: InvalidInput, NoValue, NoConvergence.

Source: not traced. The gap stays.

## gpd_shape_profile_interval

What it calculates: Interval of shapes whose profile deviance is below a critical value.

Equation: 2 (l_p(xi_hat) - l_p(xi)) = critical; the two roots are the ends.

Steps: Fit; step by 0.1 from the fitted shape toward each boundary of [-0.99, 3] until the deviance passes critical; solve the bracketed equation.

Range and errors: critical finite and > 0. Errors: InvalidInput, NoValue, NoConvergence.

Source: not traced. The gap stays.
