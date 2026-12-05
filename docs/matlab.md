# MATLAB and Octave

## Status

The `ricemath.extreme` functions are not published (no File Exchange or Octave Forge release). They call the Rust C library through one MEX gateway.
Packages require Octave 8 or newer and contain a prebuilt MEX binary for the target operating system, architecture and Octave ABI.

## Build with Octave

From the repository root, with Rust, a C compiler, Octave and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-extreme-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_extreme_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_extreme_mex.mex
```

In Octave, from the same directory:

```matlab
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
run('matlab/examples/example.m');
```

Build and install outside the checkout. The builder stages wrappers, the static-linked MEX, an INDEX from `tools/matlab/gen_mex.py --list`, and both
licences; staging is cleaned on failure.

```matlab
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd, 'target/matlab/ricemath_extreme_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-extreme');
ricemath.extreme.gev_cdf(0, 0, 1, 0)
pkg('unload', 'ricemath-extreme');
pkg('uninstall', '-local', 'ricemath-extreme');
```

Tests isolate the package prefix and list files in a disposable Octave process. Normal local installation uses the user's package directory. The
builder checks the version against `Cargo.toml`.

## Build with MATLAB

After building the static library above, run from the repository root with a configured C compiler:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_extreme_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_extreme_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
run('matlab/examples/example.m');
```

This MATLAB command targets Linux; adapt library names and system libraries for other platforms. The gate has no MATLAB licence: the build and
`checkcode` are owner steps (D54). Build a separate MEX binary for MATLAB; Octave archives are for Octave.

## API

Call `r = ricemath.extreme.<name>(...)` or `[r, err] = ricemath.extreme.<name>(...)`. One output raises `ricemath:extreme:<kind_name>` for a C error.
Two outputs return `r = []` on a C error and an error struct; success returns `err = []`. Argument shape, type and count errors can still throw in
either form. Identifiers use `invalid_input`, `no_value`, `no_convergence`, `null_pointer`, `panic` or `unknown_error`. `err` contains `status`,
`kind_name`, `message`, `field`, `reason`, and `position` when present (zero-based **C** argument position, counting sample lengths). Optional
`expected`, `found`, `index`, `expected_value` and `found_value` appear only when set by the C detail. See [the C API](c-api.md) for status encoding
and field meanings.

Numeric arguments are real, full arrays, cast to `double` unless any input is `single`; then all inputs and results use `single` through the `_f32`
export. Integer and logical inputs are converted; counts must be whole values representable as `size_t`. Elementwise calls expand scalars; nonscalar
inputs must have identical shapes. Sample calls take row or column `data` vectors and scalar parameters; lengths are inferred. Covariance inputs are
nine-element row-order vectors: `reshape(C.', 1, 9)` flattens a matrix. Their order is `loc, scale, shape` for GEV and `rate, scale, shape` for GPD.
Buffer outputs (scores, information, intervals) are column vectors; gradients are structs.

Shape is Coles' `xi`: positive means a heavy upper tail. scipy uses `c = -xi` for `genextreme`, `c = xi` for `genpareto`. Locations, scales,
thresholds and levels share data units; shape, rate and probability are dimensionless. GEV periods count blocks; GPD periods count observations.
Scales must be positive; numeric inputs must be finite. PWM, sample L-moments and tail estimators require ascending data; runs and intervals
estimators require time order. Other sample calls accept any order. GPD fitted `loc` is the threshold. See [the guides](guide/index.md) for
assumptions and interpretation.

Every numerical table row names the double C export; its single counterpart appends `_f32`. Output pointers, C detail pointers and sample lengths are
implicit in MATLAB. `Params` means a scalar struct with `loc`, `scale`, `shape`; `LMoments` means a scalar struct with `l1`, `l2`, `l3`, `t3` (each
field may be an array for elementwise calls).

| C export (double) | MATLAB call | Arguments in order | Result / fields |
|---|---|---|---|
| `rm_extreme_gev_cdf` | `ricemath.extreme.gev_cdf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_fit_mle` | `ricemath.extreme.gev_fit_mle(data)` | data | Params: loc, scale, shape |
| `rm_extreme_gev_fit_pwm` | `ricemath.extreme.gev_fit_pwm(data)` | data | Params: loc, scale, shape |
| `rm_extreme_gev_l_kurtosis` | `ricemath.extreme.gev_l_kurtosis(shape)` | shape | scalar / elementwise array |
| `rm_extreme_gev_l_moments` | `ricemath.extreme.gev_l_moments(loc, scale, shape)` | loc, scale, shape | LMoments: l1, l2, l3, t3 |
| `rm_extreme_gev_ln_pdf` | `ricemath.extreme.gev_ln_pdf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_log_likelihood` | `ricemath.extreme.gev_log_likelihood(data, loc, scale, shape)` | data, loc, scale, shape | scalar |
| `rm_extreme_gev_mean` | `ricemath.extreme.gev_mean(loc, scale, shape)` | loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_observed_information` | `ricemath.extreme.gev_observed_information(data, loc, scale, shape)` | data, loc, scale, shape | 9-element column, matrix in row order |
| `rm_extreme_gev_pdf` | `ricemath.extreme.gev_pdf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_quantile` | `ricemath.extreme.gev_quantile(p, loc, scale, shape)` | p, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_r_largest_log_likelihood` | `ricemath.extreme.gev_r_largest_log_likelihood(data, r, loc, scale, shape)` | data, r, loc, scale, shape | scalar |
| `rm_extreme_gev_return_level` | `ricemath.extreme.gev_return_level(period, loc, scale, shape)` | period, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_return_level_gradient` | `ricemath.extreme.gev_return_level_gradient(period, loc, scale, shape)` | period, loc, scale, shape | struct: loc, scale, shape |
| `rm_extreme_gev_return_level_interval` | `ricemath.extreme.gev_return_level_interval(period, loc, scale, shape, cov, z)` | period, loc, scale, shape, cov, z | column: lower, upper |
| `rm_extreme_gev_return_level_variance` | `ricemath.extreme.gev_return_level_variance(period, loc, scale, shape, cov)` | period, loc, scale, shape, cov | scalar |
| `rm_extreme_gev_return_period` | `ricemath.extreme.gev_return_period(level, loc, scale, shape)` | level, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_score` | `ricemath.extreme.gev_score(data, loc, scale, shape)` | data, loc, scale, shape | column: loc, scale, shape |
| `rm_extreme_gev_sf` | `ricemath.extreme.gev_sf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_variance` | `ricemath.extreme.gev_variance(loc, scale, shape)` | loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_cdf` | `ricemath.extreme.gpd_cdf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_fit_mle` | `ricemath.extreme.gpd_fit_mle(data, threshold)` | data, threshold | Params: loc, scale, shape |
| `rm_extreme_gpd_fit_pwm` | `ricemath.extreme.gpd_fit_pwm(data, threshold)` | data, threshold | Params: loc, scale, shape |
| `rm_extreme_gpd_l_kurtosis` | `ricemath.extreme.gpd_l_kurtosis(shape)` | shape | scalar / elementwise array |
| `rm_extreme_gpd_l_moments` | `ricemath.extreme.gpd_l_moments(loc, scale, shape)` | loc, scale, shape | LMoments: l1, l2, l3, t3 |
| `rm_extreme_gpd_ln_pdf` | `ricemath.extreme.gpd_ln_pdf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_log_likelihood` | `ricemath.extreme.gpd_log_likelihood(data, threshold, scale, shape)` | data, threshold, scale, shape | scalar |
| `rm_extreme_gpd_mean` | `ricemath.extreme.gpd_mean(loc, scale, shape)` | loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_mean_excess` | `ricemath.extreme.gpd_mean_excess(level, threshold, scale, shape)` | level, threshold, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_observed_information` | `ricemath.extreme.gpd_observed_information(data, threshold, scale, shape)` | data, threshold, scale, shape | 4-element column, matrix in row order |
| `rm_extreme_gpd_pdf` | `ricemath.extreme.gpd_pdf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_profile_log_likelihood` | `ricemath.extreme.gpd_profile_log_likelihood(data, threshold, shape)` | data, threshold, shape | column: scale, log_likelihood |
| `rm_extreme_gpd_quantile` | `ricemath.extreme.gpd_quantile(p, loc, scale, shape)` | p, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_return_level` | `ricemath.extreme.gpd_return_level(period, rate, threshold, scale, shape)` | period, rate, threshold, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_return_level_gradient` | `ricemath.extreme.gpd_return_level_gradient(period, rate, threshold, scale, shape)` | period, rate, threshold, scale, shape | struct: rate, scale, shape |
| `rm_extreme_gpd_return_level_interval` | `ricemath.extreme.gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)` | period, rate, threshold, scale, shape, cov, z | column: lower, upper |
| `rm_extreme_gpd_return_level_variance` | `ricemath.extreme.gpd_return_level_variance(period, rate, threshold, scale, shape, cov)` | period, rate, threshold, scale, shape, cov | scalar |
| `rm_extreme_gpd_return_period` | `ricemath.extreme.gpd_return_period(level, rate, threshold, scale, shape)` | level, rate, threshold, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_score` | `ricemath.extreme.gpd_score(data, threshold, scale, shape)` | data, threshold, scale, shape | column: scale, shape |
| `rm_extreme_gpd_sf` | `ricemath.extreme.gpd_sf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_shape_profile_interval` | `ricemath.extreme.gpd_shape_profile_interval(data, threshold, critical)` | data, threshold, critical | column: lower, upper |
| `rm_extreme_gpd_variance` | `ricemath.extreme.gpd_variance(loc, scale, shape)` | loc, scale, shape | scalar / elementwise array |
| `rm_extreme_hill_estimator` | `ricemath.extreme.hill_estimator(data, k)` | data, k | scalar |
| `rm_extreme_intervals_extremal_index` | `ricemath.extreme.intervals_extremal_index(data, threshold)` | data, threshold | scalar |
| `rm_extreme_mean_excess` | `ricemath.extreme.mean_excess(data, threshold)` | data, threshold | scalar |
| `rm_extreme_moment_estimator` | `ricemath.extreme.moment_estimator(data, k)` | data, k | scalar |
| `rm_extreme_pickands_estimator` | `ricemath.extreme.pickands_estimator(data, k)` | data, k | scalar |
| `rm_extreme_point_process_log_likelihood` | `ricemath.extreme.point_process_log_likelihood(data, threshold, blocks, loc, scale, shape)` | data, threshold, blocks, loc, scale, shape | scalar |
| `rm_extreme_runs_cluster_count` | `ricemath.extreme.runs_cluster_count(data, threshold, run)` | data, threshold, run | scalar count in selected precision |
| `rm_extreme_runs_extremal_index` | `ricemath.extreme.runs_extremal_index(data, threshold, run)` | data, threshold, run | scalar |
| `rm_extreme_sample_l_moments` | `ricemath.extreme.sample_l_moments(data)` | data | LMoments: l1, l2, l3, t3 |
| `rm_extreme_version` | `ricemath.extreme.version()` | none | char row vector |

Scores and observed information use `loc, scale, shape` order for GEV and `scale, shape` for GPD. Return-level intervals are lower and upper levels;
the shape-profile interval contains lower and upper shapes. `gev_r_largest_log_likelihood` takes flattened blocks of `r` values.
`point_process_log_likelihood` also takes the observation `exposure`.

## Bits

The gateway calls C exports without statistical formulas and retains Rust result bits; transcendentals use `libm`. Single conversion rounds before
computation. Fixture replay checks raw bits, status codes, details and messages against native Rust in both precisions; this validates fixture
coverage, not an exhaustive bound over the input domain.

## Lint and tests

From the repository root:

```sh
python3 -I tools/matlab/gen_mex.py --check
mh_style matlab
mh_lint matlab
mh_metric --ci matlab
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-extreme-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_EXTREME_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
nice -n 10 tools/gate.sh
```

Build the MEX first. `run_tests` discovers every `matlab/tests/test_*.m` and runs its `%!test` blocks. `test_docs.m` checks example source, output
(with line diagnostics), and API coverage. `test_pkg.m` builds, installs, loads and calls installed code, then uninstalls and cleans up. Each
documentation/package test must finish within one minute. The gate checks generation against the C header, MISS_HIT, gateway C lint (GCC, clang-tidy,
cppcheck), MEX compilation and fixture replay; success ends with `GATE GREEN`. Never edit generated wrappers. Lint exceptions use `%| pragma
Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

## Example

The checked script is [matlab/examples/example.m](../matlab/examples/example.m).

```matlab
% EXAMPLE Compute typical extreme-value statistics and inspect an error.
%   Copyright (c) 2026 Kevin J. Rice
level = ricemath.extreme.gev_return_level(100, 10, 2, 0.1);
fprintf('gev_return_level: %.12g\n', level);
probability = ricemath.extreme.gev_cdf(level, 10, 2, 0.1);
fprintf('gev_cdf: %.12g\n', probability);
moments = ricemath.extreme.gpd_l_moments(0, 2, 0.1);
fprintf('gpd_l_moments: %.12g %.12g %.12g %.12g\n', ...
        moments.l1, moments.l2, moments.l3, moments.t3);
excess = ricemath.extreme.mean_excess([1, 2, 4, 6], 2);
fprintf('mean_excess: %.12g\n', excess);
mean_value = ricemath.extreme.gpd_mean(single(0), 2, 0.1);
fprintf('gpd_mean (single): %.12g\n', mean_value);
[value, err] = ricemath.extreme.gev_cdf(0, 0, -1, 0);
fprintf('error: %.12g %s %s: %s\n', err.status, err.kind_name, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
gev_return_level: 21.6819524759
gev_cdf: 0.99
gpd_l_moments: 2.22222222222 1.16959064327 0.443637830208 0.379310344828
mean_excess: 3
gpd_mean (single): 2.22222232819
error: 769 invalid_input scale: must be finite and greater than 0
```
