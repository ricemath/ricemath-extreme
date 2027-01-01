# Open-finding repair record

The earlier rechecks remain historical evidence in `report.md`. This record states the
current repair boundary; it assigns no grade. No ignored SVERIF test remains to enable.

| Finding / statements | Status and proof |
|---|---|
| F1: D3.8, D4.10, D4.12 (R4-1) | repaired. `protocol::independent_derivatives_and_density_f32/f64` replay numeric derivatives of an independently summed log likelihood for every score and information component on each side of both signs of `abs(shape*z)=0.5`. Return gradients straddle both signs of `abs(u)=0.5`. `edge_grid::route_map_names_each_component` requires S for every component. |
| F1: D4.3 (R4-2 density) | repaired. `python3 -I tools/sverif/protocol_points.py` independently integrates each density over the full support and checks normalization at 45 decimal digits before emitting references. Partial integrals and independent cdf/sf derivatives are replayed by `protocol::independent_derivatives_and_density_f32/f64`. Shapes -1/4, 0 and 1/4 cover bounded, limiting and heavy-tail supports. |
| F1: D4.8 (R4-2 fit) | repaired for the six fresh samples per width. `protocol::fresh_mle_protocol_f32/f64` check supported observations, positive scale, dimensionless score per observation, GEV likelihood versus the PWM start, reversal and a positive affine transformation. The explicit tolerance is `32 sqrt(eps)` times the component scale: this allows loss of half the significant bits during optimization, rather than claiming fixture-level accuracy for a property of two independently rounded fits. Independent fitted-parameter accuracy remains checked by `fresh_f32/f64` and `edge_grid::mle_and_profile_second_solver_f32/f64` at their generated bounds. This is a finite-sample protocol, not a global convergence guarantee. |
| F1: D3.1 (R4-3 order) | repaired for scalar pairs and data/scalar pairs in all 51 functions in both widths. `all_public_positions_f32/f64` failed on GPD PWM before the repair, then pass after GPD PWM/MLE/profile validate finite data before threshold. Existing covariance and integer-control tests remain active. Full pairwise covariance/critical and integer-control precedence is not claimed. |
| F1: D3.2, D3.22 (R4-3 extremes) | open; not repaired. Existing tests cover nonfinite positions, ten-function distribution subnormal grids, covariance nonfinite entries and one typed density overflow. They do not independently classify every finite extreme in the other 41 functions. This can be closed in this repository, but requires a continuation: generate signed-zero/negative/subnormal/MIN_POSITIVE/MAX references or exact errors in every scalar position and first/middle/last sample and covariance positions, independently classify solver failures, and add f32 overflow witnesses with finite f64 references where mathematically applicable. Do not infer this coverage from successful nonfinite tests. |
| F1: D1.24 upstream inventory | cannot be closed in this offline checkout. The pinned upstream public-method documentation is absent and external source reading is not authorized. A source supplied with permitted provenance is required before comparing the inventory. No upstream text or implementation was fetched. |
| F1: D2.21, D3.23, D4.14, D5.1, D5.2, D5.7, D5.9, D5.11, D5.12, D7.3 | repaired previously; recheck 3 in `report.md` names the second-solver, binding-error and iteration-limit tests. This change preserves their evidence and extends the component route map. |
| F2: D1.25, D6.1, D6.2, D6.3 | repaired previously. `tests/doc_examples.rs` checks the public-item/example map and scope ledger; arithmetic-rule witnesses remain active in `tests/sverif.rs`. |
| F3: D2.7, D7.2 | repaired previously. `f3_l_kurtosis_f32/f64` run without ignore and meet the original bounds. |
| F4: reproducible rule generator | repaired previously. `rule_generator_is_reproducible`, `f32_caller_type_arithmetic_witness` and `f32_coefficient_rounded_once_witness` pass. |
| D7.7 full gate | factory verification pending for this head. The worker instructions prohibit a whole-gate run; focused results below are not a replacement for `GATE GREEN`. |

Focused verification: `mw-test --full tests/sverif.rs tests/pwm_fit.rs tests/gpd_mle.rs
 tests/gpd_profile.rs tests/gev_mle.rs` exits 0; SVERIF reports 27 passed, 0 failed,
0 ignored in 3.25 seconds. The new replay tests fail when the generated protocol
references are absent. The pairwise order witnesses failed before the core repair.
All generated numerical references come from `tools/sverif/protocol_points.py`;
no reference value was entered by hand. The existing fixture corpus is unchanged.
