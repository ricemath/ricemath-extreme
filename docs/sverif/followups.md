KEY_TAIL: SVERIF-FIX-R4-1-SCORE-SWITCH-SECOND-ROUTE
TITLE: Replay score, information and gradient switches against an independent derivative
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F1 part D3.8, D4.10 and D4.12 (SKIPPED in recheck 3). No ignored test in tests/sverif.rs belongs to this row. Add a route S for gev_score, gpd_score, gev_observed_information and gpd_observed_information (numeric first and second derivatives of an own mpmath log-likelihood), and add switch rows at abs(shape*z)=0.5 for the derivative series and abs(u)=0.5 for the return-level gradient h, on both sides of each switch, in both widths. Check that observed information is symmetric and that a diagonal covariance gives sum(g_i^2*V_ii). Preserve formulas, signatures and fixture bounds.
Files it may change: tests/sverif.rs, tests/sverif/, tools/sverif/, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given points on both sides of abs(shape*z)=0.5, when gev_score, gpd_score and both observed_information functions are replayed in both widths, then O and the numeric-derivative route S agree within the generated bound (tests/sverif.rs).
2. Given points on both sides of abs(u)=0.5, when both return-level gradients are replayed in both widths, then each component meets its generated bound against S (tests/sverif.rs).
3. Given the route map in docs/sverif/report.md, when route_map_names_each_component runs, then each score and observed-information component names S (tests/sverif.rs).
4. Given the new tests, when `cargo test --offline --test sverif` runs, then each finishes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R4-2-FRESH-DENSITY-AND-FIT-PROTOCOL
TITLE: Add the fresh density-integral and MLE-fit protocols
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F1 part D4.3 and D4.8 (SKIPPED in recheck 3). No ignored test in tests/sverif.rs belongs to this row. Generate with mpmath the integral of each GEV/GPD density over its support and the numeric derivatives of cdf and sf on open support, and for fresh samples the MLE score at the fit, the PWM-start likelihood, and the fits after a location/scale transformation and a data permutation. Replay them in both widths. Preserve formulas, signatures and fixture bounds.
Files it may change: tests/sverif.rs, tests/sverif/, tools/sverif/, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given fresh GEV and GPD parameters, when the density integral and the cdf/sf derivatives are compared with the crate pdf, cdf and sf in both widths, then each meets its generated bound (tests/sverif.rs).
2. Given fresh samples, when gev_fit_mle and gpd_fit_mle succeed, then the score at the fit is within the generated bound of zero, the scale is positive and the GEV likelihood is not lower than at the PWM start (tests/sverif.rs).
3. Given a location/scale transformation or a permutation of a fresh sample, when it is fitted, then the fit maps to the original fit within the generated bound (tests/sverif.rs).
4. Given the new tests, when `cargo test --offline --test sverif` runs, then each finishes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R4-3-ERROR-ORDER-AND-EXTREME-POSITIONS
TITLE: Check error order and extreme finite values in every float position
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the F1 part D3.1, D3.2 and D3.22 (SKIPPED in recheck 3). No ignored test in tests/sverif.rs belongs to this row. Add a witness that two invalid inputs report the first in signature order for each of the 51 functions; put +-0, a negative finite value, the smallest and largest subnormal, MIN_POSITIVE and MAX in every scalar float position and in first/middle/last data and covariance entries of the 41 functions outside the distribution grid; classify each f32 overflow case with a valid f64 result as NoValue without f64 inputs. Expected kinds and values come from the generators in tools/sverif/.
Files it may change: tests/sverif.rs, tests/sverif/, tools/sverif/, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given two invalid float arguments, when each of the 51 functions is called in both widths, then the InvalidInput error names the first argument in signature order (tests/sverif.rs).
2. Given each extreme finite value in each scalar float position and first/middle/last data and covariance entry, when the 41 functions are called in both widths, then each returns the generated value within its bound or the generated error kind (tests/sverif.rs).
3. Given f32 inputs whose exact result exceeds f32 MAX but not f64 MAX, when the f32 function is called, then it returns NoValue (tests/sverif.rs).
4. Given the new tests, when `cargo test --offline --test sverif` runs, then each finishes in under 5 seconds.
