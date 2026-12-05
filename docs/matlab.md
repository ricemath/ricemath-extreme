# MATLAB and Octave

## Status

The local `ricemath.extreme` functions are not published. They call the Rust C library
through one MEX gateway. No File Exchange upload or Octave Forge release is provided.
Octave 8 or newer is required for the package. The archive contains a prebuilt MEX binary:
build it for the target operating system, architecture and Octave ABI.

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

To build and install an Octave package, use an output directory outside the checkout.
The builder stages files there, writes an INDEX from `tools/matlab/gen_mex.py --list`,
and includes both licences. Temporary staging is removed even on failure.
The C library is linked statically; the installed package needs no checkout or shared C library.

```matlab
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd, 'target/matlab/ricemath_extreme_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-extreme');
ricemath.extreme.gev_cdf(0, 0, 1, 0)
pkg('unload', 'ricemath-extreme');
pkg('uninstall', '-local', 'ricemath-extreme');
```

The test uses its own temporary package prefix and package list files in a disposable
Octave process; it cannot change the user's installed packages. A normal local install
uses the user's Octave package directory. Keep the archive for reinstalling if needed.
`DESCRIPTION` version must match `Cargo.toml`; the builder rejects a mismatch.

## Build with MATLAB

With the release static library built as above, a compatible configured C compiler,
and the repository root as the current directory, the Linux MATLAB command is:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_extreme_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_extreme_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
run('matlab/examples/example.m');
```

Use the platform's static library filename and system link libraries on other platforms.
MATLAB is not run by the gate: no MATLAB licence is available. MATLAB `checkcode` and
execution of this build are owner validation steps (D54). Octave package archives are
for Octave; build a separate MEX binary for MATLAB.

## API

Call `r = ricemath.extreme.<name>(...)` or `[r, err] = ricemath.extreme.<name>(...)`.
One output raises `ricemath:extreme:<kind_name>` for a C error. Two outputs return
`r = []` on a C error and an error struct; success returns `err = []`.
Argument shape, type and count errors can still throw in either form.
Identifiers use `invalid_input`, `no_value`, `no_convergence`, `null_pointer`, `panic`
or `unknown_error`. `err` contains `status`, `kind_name`, `message`, `field`, `reason`,
and `position` when present (zero-based **C** argument position, counting sample lengths).
Optional `expected`, `found`, `index`, `expected_value` and `found_value` appear only
when set by the C detail. See [the C API](c-api.md) for status encoding and field meanings.

All numeric arguments are real, full arrays. Inputs are cast to `double` unless any
input is `single`, in which case all inputs are cast to `single` and call the `_f32`
C export. Result values and struct fields retain that precision. Integer and logical
inputs are converted too; count inputs must be whole values representable as `size_t`.

Elementwise calls expand scalar inputs; all nonscalar inputs must have exactly the
same shape. This is scalar expansion, not general implicit dimension expansion.
Sample calls take row or column vectors for `data`, and scalar parameters; `data_len`
is inferred. A covariance is a nine-element vector in row order, **not** a 3 by 3
MATLAB matrix. Use `reshape(C.', 1, 9)` to flatten a symmetric covariance matrix.
Covariance order is `loc, scale, shape` for GEV and `rate, scale, shape` for GPD.
Buffer outputs are column vectors, including scores, information and intervals.
Gradient outputs are structs with fields listed below.

Shape is Coles' `xi`: positive shape gives a heavy upper tail. scipy uses `c = -xi`
for `genextreme` and `c = xi` for `genpareto`. The API is unit-neutral: data, locations,
scales, thresholds and levels share data units; shape, rate and probability have no unit.
GEV periods count blocks, GPD periods count observations. Scale must be positive and
numeric inputs finite. PWM fits, sample L-moments and tail estimators require ascending
data. Runs and intervals estimators require time order. Other sample calls accept any order.
A GPD fitted `loc` is the supplied threshold. See [the guides](guide/index.md) for
support, estimator assumptions, sample sizes and statistical interpretation.

Every numerical table row names the double C export; its single counterpart appends
`_f32`. Output pointers, C detail pointers and sample lengths are implicit in MATLAB.
`Params` means a scalar struct with `loc`, `scale`, `shape`; `LMoments` means a scalar
struct with `l1`, `l2`, `l3`, `t3` (each field may be an array for elementwise calls).

| C export (double) | MATLAB call | Arguments in order | Result / fields |
|---|---|---|---|
| `rm_extreme_gev_cdf` | `ricemath.extreme.gev_cdf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_fit_mle` | `ricemath.extreme.gev_fit_mle(data)` | data | Params: loc, scale, shape |
| `rm_extreme_gev_fit_pwm` | `ricemath.extreme.gev_fit_pwm(data)` | data | Params: loc, scale, shape |
| `rm_extreme_gev_l_kurtosis` | `ricemath.extreme.gev_l_kurtosis(shape)` | shape | scalar / elementwise array |
| `rm_extreme_gev_l_moments` | `ricemath.extreme.gev_l_moments(loc, scale, shape)` | loc, scale, shape | LMoments: l1, l2, l3, t3 |
| `rm_extreme_gev_ln_pdf` | `ricemath.extreme.gev_ln_pdf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_log_likelihood` | `ricemath.extreme.gev_log_likelihood(data, loc, scale, shape)` | data, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_mean` | `ricemath.extreme.gev_mean(loc, scale, shape)` | loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_observed_information` | `ricemath.extreme.gev_observed_information(data, loc, scale, shape)` | data, loc, scale, shape | 9-element column, matrix in row order |
| `rm_extreme_gev_pdf` | `ricemath.extreme.gev_pdf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_quantile` | `ricemath.extreme.gev_quantile(p, loc, scale, shape)` | p, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_r_largest_log_likelihood` | `ricemath.extreme.gev_r_largest_log_likelihood(data, r, loc, scale, shape)` | data, r, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_return_level` | `ricemath.extreme.gev_return_level(period, loc, scale, shape)` | period, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gev_return_level_gradient` | `ricemath.extreme.gev_return_level_gradient(period, loc, scale, shape)` | period, loc, scale, shape | struct: loc, scale, shape |
| `rm_extreme_gev_return_level_interval` | `ricemath.extreme.gev_return_level_interval(period, loc, scale, shape, cov, z)` | period, loc, scale, shape, cov, z | column: lower, upper |
| `rm_extreme_gev_return_level_variance` | `ricemath.extreme.gev_return_level_variance(period, loc, scale, shape, cov)` | period, loc, scale, shape, cov | scalar / elementwise array |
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
| `rm_extreme_gpd_log_likelihood` | `ricemath.extreme.gpd_log_likelihood(data, threshold, scale, shape)` | data, threshold, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_mean` | `ricemath.extreme.gpd_mean(loc, scale, shape)` | loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_mean_excess` | `ricemath.extreme.gpd_mean_excess(level, threshold, scale, shape)` | level, threshold, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_observed_information` | `ricemath.extreme.gpd_observed_information(data, threshold, scale, shape)` | data, threshold, scale, shape | 4-element column, matrix in row order |
| `rm_extreme_gpd_pdf` | `ricemath.extreme.gpd_pdf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_profile_log_likelihood` | `ricemath.extreme.gpd_profile_log_likelihood(data, threshold, shape)` | data, threshold, shape | column: scale, log_likelihood |
| `rm_extreme_gpd_quantile` | `ricemath.extreme.gpd_quantile(p, loc, scale, shape)` | p, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_return_level` | `ricemath.extreme.gpd_return_level(period, rate, threshold, scale, shape)` | period, rate, threshold, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_return_level_gradient` | `ricemath.extreme.gpd_return_level_gradient(period, rate, threshold, scale, shape)` | period, rate, threshold, scale, shape | struct: rate, scale, shape |
| `rm_extreme_gpd_return_level_interval` | `ricemath.extreme.gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)` | period, rate, threshold, scale, shape, cov, z | column: lower, upper |
| `rm_extreme_gpd_return_level_variance` | `ricemath.extreme.gpd_return_level_variance(period, rate, threshold, scale, shape, cov)` | period, rate, threshold, scale, shape, cov | scalar / elementwise array |
| `rm_extreme_gpd_return_period` | `ricemath.extreme.gpd_return_period(level, rate, threshold, scale, shape)` | level, rate, threshold, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_score` | `ricemath.extreme.gpd_score(data, threshold, scale, shape)` | data, threshold, scale, shape | column: scale, shape |
| `rm_extreme_gpd_sf` | `ricemath.extreme.gpd_sf(x, loc, scale, shape)` | x, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_gpd_shape_profile_interval` | `ricemath.extreme.gpd_shape_profile_interval(data, threshold, critical)` | data, threshold, critical | column: lower, upper |
| `rm_extreme_gpd_variance` | `ricemath.extreme.gpd_variance(loc, scale, shape)` | loc, scale, shape | scalar / elementwise array |
| `rm_extreme_hill_estimator` | `ricemath.extreme.hill_estimator(data, k)` | data, k | scalar / elementwise array |
| `rm_extreme_intervals_extremal_index` | `ricemath.extreme.intervals_extremal_index(data, threshold)` | data, threshold | scalar / elementwise array |
| `rm_extreme_mean_excess` | `ricemath.extreme.mean_excess(data, threshold)` | data, threshold | scalar / elementwise array |
| `rm_extreme_moment_estimator` | `ricemath.extreme.moment_estimator(data, k)` | data, k | scalar / elementwise array |
| `rm_extreme_pickands_estimator` | `ricemath.extreme.pickands_estimator(data, k)` | data, k | scalar / elementwise array |
| `rm_extreme_point_process_log_likelihood` | `ricemath.extreme.point_process_log_likelihood(data, threshold, blocks, loc, scale, shape)` | data, threshold, blocks, loc, scale, shape | scalar / elementwise array |
| `rm_extreme_runs_cluster_count` | `ricemath.extreme.runs_cluster_count(data, threshold, run)` | data, threshold, run | scalar count in selected precision |
| `rm_extreme_runs_extremal_index` | `ricemath.extreme.runs_extremal_index(data, threshold, run)` | data, threshold, run | scalar / elementwise array |
| `rm_extreme_sample_l_moments` | `ricemath.extreme.sample_l_moments(data)` | data | LMoments: l1, l2, l3, t3 |
| `rm_extreme_version` | `ricemath.extreme.version()` | none | char row vector |

Scores and observed information use `loc, scale, shape` order for GEV and `scale, shape`
for GPD. Return-level intervals are lower and upper levels; the shape-profile interval
contains lower and upper shapes. `gev_r_largest_log_likelihood` takes flattened blocks
of `r` values. `point_process_log_likelihood` also takes the observation `exposure`.

## Bits

The gateway contains no statistical formulas. It calls the C exports and retains the
bits of the Rust results at the selected precision. Transcendental operations use `libm`.
Single input conversion rounds before computation; displaying a single as text does
not turn it into a double computation. Fixture replay checks raw result bits, status
codes, details and error messages against a native Rust run in both precisions.
Fixture coverage is measured validation, not an exhaustive bound over the input domain.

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

Build the MEX first. `run_tests` discovers every `matlab/tests/test_*.m` and executes
its `%!test` blocks. `test_docs.m` compares the example source and each output line with
this document, reports a changed line, and checks all function names from the gateway
(the same numerical list used by the generator's `--list`). `test_pkg.m` builds,
installs, loads and calls only installed code, uninstalls, then removes temporary files.
The package and documentation tests must each finish in under one minute.

The gate checks generated files against the C header and runs all three MISS_HIT tools,
then gateway C lint with GCC, clang-tidy and cppcheck, the MEX build, and full fixture
replay. Generated wrappers must not be edited by hand. An exceptional MATLAB lint
justification uses `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. The final successful gate line is `GATE GREEN`.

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
