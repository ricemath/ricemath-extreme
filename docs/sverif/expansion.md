# Expansion plan after release 0.1 (ricemath-extreme, shelf row STAT-5)

This is a plan. It writes no code. Inputs: PLAN.md (scope and "Not in 0.1" list), spec/, the `pub use`
lines of src/lib.rs, PROVENANCE.md. SKIPPED: download of upstream sources (no network used; the
repository and PROVENANCE.md were the only inputs). No upstream code was read. No reference value is
typed here: every value comes from tools/oracle when a row starts.

Terms. Oracle route: O (mpmath closed form), X (scipy 1.18.1, BSD-3-Clause, values only), P (properties),
as in the spec files. Size: rows of size m, for the Rust function with spec, oracle and fixtures. Each
done-bar binding (C, wasm, Go, ctypes, pyo3) adds about 1 row per candidate group, not per function.
Licence: "own" means the formula is the textbook definition (Coles 2001; Hosking 1985, 1987, 1990, as
published); the crate licence applies.

## Implemented additions

This ledger supersedes the historical release-0.1 exclusions for the implemented subset below.
The original release plan remains a historical record. There are 51 public numeric functions;
27 are re-exported at the root and the additions are available through their public modules.

| Implemented spec | Addition and remaining boundary |
|---|---|
| `spec/extremal_index.yaml` | Runs cluster count and runs/intervals extremal indices; no declustered output series. |
| `spec/gpd_profile.yaml` | GPD profile likelihood and shape interval with known threshold; no GEV profile interval. |
| `spec/l_kurtosis.yaml` | GEV/GPD population L-kurtosis; F3 accuracy work remains separately tracked. |
| `spec/likelihood_info.yaml` | GEV/GPD score and observed information in parameter coordinates. |
| `spec/return_level_delta.yaml` | GEV/GPD return-level gradients, variances and normal intervals. |
| `spec/return_period.yaml` | Inverse return periods in blocks or observations. |
| `spec/rlargest_pp.yaml` | GEV r-largest and point-process log likelihoods; no corresponding fitting API. |
| `spec/tail_index.yaml` | Hill, moment and Pickands tail-index estimators. |

## Remaining exclusions

Covariates and non-stationary models, GEV profile intervals, declustering output, separate
Gumbel/reversed-Weibull functions, random variate generation, unit-typed quantities and
calculator pages remain outside the implemented numeric API. Unit documentation does not add
unit types. Existing C, wasm, Go, ctypes, Perl, MATLAB and Excel surfaces supersede the old
blanket exclusion of other languages; absent pyo3 remains deferred. The platform matrix is not
an exhaustive portability proof. The candidates below are proposals, not implemented functions.

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `gev_params_from_l_moments(l1, l2, t3) -> Result<Params<T>, Error>` | Users who hold published L-moments, not data (Hosking papers; scipy `lmoment` users) | Hosking 1985-1990, as published; own | O, P | 1 | reuse of the `solve` module |
| 2 | Convenience | `gpd_params_from_l_moments(l1, l2, threshold) -> Result<Params<T>, Error>` | Same, for peaks over threshold (Hosking) | Hosking, as published; own | O, P | 1 | none |
| 3 | Convenience | `gev_return_levels(periods: &[T], loc, scale, shape, out: &mut [T])` | A return level table for many periods (frequent use in design tables) | own | P | 1 | none |
| 4 | Convenience | `gpd_return_levels(periods: &[T], rate, threshold, scale, shape, out)` | Same, for the GPD | own | P | 1 | with 3 |
| 5 | Convenience | `gpd_return_level_years(years, per_year, rate, threshold, scale, shape)` | Engineers state periods in years, not observations (Coles, section on return levels) | Coles, as published; own | O, P | 1 | none |
| 6 | Convenience | `gev_cdf_slice`, `gev_quantile_slice` (batch forms of the five GEV functions, `out` slice) | Fit plots and Monte Carlo checks (scipy takes arrays) | own; scipy BSD-3-Clause for X | P | 1 | none |
| 7 | Convenience | `shape_from_scipy_c(c) -> T` and `to_scipy_c(xi)` | Users move between scipy (`c = -xi` for genextreme) and Coles; the sign mistake is common | PLAN.md decision 1; own | P | 1 (tiny; merge into 1) | none |
| 8 | Sibling | `gumbel_pdf`, `gumbel_cdf`, `gumbel_sf`, `gumbel_quantile` | Gumbel is a common model; PLAN.md says it is the shape-0 case (not in 0.1: "separate functions"). The reason holds for correctness, but not for ease of use | Coles; own | O, P, X (`scipy.stats.gumbel_r`, BSD-3-Clause) | 1 | none |
| 9 | Sibling | `weibull_max_*` (reversed Weibull, shape < 0 case) | Bounded-tail users; same PLAN.md reason; it holds less, as the GEV with shape < 0 already runs | Coles; own | O, P | 1 | owner decision on names |
| 10 | Sibling | GEV with covariates: `gev_log_likelihood_linear(data, covariates, ...)` and fit | Non-stationary trends (PLAN.md: not in 0.1 because the Newton maximizer was private and small). Still true: needs a larger maximizer | Coles, as published; own | O, P | 4 | a bigger optimizer; research on identifiability |
| 11 | Sibling | `decluster_runs(data, threshold, run_length, out)` | Peaks over threshold needs independent exceedances (PLAN.md: later). The extremal-index spec exists already; declustering is the next step | Coles, as published; own | P | 2 | an `out` index slice design; test data from oracle |
| 12 | Sibling | `gev_fit_mle_with_ci` using profile likelihood | Confidence intervals (PLAN.md: not in 0.1). Specs gpd_profile and return_level_delta exist; the GEV profile does not | Coles; own | O, P | 3 | the Newton module with fixed parameters |
| 13 | Adjacent | `plotting_positions(sorted, a, out)` and `empirical_return_period` | Return level plots compare data with the fit (Coles, diagnostics chapter). Owner crate: this one | Coles; own | O, P | 1 | none |
| 14 | Adjacent | `gpd_anderson_darling(data, scale, shape)` goodness of fit | Check of a threshold choice (textbook topic) | papers; licence check of the paper formula needed | O, P | 2 | research: pick the paper and read it |
| 15 | Adjacent | `block_maxima(data, block, out)` | Users start from raw series, not maxima (frequent use) | own | P | 1 | none |
| 16 | Adjacent | Joint and multivariate extremes (copulas, max-stable) | Spatial flood work | research; not read | none | 8+ | another crate (catalog dependence and multivariate shelf); not this one |
| 17 | Adjacent | Random GEV and GPD variates | Simulation (PLAN.md: crate `ricemath-sampling`, STAT-3) | own | P | 1 in STAT-3 | owner: stays in STAT-3, only a link here |
| 18 | Adjacent | Rainfall intensity data tables (IDF) | Civil engineering | data with its own source terms: needs an owner check | none | not sized | owner check; likely out of scope |

Rows 3 and 4 are one row; 1 and 2 are one row; 7 is merged into row 1. So the work counts 12 rows of
size m for the Rust functions and, per done bar, about 4 binding rows (C and wasm; Go and ctypes; pyo3;
docs and gate) once all chosen functions exist.

## Draft specs (status: proposed)

docs/sverif/proposed/gev_params_from_l_moments.yaml (1, 2), return_level_batch.yaml (3, 4),
gpd_return_level_years.yaml (5), gumbel.yaml (8), plotting_positions.yaml (13).

## Ranked list (best ratio of use to size first)

1. `gpd_return_level_years` (candidate 5), proposed/gpd_return_level_years.yaml. Decide: name, and whether
   `per_year` may be a rate below 1.
2. `gev_return_levels` and `gpd_return_levels` (3, 4), proposed/return_level_batch.yaml. Decide: output on
   an error (partial or untouched), and if the C and wasm done bars take slices.
3. `plotting_positions` (13), proposed/plotting_positions.yaml. Decide: which `a` values get a name.
4. `gev_params_from_l_moments` and `gpd_params_from_l_moments` (1, 2), proposed/gev_params_from_l_moments.yaml.
   Decide: share the solver of the PWM fit, and the error for a `t3` outside the family.
5. Gumbel functions (8), proposed/gumbel.yaml. Decide: thin wrappers or own code; names beside the GEV set.
6. `block_maxima` (15), no draft. Decide: a block rule for a series with missing values.
7. Declustering (11), no draft. Decide: runs rule only, or also the intervals rule.
8. Reversed Weibull (9), no draft. Decide: do users need names, when the GEV shape < 0 exists.
9. Anderson-Darling (14), no draft. Decide: which paper, then a read of it.
10. Profile likelihood GEV (12), no draft. Decide: after the optimizer decision of 10.
11. Covariates (10), no draft. Decide: a bigger optimizer inside this crate or another crate.
12. Variates (17), STAT-3. Decide: only a cross-link.
13. Multivariate (16) and IDF data (18). Decide: owner check of scope and data terms; not before the others.

## Decisions before work starts (owner)

- The eight implemented additions above need no new implementation decision; proposed candidates still do.
- Naming of batch functions (`_levels`, `_slice`) and whether the `out` slice style fits all bindings.
- One crate for all of 1 to 15, or a split of the covariate and decluster work.
