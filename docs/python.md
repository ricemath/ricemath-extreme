# Python

## Status

The local package `python/ricemath_extreme` is not published. No wheel is provided.
It calls the C library; it has no statistical formulas of its own and uses only
the Python standard library at runtime. The tests use pytest.

## Why ctypes

`ctypes` ships with Python and loads the shared C library directly. There is no
Python extension to compile and no additional runtime package to install.
The Rust core still performs all statistical calculations through `libm`.

## Setup

From the repository root, build the C shared library and run the example:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-extreme-capi
PYTHONPATH=python python3 python/examples/example.py
```

The loader defaults to `target/release/libricemath_extreme_capi.so` on Linux,
`target/release/libricemath_extreme_capi.dylib` on macOS, and
`target/release/ricemath_extreme_capi.dll` on Windows, relative to this checkout.
To use a shared library at another location, set `RICEMATH_EXTREME_LIB` to its
file path. Keep `PYTHONPATH=python` (or otherwise put `python/` on `sys.path`)
so Python can find the package. A missing library raises `LibraryNotFoundError`
during import. `__version__` reports the loaded C library's version.

## API

Import as `import ricemath_extreme as rx`. Every numerical function has an f64
name and an `_f32` name; the latter rounds inputs and computes in f32, then widens
results to Python floats without changing their f32 value. Both accept positional
or keyword arguments, with the signatures listed below. Sequences are copied into
call-owned C arrays; `data_len`, output pointers and detail pointers are implicit.
`cov` is a finite symmetric 3 by 3 sequence of rows, ordered `loc, scale, shape`
for GEV and `rate, scale, shape` for GPD. Gradients use those same orders.

`Params` and `LMoments` are frozen dataclasses. `Params` has `loc`, `scale`,
`shape`; GPD fits keep the supplied threshold as `loc`. `LMoments` has `l1`, `l2`,
`l3`, `t3`, where `t3` is L-skewness. Vectors and matrices are tuples (matrices
are tuples of rows); interval results are `(lower, upper)`. The profile likelihood
returns `(log_likelihood, scale)`. GEV scores have 3 components and information
is 3 by 3; GPD scores have 2 components and information is 2 by 2.

Shape is Coles' `xi`: positive shape means a heavy upper tail. For comparisons,
scipy's `genextreme` uses `c = -xi`, and `genpareto` uses `c = xi`.
The API is unit-neutral: data, levels, locations, scales and thresholds share
the data unit; probability, shape and rate have no unit. GEV periods count blocks;
GPD periods count observations. Every numeric input must be finite. Scale must
be positive. PWM fits, sample L-moments and tail estimators require ascending
data; runs and intervals estimators use time order. Other sample functions accept
any order. See [the C API](c-api.md) and [the guides](guide/index.md) for support,
input ranges, units and statistical interpretation.

Each numerical name below maps to the C name in its row. Scalar results are
`float`, except `runs_cluster_count` and its f32 variant, which return `int`.

| Python name | C function | Python arguments | Result |
|---|---|---|---|
| `gev_pdf` | `rm_extreme_gev_pdf` | x, loc, scale, shape | float |
| `gev_pdf_f32` | `rm_extreme_gev_pdf_f32` | x, loc, scale, shape | float |
| `gev_ln_pdf` | `rm_extreme_gev_ln_pdf` | x, loc, scale, shape | float |
| `gev_ln_pdf_f32` | `rm_extreme_gev_ln_pdf_f32` | x, loc, scale, shape | float |
| `gev_cdf` | `rm_extreme_gev_cdf` | x, loc, scale, shape | float |
| `gev_cdf_f32` | `rm_extreme_gev_cdf_f32` | x, loc, scale, shape | float |
| `gev_sf` | `rm_extreme_gev_sf` | x, loc, scale, shape | float |
| `gev_sf_f32` | `rm_extreme_gev_sf_f32` | x, loc, scale, shape | float |
| `gpd_pdf` | `rm_extreme_gpd_pdf` | x, loc, scale, shape | float |
| `gpd_pdf_f32` | `rm_extreme_gpd_pdf_f32` | x, loc, scale, shape | float |
| `gpd_ln_pdf` | `rm_extreme_gpd_ln_pdf` | x, loc, scale, shape | float |
| `gpd_ln_pdf_f32` | `rm_extreme_gpd_ln_pdf_f32` | x, loc, scale, shape | float |
| `gpd_cdf` | `rm_extreme_gpd_cdf` | x, loc, scale, shape | float |
| `gpd_cdf_f32` | `rm_extreme_gpd_cdf_f32` | x, loc, scale, shape | float |
| `gpd_sf` | `rm_extreme_gpd_sf` | x, loc, scale, shape | float |
| `gpd_sf_f32` | `rm_extreme_gpd_sf_f32` | x, loc, scale, shape | float |
| `gev_quantile` | `rm_extreme_gev_quantile` | p, loc, scale, shape | float |
| `gev_quantile_f32` | `rm_extreme_gev_quantile_f32` | p, loc, scale, shape | float |
| `gpd_quantile` | `rm_extreme_gpd_quantile` | p, loc, scale, shape | float |
| `gpd_quantile_f32` | `rm_extreme_gpd_quantile_f32` | p, loc, scale, shape | float |
| `gev_log_likelihood` | `rm_extreme_gev_log_likelihood` | data, loc, scale, shape | float |
| `gev_log_likelihood_f32` | `rm_extreme_gev_log_likelihood_f32` | data, loc, scale, shape | float |
| `gpd_log_likelihood` | `rm_extreme_gpd_log_likelihood` | data, threshold, scale, shape | float |
| `gpd_log_likelihood_f32` | `rm_extreme_gpd_log_likelihood_f32` | data, threshold, scale, shape | float |
| `gev_r_largest_log_likelihood` | `rm_extreme_gev_r_largest_log_likelihood` | data, r, loc, scale, shape | float |
| `gev_r_largest_log_likelihood_f32` | `rm_extreme_gev_r_largest_log_likelihood_f32` | data, r, loc, scale, shape | float |
| `point_process_log_likelihood` | `rm_extreme_point_process_log_likelihood` | data, threshold, blocks, loc, scale, shape | float |
| `point_process_log_likelihood_f32` | `rm_extreme_point_process_log_likelihood_f32` | data, threshold, blocks, loc, scale, shape | float |
| `gev_score` | `rm_extreme_gev_score` | data, loc, scale, shape | tuple (3 values) |
| `gev_score_f32` | `rm_extreme_gev_score_f32` | data, loc, scale, shape | tuple (3 values) |
| `gev_observed_information` | `rm_extreme_gev_observed_information` | data, loc, scale, shape | tuple of rows (3 by 3) |
| `gev_observed_information_f32` | `rm_extreme_gev_observed_information_f32` | data, loc, scale, shape | tuple of rows (3 by 3) |
| `gpd_score` | `rm_extreme_gpd_score` | data, threshold, scale, shape | tuple (2 values) |
| `gpd_score_f32` | `rm_extreme_gpd_score_f32` | data, threshold, scale, shape | tuple (2 values) |
| `gpd_observed_information` | `rm_extreme_gpd_observed_information` | data, threshold, scale, shape | tuple of rows (2 by 2) |
| `gpd_observed_information_f32` | `rm_extreme_gpd_observed_information_f32` | data, threshold, scale, shape | tuple of rows (2 by 2) |
| `gpd_fit_mle` | `rm_extreme_gpd_fit_mle` | data, threshold | Params |
| `gpd_fit_mle_f32` | `rm_extreme_gpd_fit_mle_f32` | data, threshold | Params |
| `gpd_profile_log_likelihood` | `rm_extreme_gpd_profile_log_likelihood` | data, threshold, shape | tuple (2 values) |
| `gpd_profile_log_likelihood_f32` | `rm_extreme_gpd_profile_log_likelihood_f32` | data, threshold, shape | tuple (2 values) |
| `gpd_shape_profile_interval` | `rm_extreme_gpd_shape_profile_interval` | data, threshold, critical | tuple (2 values) |
| `gpd_shape_profile_interval_f32` | `rm_extreme_gpd_shape_profile_interval_f32` | data, threshold, critical | tuple (2 values) |
| `gev_mean` | `rm_extreme_gev_mean` | loc, scale, shape | float |
| `gev_mean_f32` | `rm_extreme_gev_mean_f32` | loc, scale, shape | float |
| `gev_variance` | `rm_extreme_gev_variance` | loc, scale, shape | float |
| `gev_variance_f32` | `rm_extreme_gev_variance_f32` | loc, scale, shape | float |
| `gpd_mean` | `rm_extreme_gpd_mean` | loc, scale, shape | float |
| `gpd_mean_f32` | `rm_extreme_gpd_mean_f32` | loc, scale, shape | float |
| `gpd_variance` | `rm_extreme_gpd_variance` | loc, scale, shape | float |
| `gpd_variance_f32` | `rm_extreme_gpd_variance_f32` | loc, scale, shape | float |
| `gev_l_moments` | `rm_extreme_gev_l_moments` | loc, scale, shape | LMoments |
| `gev_l_moments_f32` | `rm_extreme_gev_l_moments_f32` | loc, scale, shape | LMoments |
| `gev_l_kurtosis` | `rm_extreme_gev_l_kurtosis` | shape | float |
| `gev_l_kurtosis_f32` | `rm_extreme_gev_l_kurtosis_f32` | shape | float |
| `gev_return_level` | `rm_extreme_gev_return_level` | period, loc, scale, shape | float |
| `gev_return_level_f32` | `rm_extreme_gev_return_level_f32` | period, loc, scale, shape | float |
| `gev_return_level_gradient` | `rm_extreme_gev_return_level_gradient` | period, loc, scale, shape | tuple (3 values) |
| `gev_return_level_gradient_f32` | `rm_extreme_gev_return_level_gradient_f32` | period, loc, scale, shape | tuple (3 values) |
| `gev_return_level_variance` | `rm_extreme_gev_return_level_variance` | period, loc, scale, shape, cov | float |
| `gev_return_level_variance_f32` | `rm_extreme_gev_return_level_variance_f32` | period, loc, scale, shape, cov | float |
| `gev_return_level_interval` | `rm_extreme_gev_return_level_interval` | period, loc, scale, shape, cov, z | tuple (2 values) |
| `gev_return_level_interval_f32` | `rm_extreme_gev_return_level_interval_f32` | period, loc, scale, shape, cov, z | tuple (2 values) |
| `gev_return_period` | `rm_extreme_gev_return_period` | level, loc, scale, shape | float |
| `gev_return_period_f32` | `rm_extreme_gev_return_period_f32` | level, loc, scale, shape | float |
| `gpd_l_moments` | `rm_extreme_gpd_l_moments` | loc, scale, shape | LMoments |
| `gpd_l_moments_f32` | `rm_extreme_gpd_l_moments_f32` | loc, scale, shape | LMoments |
| `gpd_l_kurtosis` | `rm_extreme_gpd_l_kurtosis` | shape | float |
| `gpd_l_kurtosis_f32` | `rm_extreme_gpd_l_kurtosis_f32` | shape | float |
| `gpd_return_level` | `rm_extreme_gpd_return_level` | period, rate, threshold, scale, shape | float |
| `gpd_return_level_f32` | `rm_extreme_gpd_return_level_f32` | period, rate, threshold, scale, shape | float |
| `gpd_return_level_gradient` | `rm_extreme_gpd_return_level_gradient` | period, rate, threshold, scale, shape | tuple (3 values) |
| `gpd_return_level_gradient_f32` | `rm_extreme_gpd_return_level_gradient_f32` | period, rate, threshold, scale, shape | tuple (3 values) |
| `gpd_return_level_variance` | `rm_extreme_gpd_return_level_variance` | period, rate, threshold, scale, shape, cov | float |
| `gpd_return_level_variance_f32` | `rm_extreme_gpd_return_level_variance_f32` | period, rate, threshold, scale, shape, cov | float |
| `gpd_return_level_interval` | `rm_extreme_gpd_return_level_interval` | period, rate, threshold, scale, shape, cov, z | tuple (2 values) |
| `gpd_return_level_interval_f32` | `rm_extreme_gpd_return_level_interval_f32` | period, rate, threshold, scale, shape, cov, z | tuple (2 values) |
| `gpd_return_period` | `rm_extreme_gpd_return_period` | level, rate, threshold, scale, shape | float |
| `gpd_return_period_f32` | `rm_extreme_gpd_return_period_f32` | level, rate, threshold, scale, shape | float |
| `sample_l_moments` | `rm_extreme_sample_l_moments` | data | LMoments |
| `sample_l_moments_f32` | `rm_extreme_sample_l_moments_f32` | data | LMoments |
| `gev_fit_pwm` | `rm_extreme_gev_fit_pwm` | data | Params |
| `gev_fit_pwm_f32` | `rm_extreme_gev_fit_pwm_f32` | data | Params |
| `gpd_fit_pwm` | `rm_extreme_gpd_fit_pwm` | data, threshold | Params |
| `gpd_fit_pwm_f32` | `rm_extreme_gpd_fit_pwm_f32` | data, threshold | Params |
| `gev_fit_mle` | `rm_extreme_gev_fit_mle` | data | Params |
| `gev_fit_mle_f32` | `rm_extreme_gev_fit_mle_f32` | data | Params |
| `runs_cluster_count` | `rm_extreme_runs_cluster_count` | data, threshold, run | int |
| `runs_cluster_count_f32` | `rm_extreme_runs_cluster_count_f32` | data, threshold, run | int |
| `runs_extremal_index` | `rm_extreme_runs_extremal_index` | data, threshold, run | float |
| `runs_extremal_index_f32` | `rm_extreme_runs_extremal_index_f32` | data, threshold, run | float |
| `intervals_extremal_index` | `rm_extreme_intervals_extremal_index` | data, threshold | float |
| `intervals_extremal_index_f32` | `rm_extreme_intervals_extremal_index_f32` | data, threshold | float |
| `mean_excess` | `rm_extreme_mean_excess` | data, threshold | float |
| `mean_excess_f32` | `rm_extreme_mean_excess_f32` | data, threshold | float |
| `gpd_mean_excess` | `rm_extreme_gpd_mean_excess` | level, threshold, scale, shape | float |
| `gpd_mean_excess_f32` | `rm_extreme_gpd_mean_excess_f32` | level, threshold, scale, shape | float |
| `hill_estimator` | `rm_extreme_hill_estimator` | data, k | float |
| `hill_estimator_f32` | `rm_extreme_hill_estimator_f32` | data, k | float |
| `moment_estimator` | `rm_extreme_moment_estimator` | data, k | float |
| `moment_estimator_f32` | `rm_extreme_moment_estimator_f32` | data, k | float |
| `pickands_estimator` | `rm_extreme_pickands_estimator` | data, k | float |
| `pickands_estimator_f32` | `rm_extreme_pickands_estimator_f32` | data, k | float |

The remaining public exports are:

| Python name | Meaning |
|---|---|
| `Params` | Frozen parameter result: loc, scale, shape. |
| `LMoments` | Frozen L-moment result: l1, l2, l3, t3. |
| `Kind` | IntEnum: OK=0, INVALID_INPUT=1, NO_VALUE=2, NO_CONVERGENCE=3, NULL_POINTER=4, PANIC=5, UNKNOWN_ERROR=6. |
| `ExtremeError` | Base exception for C call failures. |
| `InvalidInputError` | Invalid input; also a ValueError. |
| `NoValueError` | No finite result; also an ArithmeticError. |
| `NoConvergenceError` | Iteration limit; also an ArithmeticError. |
| `NullPointerError` | Null pointer; also a ValueError. |
| `PanicError` | C boundary caught a panic; also a RuntimeError. |
| `UnknownError` | Unrecognized error kind; also a RuntimeError. |
| `LibraryNotFoundError` | Shared library not found; an OSError. |
| `__version__` | String returned by rm_extreme_version. |

Every `ExtremeError` carries `status` (the full C code), `kind` (its integer low-byte
kind), `kind_name`, `name` (the core input field), `reason`, and `position` (zero-based
C argument position, or None). Optional `expected`, `found`, `index`,
`expected_value` and `found_value` fields are None unless set by the C detail.
`index` is zero-based. C argument positions can differ from Python positions
because the C interface has explicit lengths and pointers. The package also
raises Python TypeError or ValueError for argument binding, conversion, covariance
shape and counts that do not fit `size_t`; those errors have no C detail fields.

## Threads

The C library has no mutable error state. Each Python call owns its output buffers
and detail struct. `ctypes.CDLL` releases the Python interpreter lock during the
native call, so independent calls can run concurrently. Keep caller sequences
stable while a call copies them. `python/tests/test_threads.py` uses eight workers
and runs every native fixture R line in both precisions four times, comparing
result bits and error class, status and name against serial calls within 20 seconds.

## Equal bits

The bindings do no statistical arithmetic. At the same rounded inputs and
precision, results have the bits of the C library and Rust core, including f32
values widened to Python floats. `python/tests/test_replay.py` replays all R lines
of `RICEMATH_EXTREME_RESULTS`, checking result bits, status and field names.
The gate emits this stream with the native `fixture_results` example. The thread
test uses that stream when supplied and otherwise invokes the same emitter.
This proves agreement on the fixtures; it is not an error bound over all inputs.

## Example

[python/examples/example.py](../python/examples/example.py) runs the same calls
as [the C example](../capi/examples/example.c), using `.15g` for f64 and `.9g` for
f32. It prints two caught errors as well as successful values.
`python/tests/test_example.py` runs it in a subprocess and compares its output
with this block and the [C document's block](c-api.md#example); it also checks
that the API tables cover every name in `__all__`.

<!-- expected output of python/examples/example.py -->
```text
gev_quantile: 21.6819524759265
gev_cdf: 0.99
gev_return_level: 21.6819524759265
gev_return_level_gradient: 1 5.84097623796323 28.9221844256409
gev_return_level_variance: 9.08726758775685
gev_l_moments: 11.3725740423864 1.53398364233537 0.361751343146972 0.235824772287815
sample_l_moments: 10.65 1.13214285714286 0.114285714285714 0.100946372239748
gev_fit_pwm: 9.79397852383651 1.79104343810094 -0.110337715847086
mean_excess: 2.5
gev_quantile_f32: 21.6819553
gev_mean error: code=2 kind=2 no_value
gev_cdf error: code=769 kind=1 invalid_input position=2 field=scale reason=must be finite and greater than 0
```
