# Methods of src/gpd_mle

## gpd_fit_mle

What it calculates: Maximum likelihood fit of the GPD above a known threshold.

Equation: Maximize l(s, xi) = sum( -s - (1 + xi) v_i r(xi v_i) ), s = ln(scale), v_i = y_i exp(-s), r(u) = ln(1 + u)/u, y_i = x_i - threshold.

Steps: Check threshold, data (n >= 3), values >= threshold, not all equal. Start from moments of the excesses, xi0 = (1 - mean^2/var)/2 clamped to [-0.4, 0.4]. Run newton_max as for gev_fit_mle (stop weights [1, 1]).

Range and errors: Errors: InvalidInput, NoValue, NoConvergence.

Derivation: The estimate is the maximum of the GPD log-likelihood l(s, xi) = sum ( -s - (1 + xi) v_i r(xi v_i) ), s = ln(scale), v_i = y_i exp(-s), y_i = x_i - threshold, r(u) = ln(1 + u)/u (derived in gpd_log_likelihood; (1 + xi) ln(1 + xi v)/xi = (1 + xi) v r(xi v)). Method of the code: the start is from the moments of the excesses, xi0 = (1 - mean^2/var)/2 clamped to [-0.4, 0.4], and the scale from mean (1 - xi0). Then newton_max as for gev_fit_mle: Newton step with the analytic gradient and Hessian, gradient step if singular, step halving up to 60 times, stop after at most 100 steps. The data need n >= 3, each value >= threshold, not all equal.

## gpd_profile_log_likelihood

What it calculates: Profile log-likelihood of the GPD for a fixed shape: the best value over the scale.

Equation: l_p(xi) = max over s of l(s, xi); the result is [scale_hat, l_p].

Steps: Check threshold, data, shape (in this order). Start at max(mean (1 - shape), -2 shape max_excess). Maximize over ln(scale) by Newton iteration.

Range and errors: shape finite and > -1; data not constant. Errors: InvalidInput, NoValue, NoConvergence.

Derivation: The profile log-likelihood for a fixed shape xi is l_p(xi) = max over s of l(s, xi), with l as in gpd_fit_mle. The code starts at the scale max(mean (1 - xi), -2 xi max_excess) (so that the largest excess is in the support) and maximizes over ln(scale) by a Newton iteration with step halving. The result is [scale_hat(xi), l_p(xi)]. Inputs are checked in the order threshold, data, shape (shape > -1).

## gpd_shape_profile_interval

What it calculates: Interval of shapes whose profile deviance is below a critical value.

Equation: 2 (l_p(xi_hat) - l_p(xi)) = critical; the two roots are the ends.

Steps: Fit; step by 0.1 from the fitted shape toward each boundary of [-0.99, 3] until the deviance passes critical; solve the bracketed equation.

Range and errors: critical finite and > 0. Errors: InvalidInput, NoValue, NoConvergence.

Derivation: The interval is the set of shapes whose profile is less than critical/2 below the maximum: 2 (l_p(xi_hat) - l_p(xi)) <= critical, with xi_hat from gpd_fit_mle and l_p from gpd_profile_log_likelihood. The limit law of the likelihood ratio (chi-squared with one degree of freedom, so critical = 3.84 for 95 percent) is a theorem of maximum likelihood theory that is named here as used, not proved. The code steps from xi_hat by 0.1 toward each boundary of [-0.99, 3] until 2 (l_p(xi_hat) - l_p(xi)) passes critical, then solves the bracketed equation 2 (l_p(xi_hat) - l_p(xi)) = critical for each end; if the deviance does not pass critical before the boundary, the boundary is the end.
