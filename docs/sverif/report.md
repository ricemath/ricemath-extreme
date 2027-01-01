# Release verification

Current recheck: 2027-01-01, base `99349b1f22eb6356da3ce316fe949cd0ad34608a`.
The latest statement table and finding dispositions at the end supersede historical
results below. Grade B is the lowest grade of the open findings. The full gate is reserved
for factory verification in this session; no current GATE GREEN is claimed.

F2: all 51 functions now link the shared caller-type/coefficient rule and give units, spec provenance and compiling examples in both widths. `tests/doc_examples.rs` checks these and the reconciled scope ledger in `docs/sverif/expansion.md`; PLAN remains historical.

| Evidence route | Replay location and limit |
|---|---|
| O/X and substitute S | Module fixture tests use generated references via `tests/common/`; extended modules replay component references. L-moments, PWM and GPD mean excess use generator route S instead of X; runtime replay is O, not a new S run. |
| Second solver S | `tests/sverif.rs::edge_grid::mle_and_profile_second_solver_f32/f64` replay `os` rows of `tests/sverif/generated/edge_points.tsv` for `gev_fit_mle`, `gpd_fit_mle`, `gpd_profile_log_likelihood` and `gpd_shape_profile_interval` (3 fresh cases each). Route S in `tools/sverif/edge_points.py` uses its own log-likelihood, numeric scores and different solvers (multidimensional Newton for GEV, bisection of the scale score in log scale, secant on the envelope shape score, Illinois on the interval crossing) at 45 digits; the generator stops if O and S differ by more than k eps(f64) scale. |
| Switch points | `edge_grid::likelihood_and_gradient_switch_f32/f64` replay `switch` rows: GEV/GPD log-likelihood and return-level gradient at shape 0, +-2^-12, +-2^-24, +-2^-40, +-f32 smallest normal and +-f32 smallest subnormal, each with O and an independent S (density-derivative likelihood; numeric derivative of the return level). |
| Fresh O and available X | `tests/sverif.rs::fresh_f32` and `fresh_f64`; all 51 functions, complete returned components; F3 witnesses remain separate. |
| P | Each spec's named module test checks properties; `tests/replay_guard.rs` checks that broken replay values are rejected. |
| Public errors | `all_public_positions_f32/f64` checks NaN and both infinities in scalar fields and first/middle/last data entries for all 51 functions. Integer controls, covariance and interval critical values retain their module tests. |
| Public iteration limit | `iteration_limit_witness::public_iteration_limit_witnesses` exercises GEV and GPD MLE in both widths; f64 additionally checks the exact Newton iteration-limit reason. |
| Binding parity | Existing C replay covers 31 functions; wasm and ctypes replay consume the generated native result stream. Parity against Rust is not an independent numerical oracle. The baseline's missing binding cases remain open. |
Validation: 15 documentation tests, seven active SVERIF tests and all 103 doctests pass; focused suites finish below one minute. The gate passes through XLL build/lints but exits 1 at Wine: server-directory creation under read-only `/run/user/1000/wine` fails, including with a writable XDG_RUNTIME_DIR. No GATE GREEN result.
No F1/F2 tests are ignored; the two existing ignored accuracy witnesses belong to F3. Fixtures, formulas, signatures, bounds and provenance are unchanged.
F1 remains partial: upstream-method inventory, fresh O/S consistency, exhaustive edge/switch cases and binding error replay remain open. Historical SKIPPED statements are not passing evidence.
Base: ed45fec7bdb1e3e799800f7efc4d83d70a80183a; 2026-12-06. Grade D under the requested bound-based rubric: F3 is an interior accuracy failure, not a missing function. Implementation files and protected inputs are unchanged. All 51 base functions exist. Each grouped table status and evidence applies individually to every listed statement ID. Absent later bindings (including pyo3) are deferred; task-service state was not accessed.
| Statement ID | Result | Evidence / limitation |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19, D1.20, D1.21, D1.22, D1.23, D1.26, D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18, D2.19, D2.20, D3.3, D3.4, D3.5, D3.6, D3.7, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21, D4.1, D4.2, D4.4, D4.5, D4.6, D4.7, D4.9, D4.11, D4.13, D4.15, D4.16, D4.17, D5.3, D5.4, D5.5, D5.6, D5.8, D5.10, D6.4, D6.5, D6.6, D7.1, D7.4, D7.5, D7.6 | yes | check_specs: 19 specs, 51 functions implemented; typed dispatch and existing reexports/type tests; stub-token search empty; std/no_std builds. 528 independently generated rows, all 51 functions, both rounded types; three to six inputs per function; active tests pass except F3 regressions. Existing typed Rust module replay/property tests passed; fresh scalar/component replay in tests/sverif.rs. Finite evidence only. Baseline C/wasm/Go/ctypes declarations and existing replay/error tests inspected; first gate passed C smoke (191), wasm bit parity (15447), Go race and Python tests. Public Rust docs and spec range/citation metadata inspected; shape conversions match PROVENANCE; existing 52 doctests pass. Manifest checker: 6 files match. Fresh script imports permitted mathematical oracles and never calls the crate. Two ignored tests name F3 and fail independently; original tests remain active; existing mutation tests exercise hard branches. Rust freshness guard checks original typed argument/sample tuples. Generated bounds use mathematical condition scales and independent typed mirror, never crate output. Focused run: four active tests pass, two diagnostic tests fail as expected; total under two seconds. No board/history/Petri operations. |
| D1.24, D2.21, D3.1, D3.2, D3.8, D3.22, D3.23, D4.3, D4.8, D4.10, D4.12, D4.14, D5.1, D5.2, D5.7, D5.9, D5.11, D5.12, D7.3, D7.7 | SKIPPED | F1: pinned upstream public-method documentation unavailable; no network or source reading permitted. F1: complete fresh quantile-integral/second-solver route S agreement not asserted; helper-returned S is not itself a test. F1: positional nonfinite checks cover eight distributions and typed subnormal overflow, not every scalar/data/covariance slot; no recorded public iteration-limit witness; complete switch/subnormal grid absent. F1: derivative/reference and existing property tests exist, but full fresh independent integral/fit/interval protocol not completed. F1: full C replay subset and public NoConvergence/error-boundary witnesses incomplete; binding audit below names gaps; fresh binding-edge parity absent. F1: full per-component O/X/S/P route map incomplete; no skip counted as successful independence. F1: prescribed TMPDIR fails MATLAB external-output policy; external-temp gate reaches XLL, then Wine runtime storage is read-only. No GATE GREEN was obtained. |
| D2.7, D7.2 | yes (recheck 1) | F3 closed: `cargo test --offline --test sverif` gives "9 passed; 0 failed; 0 ignored"; f3_l_kurtosis_f64 and f3_l_kurtosis_f32 run without `#[ignore]` and meet the original generated bounds. |
| D1.25 | yes (recheck 1) | F2 part closed: `cargo test --offline --test doc_examples` gives "15 passed; 0 failed"; scope_ledger_separates_implemented_additions_from_exclusions checks the eight implemented specs against `docs/sverif/expansion.md`, which also names the remaining exclusions, the language override and the non-exhaustive platform matrix. |
| D6.1, D6.2, D6.3 | no (recheck 1) | F2 still open: every_public_function_documents_rule_unit_and_examples checks the 51 functions only. D6.1: public types, fields and constants have no checklist. D6.2: no example-to-item map and no checked binding examples (C, Node, Go, ctypes). D6.3: the stated rule is documented, but no discriminating f32 point proves that the arithmetic matches it. |
| D6.1, D6.2, D6.3 | yes (recheck 2) | F2 closed. D6.1/D6.2: fix R2-3 documents public types, fields and constants (src doc comments) and maps each public item to an example in `docs/sverif/example-map.md`; `tests/doc_examples.rs` checks both and passes in the gate. D6.3: fix R2-4 `f32_coefficient_rounded_once_witness` and `f32_caller_type_arithmetic_witness` in tests/sverif.rs pass on discriminating f32 points. See F4 for the reproducibility check. |
| D5.1, D5.2, D5.7, D5.9, D5.11, D5.12 | SKIPPED (recheck 2, partly closed) | Fix R2-1: `capi/tests/replay_extended.rs` replays the 20 extended functions in both widths within the fixture bounds and checks that the C error kind and field equal the Rust error for NaN, both infinities, -1, 0, n=0, n=usize::MAX and empty data; these tests pass in the gate. Still open: Go (`go/edge_parity_test.go`), wasm (`wasm/tests/edge_parity.mjs`) and ctypes (`python/tests/test_edge_parity.py`) check only NaN, not infinities and out-of-range values; no binding test triggers a public NoConvergence error. |
| (first check) D1.25, D2.7, D6.1, D6.2, D6.3, D7.2 | no | Superseded by the three rows above. F2: stale PLAN exclusions include implemented profile/delta, r-largest/point-process, extremal and tail-index additions. F3: GEV L-kurtosis exceeds the independent bound at two interior shapes; both ignored regressions fail. F2: headings pass for 51 functions, but function-specific f32 rules and examples for both widths are missing (gev_pdf is a witness). F3: two spec-bound violations retained as ignored failing tests; active checks keep original generated bounds. |
F1 (B), all SKIPPED statements: the precise missing evidence is in the table. cargo public-api is absent (root pub use declarations used instead). Pinned upstream documentation is unavailable. --upstream-src is rejected because PROVENANCE permits package value calls only. No download was attempted under the no-network instruction. cargo llvm-cov --offline --locked -j 2 --summary-only exited 0: regions 97.16%, functions 98.31%, lines 98.14%; no branch measurement. Coverage is diagnostic, not correctness evidence. Python gate: 134 passed, two skipped (the gate output did not name their reasons; those reasons remain SKIPPED); three replay tests passed. The prescribed TMPDIR under target caused test_pkg.m to fail: "build_pkg: output must be outside the checkout" (gate exit 1). The external temporary-directory rerun passed MATLAB and Excel, then Wine failed with "wineserver: mkdir <runtime>/wine/server-...: Read-only file system" (runtime path redacted) (gate exit 1). A direct XLL harness retry with checkout-local XDG_RUNTIME_DIR failed with the same read-only-runtime error, so the Wine step cannot be completed in this sandbox. All earlier gate stages through Excel passed. The final repeated gate is stopped after confirming that environment blocker. No protected test was modified.
F2 (B), open after recheck 1 for D6.1-D6.3 only; D1.25 closed (see table). First check: PLAN excludes features now present in implemented specs. All function sections pass check_fn_docs, but gev_pdf and the other numeric functions omit individual f32 evaluation rules; gev_pdf has only an f64 example. Public types/boundary items also lack a complete example-to-item map. This is documentation evidence, not a numeric failure.
F3 (D), D2.7/D7.2: closed in recheck 1 (both regressions are active and pass; evidence in the table). First check: mpmath 1.4.1 at 60 digits via gen_l_kurtosis.oracle gives f64 shape 0.249987: expected 0.24084287645956015, actual 0.2408428764595631, bound 2.568132969052225e-15. At f32-rounded shape 0.250016987323761: expected 0.24085734233784989, actual 0.24085589, bound 1.3788965125452172e-6. Both rows use k=32 selected before Rust execution by gen_l_kurtosis.typed_formula, its independent mirror rule. These are interior points: the L-kurtosis implementation switches at abs(shape)=0.001, not 0.25. No implementation fix or bound relaxation was made.
Diagnostic command: cargo test --offline --locked -j 2 --test sverif -- --ignored returned 101: "running 2 tests", "f3_l_kurtosis_f32 ... FAILED", "f3_l_kurtosis_f64 ... FAILED", "0 passed; 2 failed". Normal command returned 0: "4 passed; 0 failed; 2 ignored". Failure diagnostics identify the exact generated row, actual value and bound.
Binding audit: C replay.rs covers 31 functions and omits 20 from full fixture replay: gev/gpd L-kurtosis, score, observed-information, return-period and return-level-interval; GPD profile and shape-profile interval; GEV r-largest and point-process likelihood; runs count/index and intervals index; Hill, moment and Pickands. smoke.c covers 12 of these but not score/information (four), r-largest/point-process (two) or profile/interval (two). Go cgo has the declared 31-function base subset; later additions are deferred, not omissions. Go pure and ctypes tests name all 51; wasm dynamically checks every catalog entry at both widths. Public NoConvergence is not established by mapping code or a private solver test; boundary-only panic/unknown errors are inspected, not deliberately triggered. New fresh-edge binding parity remains SKIPPED.
Oracle: Python 3.14, mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1 from local cache under target/sverif-venv. 528 rows, 264 per width; scalar/component O references have 17 significant digits. 312 rows contain permitted upstream/independent-loop values. Fixed covariance is diag(0.01,0.02,0.001), interval z=1.7, runs gap=2 and r-largest r=1; these fixed inputs are rounded to each type before both oracle and Rust evaluation. Original fixtures are unchanged. This sample cannot certify the entire numeric domain.
Post-check repair: Pyright, Vulture, Refurb and Ruff pass; generator replay is byte-identical and SVERIF tests pass (4 active, 2 ignored). The requested local-TMPDIR gate fails the existing MATLAB outside-checkout output rule; with external temporary storage, all checks through XLL lint pass, but Wine cannot create its server directory (read-only file system). A writable XDG_RUNTIME_DIR override also fails; GATE GREEN could not be reproduced in this sandbox.
Recheck 1 (base 0a9dc03c8c14fc9ebf92d87a88c05d8626348f54, after EXTREME-SVERIF-FIX-1-VERIFICATION-DOCS and EXTREME-SVERIF-FIX-2-L-KURTOSIS): `cargo test --offline --test sverif` returned 0 with "9 passed; 0 failed; 0 ignored" in 0.86 s, so no test in tests/sverif.rs is ignored. F3 is closed. F2 is open (B) for D6.1-D6.3. F1 is open (B): the public iteration-limit witness and the all-function positional checks now exist and pass, but the SKIPPED rows keep these gaps: pinned upstream public-method documentation (no network and no source reading; extending provenance needs the owner), fresh O/S agreement for quantile-integral and second-solver routes, nonfinite checks for covariance and integer slots, the switch/subnormal grid, the per-component O/X/S/P route map, the 20 functions without C replay and binding error parity. The retry of the SKIPPED statements imported mpmath (`python3 -I -c 'import mpmath'` gives 1.3.0); mpmath does not supply the missing upstream documentation or binding replay, so those statements stay SKIPPED with the reasons above. The generator was not rerun: its output would only change the header date and versions, and the fresh rows already pass. Superseded lines above: statements of "two ignored" tests and the earlier gate result are from the first check. In recheck 1, `bash tools/gate.sh` exited 0, including the XLL harness under Wine, and its last line was GATE GREEN.
SVERIF: B 2026-12-07 0a9dc03c8c14fc9ebf92d87a88c05d8626348f54

Fix R2-2 (core edge grid and route map; tests only): `tests/sverif.rs::edge_grid` adds fresh O/S agreement for 13 quantile-integral and second-solver functions per width (distribution mean, variance and L-moments at standard loc/scale, GPD mean excess, return levels, sample L-moments, mean excess, GEV/GPD PWM fits), each O/S pair within the generated f64 bound and each crate value within the width bound of O and S; NaN and both infinities in all nine covariance entries of the four return-level variance/interval functions return InvalidInput `cov` in both widths; the integer controls (`run`, `k`, `r`) cannot hold NaN or infinity by type, so 0, n and usize::MAX are checked for InvalidInput instead; the shape-switch and subnormal grid (0, smallest and largest subnormal, MIN_POSITIVE, both signs, 2^-12/2^-24/2^-40, subnormal x) of the ten distribution functions meets its generated bound in both widths. Generator: `tools/sverif/edge_points.py` (mpmath 1.3.0 on this machine; grid rows at 700 digits because the 60-digit route O returned loc for a subnormal GEV quantile shape). Still SKIPPED: D1.24 pinned upstream documentation (no source authorized); GEV/GPD MLE and profile second-solver S, D3.8 likelihood/return-gradient switch points, D4.3/D4.8/D4.10/D4.12/D4.14 full fresh protocols and D7.7 external-temp gate remain as in the table; this row adds evidence, it does not mark them yes.

Route map (generated by tools/sverif/route_map.py; columns: function, returned component index, routes; O fresh mpmath reference, X external value present in fresh_points.tsv, S second independent mpmath route in edge_points.tsv, P property tests named by the spec; checked by tests/sverif.rs::edge_grid::route_map_names_each_component):

| Route | Function | Component | Routes |
|---|---|---|---|
| route | gev_cdf | 0 | OXSP |
| route | gev_fit_mle | 0 | OSP |
| route | gev_fit_mle | 1 | OSP |
| route | gev_fit_mle | 2 | OSP |
| route | gev_fit_pwm | 0 | OSP |
| route | gev_fit_pwm | 1 | OSP |
| route | gev_fit_pwm | 2 | OSP |
| route | gev_l_kurtosis | 0 | OP |
| route | gev_l_moments | 0 | OSP |
| route | gev_l_moments | 1 | OSP |
| route | gev_l_moments | 2 | OSP |
| route | gev_l_moments | 3 | OSP |
| route | gev_ln_pdf | 0 | OXP |
| route | gev_log_likelihood | 0 | OXP |
| route | gev_mean | 0 | OXSP |
| route | gev_observed_information | 0 | OSP |
| route | gev_observed_information | 1 | OSP |
| route | gev_observed_information | 2 | OSP |
| route | gev_observed_information | 3 | OSP |
| route | gev_observed_information | 4 | OSP |
| route | gev_observed_information | 5 | OSP |
| route | gev_observed_information | 6 | OSP |
| route | gev_observed_information | 7 | OSP |
| route | gev_observed_information | 8 | OSP |
| route | gev_pdf | 0 | OXSP |
| route | gev_quantile | 0 | OXP |
| route | gev_r_largest_log_likelihood | 0 | OXP |
| route | gev_return_level | 0 | OXSP |
| route | gev_return_level_gradient | 0 | OSP |
| route | gev_return_level_gradient | 1 | OSP |
| route | gev_return_level_gradient | 2 | OSP |
| route | gev_return_level_interval | 0 | OP |
| route | gev_return_level_interval | 1 | OP |
| route | gev_return_level_variance | 0 | OP |
| route | gev_return_period | 0 | OP |
| route | gev_score | 0 | OSP |
| route | gev_score | 1 | OSP |
| route | gev_score | 2 | OSP |
| route | gev_sf | 0 | OXSP |
| route | gev_variance | 0 | OXSP |
| route | gpd_cdf | 0 | OXSP |
| route | gpd_fit_mle | 0 | OSP |
| route | gpd_fit_mle | 1 | OSP |
| route | gpd_fit_mle | 2 | OSP |
| route | gpd_fit_pwm | 0 | OSP |
| route | gpd_fit_pwm | 1 | OSP |
| route | gpd_fit_pwm | 2 | OSP |
| route | gpd_l_kurtosis | 0 | OP |
| route | gpd_l_moments | 0 | OSP |
| route | gpd_l_moments | 1 | OSP |
| route | gpd_l_moments | 2 | OSP |
| route | gpd_l_moments | 3 | OSP |
| route | gpd_ln_pdf | 0 | OXP |
| route | gpd_log_likelihood | 0 | OXP |
| route | gpd_mean | 0 | OXSP |
| route | gpd_mean_excess | 0 | OSP |
| route | gpd_observed_information | 0 | OSP |
| route | gpd_observed_information | 1 | OSP |
| route | gpd_observed_information | 2 | OSP |
| route | gpd_observed_information | 3 | OSP |
| route | gpd_pdf | 0 | OXSP |
| route | gpd_profile_log_likelihood | 0 | OSP |
| route | gpd_profile_log_likelihood | 1 | OSP |
| route | gpd_quantile | 0 | OXP |
| route | gpd_return_level | 0 | OXSP |
| route | gpd_return_level_gradient | 0 | OSP |
| route | gpd_return_level_gradient | 1 | OSP |
| route | gpd_return_level_gradient | 2 | OSP |
| route | gpd_return_level_interval | 0 | OP |
| route | gpd_return_level_interval | 1 | OP |
| route | gpd_return_level_variance | 0 | OP |
| route | gpd_return_period | 0 | OP |
| route | gpd_score | 0 | OSP |
| route | gpd_score | 1 | OSP |
| route | gpd_sf | 0 | OXSP |
| route | gpd_shape_profile_interval | 0 | OSP |
| route | gpd_shape_profile_interval | 1 | OSP |
| route | gpd_variance | 0 | OXSP |
| route | hill_estimator | 0 | OXP |
| route | intervals_extremal_index | 0 | OXP |
| route | mean_excess | 0 | OXSP |
| route | moment_estimator | 0 | OXP |
| route | pickands_estimator | 0 | OXP |
| route | point_process_log_likelihood | 0 | OXP |
| route | runs_cluster_count | 0 | OXP |
| route | runs_extremal_index | 0 | OXP |
| route | sample_l_moments | 0 | OXSP |
| route | sample_l_moments | 1 | OXSP |
| route | sample_l_moments | 2 | OXSP |
| route | sample_l_moments | 3 | OSP |

Recheck 2 (base 9f6e7ea2, after fix rows R2-1, R2-2, R2-3 and R2-4). No test in tests/sverif.rs had `#[ignore]` before or after this row, so no test had to be turned on. Closed: F2 (D6.1-D6.3, evidence in the table). Still open: F1 (B), see the D5 row and the R2-2 paragraph. D1.24 stays SKIPPED because no upstream source is authorized; it needs an owner decision. GEV/GPD MLE and profile second-solver S, D3.8 switch points and the D4.3/D4.8/D4.10/D4.12/D4.14 full fresh protocols also stay SKIPPED. The retry with `python3 -I` imported mpmath 1.3.0 and numpy 2.3.5, but mpmath does not supply these missing routes.
F4 (B), new in recheck 2: on the base, `bash tools/gate.sh` exited 101 in `cargo test`. `rule_generator_is_reproducible` failed at tests/sverif.rs:363. The header was the same (mpmath 1.3.0, numpy 2.3.5), but a fresh run of `tools/sverif/fresh_points.py --rules --stdout` gave other k, rule_value and other_value columns for gev_l_kurtosis caller shapes -1.5625, -1.625 and -1.6875 (for example, k 16 and mirror 0.29070377349853516 against committed k 64 and 0.2907032072544098). Two runs on the same box were identical. Cause: `gen_l_kurtosis.typed_formula` uses numpy float32 log/expm1, and numpy selects a CPU-specific code path for these. This is a defect in the test, not in the code. This row changes the test (tests only): the comparison with the committed file now uses only the mpmath columns 0-4, and the full run-to-run identity check stays. After this change, `cargo test --offline --test sverif` passes all 19 tests with 0 ignored. The committed k bounds were not changed. F4 stays open until the generator gets a mirror that is the same on every machine (follow-up R3-3).
SVERIF: B 2026-12-07 9f6e7ea2

Recheck 3 (base cffc4e92, after fix rows R3-1, R3-2 and R3-3). No test in tests/sverif.rs had `#[ignore]` before this row, so no test had to be turned on. `cargo test --offline --test sverif` returned 0: "23 passed; 0 failed; 0 ignored" in 4.85 s. The retry of the SKIPPED statements used the generators in tools/sverif/ and their mpmath routes; no new oracle digits were needed, because each closed statement is proved by a committed generated table that a passing test replays.

| Statement ID | Result | Evidence / limitation |
|---|---|---|
| D5.1, D5.2, D5.7, D5.9, D5.11, D5.12 | yes (recheck 3) | F1 binding part closed. `go/edge_parity_test.go` (TestInfiniteAndRangeEdgesMatchRustErrorKind, TestMleIterationLimitIsNoConvergence), `wasm/tests/edge_parity.mjs` and `python/tests/test_edge_parity.py` (test_infinity_and_range_match_rust_kind, test_mle_iteration_limit_is_no_convergence) check +inf, -inf, -1, 0, an infinite first data value and empty data against the Rust error-kind table, and the GEV/GPD MLE iteration-limit inputs return NoConvergence; `capi/tests/no_convergence.rs` does the same through C. These suites run in the gate. |
| D2.21, D4.14 | yes (recheck 3) | Fix R3-2: `edge_grid::mle_and_profile_second_solver_f32/f64` pass; `tools/sverif/edge_points.py` stops when O and the independent route S (own log-likelihood, numeric scores, bisection, secant and Illinois solvers at 45 digits) differ by more than the generated bound, for gev_fit_mle, gpd_fit_mle, gpd_profile_log_likelihood and gpd_shape_profile_interval. D4.14 profile-at-fit and interval endpoints are covered by these S rows; the "larger critical widens" property stays with the module test of spec/gpd_profile.yaml. |
| D3.23, D7.3 | yes (recheck 3) | D3.23: `iteration_limit_witness::public_iteration_limit_witnesses` plus the InvalidInput/NoValue checks of `all_public_positions_f32/f64` and `positional_nonfinite_and_typed_overflow` pass; NoConvergence is reached through every binding (row above). D7.3: `edge_grid::route_map_names_each_component` passes; each component of the 51 functions names its routes, S where it replaces X, and no skip counts as a route. |
| D3.8, D4.10, D4.12 | SKIPPED (recheck 3, partly closed) | `edge_grid::likelihood_and_gradient_switch_f32/f64` pass for the log-likelihood and return-level gradient at shape 0, +-2^-12, +-2^-24, +-2^-40 and the f32 subnormal shapes. Still open: no row puts the score/observed-information derivative series at abs(shape*z)=0.5 or the gradient h at abs(u)=0.5 on both sides of the switch (`SWITCH` in tools/sverif/edge_points.py has only the log-likelihood and gradient functions at near-zero shapes); gev_score, gpd_score and both observed_information functions have routes OP only, with no independent numeric derivative S. |
| D4.3, D4.8 | SKIPPED (recheck 3) | No test in tests/sverif/ or generator in tools/sverif/ integrates a density, compares derivative(cdf) with pdf and -derivative(sf), or checks MLE score near zero, PWM start likelihood, location/scale transformation and data permutation of a fresh fit. The module property tests exist but are not the fresh independent protocol. |
| D3.1, D3.2, D3.22 | SKIPPED (recheck 3) | Passing: NaN and both infinities in each scalar field and first/middle/last data entry for 51 functions, all nine covariance entries, and the shape/subnormal grid of the ten distribution functions. Open: no witness that several invalid inputs report the first in signature order (D3.1); the subnormal, MIN_POSITIVE and MAX values are not put in every scalar float position of the other 41 functions (D3.2); f32 overflow with a valid f64 result is not classified for each function (D3.22). |
| D1.24 | SKIPPED (recheck 3) | Unchanged: pinned upstream public-method documentation is not authorized (no network, no source reading); this needs an owner decision, not a tests-only row. |
| D7.7 | yes (recheck 3) | `bash tools/gate.sh` exited 0 and its last line was `GATE GREEN` (run with the default temporary and cache folders; the form with TMPDIR and XDG_CACHE_HOME set was not permitted in this session). After the document edits, `cargo test --offline --test sverif --test doc_examples` gave "23 passed" and "18 passed", 0 failed. Every skip stays visible in this report. |

F4 (B): closed in recheck 3. Fix R3-3 computes the f32 mirror of `tools/sverif/fresh_points.py --rules` with correctly rounded f32 log and expm1 (mpmath value rounded once); `rule_generator_is_reproducible` compares every column with the committed rows again and passes, as do `f32_caller_type_arithmetic_witness` and `f32_coefficient_rounded_once_witness`.
F1 (B): still open for D3.1, D3.2, D3.8, D3.22, D4.3, D4.8, D4.10, D4.12 (follow-ups R4-1 to R4-3) and D1.24 (owner decision). No ignored test belongs to F1: the missing evidence is missing tests, not failing ones. No check of this row showed wrong code.
SVERIF: B 2026-12-07 cffc4e92


Repair progress after recheck 3 (not a regrade): R4-1 now has independent numeric
score/Hessian and return-gradient switch derivatives, with S in the generated
component route map. R4-2 has support-normalizing density quadrature, cdf/sf
derivatives, partial-integral replay and fresh MLE property tests in both widths.
R4-3 pairwise nonfinite input tests exposed GPD PWM/MLE/profile validation of
threshold before invalid data; finite-data validation now precedes threshold in
signature order. `mw-test --full tests/sverif.rs tests/pwm_fit.rs tests/gpd_mle.rs
 tests/gpd_profile.rs tests/gev_mle.rs` exits 0, with SVERIF 27 passed, 0 ignored.
The protocol table contains 100 generated rows. Its O/S agreement is checked
before writing, and every returned component is replayed at runtime. Derivative
bounds use sums of absolute per-observation terms with 256 eps (allowance for
roughly a hundred arithmetic operations and cancellation across the derivative
formulas); gradient and density bounds retain 16 eps and generated condition scales.

D3.2 and D3.22 remain open for the exhaustive finite-extreme positional protocol;
D1.24 still lacks authorized pinned documentation. No new full-gate result is
claimed. `followups.md` names the remaining work and separates it from repairs.


## Independent recheck after the last fixes (2027-01-01)

Reviewed base: `99349b1f22eb6356da3ce316fe949cd0ad34608a`. This section supersedes
all earlier statement results, finding dispositions and grade lines. Earlier runs
remain historical evidence, including their failures; the word `repaired` was not
used as proof. No implementation, oracle, generated reference, tolerance or frozen
definition of done was changed by this recheck.

`python3 -I -c 'import mpmath'` succeeds (1.3.0), so the fallback interpreter is
unnecessary. Available numpy/scipy versions are 2.3.5/1.16.3. These are recorded as
the tools actually used, not the newer versions named by the original oracle.
The protocol regeneration below uses package value calls only; no upstream source
or external documentation was read. All numerical regeneration was in memory.

### Current statement table

This table revisits every statement previously marked SKIPPED or no. A partial
result is still open and never counts as a pass for the whole statement.

| Statement ID | Current result | Rechecked evidence and remaining limit |
|---|---|---|
| D1.24 | LIMIT (B) | Only repository inputs and `PROVENANCE.md` were available. No permitted pinned public-method documentation exists among the supplied sources. Root declarations cannot establish an exhaustive upstream inventory. The source/provenance and offline restrictions prevent closing this limit here. No external source was fetched. |
| D1.25 | yes | `tests/doc_examples.rs::scope_ledger_separates_implemented_additions_from_exclusions` passes against the current expansion ledger; obsolete PLAN exclusions are not mistaken for unimplemented specs. |
| D2.7 | yes | `f3_l_kurtosis_f32` and `f3_l_kurtosis_f64` both run, with no ignore, and meet the unchanged generated bounds. F3 remains closed. |
| D2.21 | yes for the generated finite grid | `edge_grid::quantile_integral_and_second_solver_os_f32/f64` and `edge_grid::mle_and_profile_second_solver_f32/f64` pass. The independent O/S generators are re-evaluated in memory as described below. This is finite-grid agreement, not a global bound. |
| D3.1 | partial (B) | `all_public_positions_f32/f64` pass for the 51 functions: individual nonfinite scalar/data positions, scalar pairs and data/scalar precedence. `edge_grid::covariance_and_integer_controls_f32/f64` pass for individual covariance and control errors. Inspection of `call`, `positional_replay` and `error_order` shows that covariance and interval critical values are supplied as valid constants rather than included in the pair cross-product. Complete covariance/critical and integer-control precedence is not certified. |
| D3.2, D3.22 | partial (B) | `edge_grid::switch_and_subnormal_grid_f32/f64` and `positional_nonfinite_and_typed_overflow` pass. These cover the ten distribution functions' selected subnormal grids and a typed density overflow, not signed zero, negative, subnormal, MIN_POSITIVE and MAX values in every float/data/covariance position of the other 41 functions. Per-function f32-overflow/finite-f64 classification remains absent. |
| D3.8 | yes for the generated switch grid | `protocol::independent_derivatives_and_density_f32/f64` pass. In-memory 80-digit regeneration reproduces all 100 protocol rows exactly, checking O against independently differentiated S. The score/Hessian points include the adjacent typed shapes around both signs of 0.5 with an observation at z=1; return-gradient points straddle both signs of abs(u)=0.5. |
| D3.23 | yes | `iteration_limit_witness::public_iteration_limit_witnesses`, `positional_nonfinite_and_typed_overflow`, the all-public-position tests and C `mle_iteration_limit_is_no_convergence_through_c` pass. Actual public MLE calls reach NoConvergence; this is not inferred from a private solver or status mapping. |
| D4.3 | yes for the finite parameter protocol | Independent protocol regeneration checks full-support density normalization and opposing cdf/sf derivatives to 45 decimal digits at shapes -1/4, 0, 1/4; Rust replays density and partial-integral probabilities in both widths. Selected GPD/property tests also pass. Quadrature agreement and crate replay are distinct checks. |
| D4.8 | partial (B) | `protocol::fresh_mle_protocol_f32/f64` pass for six samples per width, including support, positive scale, score, PWM comparison, reversal and affine fits. However `tests/sverif/protocol.rs::fits` uses `32 sqrt(eps)` for score and likelihood, and `transformed_fit` uses it times `1+abs(expected)` for fit components. The DOD requires independently propagated C9 property bounds; the half-significand rationale is not that propagation. Fitted scores are evaluated by the crate, not fresh independent differentiation at those fitted parameters. Independent fitted-parameter replay passes separately but does not close these property-protocol gaps. |
| D4.10 | yes for independent derivative components | Protocol tests and 100-row regeneration pass for scores and all information components; independent numeric differentiation checks component order and mixed partials. The fitted-score part remains with the D4.8 gap, not a claim of independent fitted-score validation. |
| D4.12 | yes for tested gradients/covariances | Protocol tests pass against independent derivatives; `tests/rl_delta.rs` and `tests/return_period.rs` pass the original gradient, covariance and interval replay/properties. The switch derivatives meet the generated bounds without modification. |
| D4.14 | yes for tested samples | `edge_grid::mle_and_profile_second_solver_f32/f64` and `tests/gpd_profile.rs` pass. The independent second solver supplies profile maxima/crossings; the module tests retain interval-containing-fit and larger-critical properties. |
| D5.1, D5.2 | yes for the reported C repair | From `capi/`, focused `tests/replay.rs`, `tests/replay_extended.rs` and `tests/no_convergence.rs` pass: 2, 7 and 1 tests. They replay original and extended values/errors in both widths, compare Rust errors and preserve output sentinels on failure; NoConvergence is exercised through C. Boundary-only panic handling remains inspected rather than deliberately triggered, as in the frozen DOD. |
| D5.7 | yes for the reported Go repair | Direct focused Go tests `TestEdgeArgumentsMatchRustErrorKind`, `TestInfiniteAndRangeEdgesMatchRustErrorKind`, `TestMleIterationLimitIsNoConvergence` pass, including both widths. |
| D5.9 | mapping and existing cgo scope rechecked | The three existing cgo parity/error/isolation tests are rerun with `ricemath_capi`. Their 31-function surface is the declared subset, not an assertion of extended bindings. The 1/2/3 conversion remains in `go/cgo/extremecgo.go::fail`; C's iteration-limit witness proves status 3. No new cgo-specific iteration-limit witness is claimed. |
| D5.11 | yes for the reported ctypes edge repair | The 83 existing cases of `python/tests/test_edge_parity.py` were called directly without a pytest runner: 1 table check, 40 NaN cases, 40 range cases, 2 iteration-limit cases. All pass against the freshly built C shared library. Optional boundary-detail behavior retains its historical inspected/tested scope. |
| D5.12 | reported edge gap closed; global binding certification limited | Freshly built wasm: `node wasm/tests/edge_parity.mjs target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm` exits 0: 126 invalid-input calls and 392 range calls, plus public iteration-limit assertions. C, Go and ctypes checks above also pass. These are the previous edge repair's cases, not an exhaustive all-binding finite-extreme protocol; D3.2/D3.22 remain open. Missing/deferred surfaces retain the baseline rule. |
| D6.1, D6.2 | core repair passes; full statement partial (B) | `tests/doc_examples.rs` and all 161 current Rust doctests pass. The example map/check covers 83 original core items. Its binding columns explicitly contain `-` for many functions (for example gev_fit_mle and gev_score), and do not establish an example for every binding public item. A core checklist and a few compiling binding examples do not certify the frozen DOD's per-item Rust/binding scope. No full binding-item documentation/example checklist was demonstrated. |
| D6.3 | yes for the original core coefficient/caller-type rule | Documentation checks, `f32_caller_type_arithmetic_witness`, `f32_coefficient_rounded_once_witness` and `rule_generator_is_reproducible` pass. The latter actually runs with the installed numeric packages; it is not the unavailable-generator fallback. |
| D7.2 | F3 regression closed; D4.8 property bound gap remains | Both F3 tests pass at their original fixture bounds. No bound or generated value changed. Do not generalize this to all property tolerances: D4.8's `32 sqrt(eps)` has not been justified by the frozen bound protocol. |
| D7.3 | yes for the component route-map repair | `edge_grid::route_map_names_each_component` passes, requiring S for every score, information, gradient, MLE/profile component where supplied, and matching every returned component of the 51-function fresh grid. This route map does not turn unavailable upstream documentation into an independent route. |
| D7.7 | NOT RUN; factory verification pending | The session explicitly prohibits `tools/gate.sh` and any whole-gate equivalent. Focused successes below do not establish exit 0 or GATE GREEN on this head. Earlier green gates are historical only. |

### Finding dispositions

- F1 (B), open: D3.1 covariance/critical/control precedence; D3.2/D3.22 exhaustive finite-extreme positions and representability; D4.8 independent fitted-score/property-bound protocol. The upstream-method inventory D1.24 is a separate named source limit and retains B. Switch derivatives (D3.8), density protocol (D4.3), independent derivative components (D4.10/D4.12), and the reported second-solver/binding-edge repairs pass their actual checks. Missing evidence is not an observed numerical implementation failure.
- F2 (B), core repair confirmed; open for the full D6.1/D6.2 binding-item scope. The scope ledger and original core documentation/example tests pass. The current map explicitly leaves binding examples uncovered; no blanket all-item closure is justified.
- F3 (formerly D), closed: both unignored L-kurtosis witnesses pass their unchanged generated bounds in `tests/sverif.rs`. The prior failing diagnostic is historical and was not rerun as an ignored-test command, because these tests are now active.
- F4 (formerly B), closed: `rule_generator_is_reproducible` executes the generator twice and compares all committed columns when the version header matches. An additional direct run of `python3 -I tools/sverif/fresh_points.py --rules --stdout`, captured in memory and compared with `Path(...).read_bytes()`, confirms strict byte identity including the header and every column. Both arithmetic-rule witnesses also pass.
- Full-gate verification D7.7 remains pending with the factory, not a new claim of a green gate or an observed gate failure.

The lowest grade among the open findings/limits is B (F1, F2 and D1.24). No open
accuracy failure of grade D was observed by these focused checks. A is therefore
not supported. The follow-up file contains only the remaining evidence gaps and
the source limit, not rows for repairs already demonstrated.

### Focused execution record

All commands used offline dependencies and at most two build workers. No full
gate, coverage run, external fetch, publishing command or implementation repair
was performed. Test runtimes are measured suite times, not build times.

- `nice -n 10 mw-test --full tests/sverif.rs tests/doc_examples.rs tests/gpd_profile.rs tests/likelihood_info.rs tests/rl_delta.rs tests/return_period.rs tests/gpd.rs tests/properties.rs`: exit 0; SVERIF 27 passed, 0 failed, 0 ignored in 5.27 s. Every selected suite passed. No per-test timing was measured, so this does not claim the historical under-5-second-per-test target.
- From `capi/`, `nice -n 10 mw-test --full tests/replay.rs tests/replay_extended.rs tests/no_convergence.rs`: exit 0; 10 tests total, 0 failed, 0 ignored (suite times 5.94 s, 2.70 s, 0.07 s).
- `nice -n 10 cargo test --offline --locked -j 2 --doc -p ricemath-extreme`: exit 0; 161 passed, 0 failed, 0 ignored, completed in 2.71 s including merged doctest compilation.
- From `go/`, `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOMAXPROCS=2 go test -p 2 -count=1 -run 'Test(EdgeArgumentsMatchRustErrorKind|InfiniteAndRangeEdgesMatchRustErrorKind|MleIterationLimitIsNoConvergence)$' -v .`: exit 0; 3 passed, 0.056 s. `mw-test` dispatches these paths to Cargo here, so the Go runner was invoked directly.
- From `go/`, `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOMAXPROCS=2 CGO_ENABLED=1 go test -p 2 -tags ricemath_capi -count=1 -run 'Test(CgoAgreesWithPureGoOnFixtureRows|InvalidInputKeepsTypeAndName|EightGoroutinesGetTheirOwnResults)$' -v ./cgo`: exit 0; 3 tests passed in 1.259 s; 13,639 fixture rows compared, 11,131 with equal bits. This does not assert exact-bit identity for all Go computations.
- After the report edits, `nice -n 10 mw-test --full tests/sverif.rs tests/doc_examples.rs`: exit 0; 27 SVERIF and 22 documentation tests passed, no failures or ignores (13.42 s and 0.01 s respectively while independent regeneration also ran). `python3 -I tools/check_basics.py` exits 0 (`basics: ok`); `git diff --check` is clean.
- Fresh wasm build: `nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-extreme-wasm --target wasm32-unknown-unknown`: exit 0. The Node command in D5.12 then exits 0. Its first attempt against the unbuilt `target/wasm/` copy failed with ENOENT; the successful attempt uses the actual fresh build output.
- Fresh C library build: `nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-extreme-capi`: exit 0. ctypes direct cases above all pass. Go cgo uses this same build's static library.
- `python3 -I tools/check_fixtures.py`: exit 0, 6 files match MANIFEST. `python3 -I tools/bibliography.py --check`: exit 0, 53 current public functions. The frozen original SVERIF numerical inventory remains 51; no claim of a new all-function audit is made for later additions.

Protocol regeneration is reproducible without writing a generated table:

```python
import runpy
from pathlib import Path
p = runpy.run_path('tools/sverif/protocol_points.py', run_name='recheck')
with p['mp'].workdps(80):
    actual = []
    for dtype in (p['np'].float64, p['np'].float32):
        actual += p['derivatives'](dtype) + p['density'](dtype)
assert actual == Path('tests/sverif/generated/protocol_points.tsv').read_text().splitlines()[2:]
```

Result: 100 rows byte-identical; full-support normalization, derivative agreement
and O/S assertions passed. This executes only repository oracle definitions and
permitted package value calls; it never calls the crate. Runtime Rust replay
separately compares the crate to these generated values.

The O/S edge-table retry uses the same non-writing pattern, including the
independent quantile-integral/sample routes and the independent profile/fit solver:

```python
p = runpy.run_path('tools/sverif/edge_points.py', run_name='recheck')
expected = Path('tests/sverif/generated/edge_points.tsv').read_text().splitlines()[2:]
for dtype in (p['np'].float64, p['np'].float32):
    for name in ('os_rows', 'second_rows'):
        actual = p[name](dtype)
        functions = {s.split('\t')[2] for s in actual}
        wanted = [s for s in expected if s.split('\t')[0] == dtype.__name__
                  and s.split('\t')[1] == 'os' and s.split('\t')[2] in functions]
        assert actual == wanted
```

Result: all four batches match their committed rows byte-for-byte: 37
integral/sample O/S rows and 12 second-solver rows per width, 98 rows total.
The f64 batches took 24.56 s and 166.31 s; f32 took 19.69 s and 140.85 s.
These are standalone oracle regeneration times, not new-test runtimes. Both
widths' generated replay tests pass separately. An initial comparison harness
attempt used a nonexistent `OS` lookup; it was corrected to derive the function
set from each generated batch before the successful four-batch run.

SVERIF: B 2027-01-01 99349b1f22eb6356da3ce316fe949cd0ad34608a
