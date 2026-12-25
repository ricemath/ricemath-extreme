# Python

## Install

```sh
pip install pyrmathextreme
```

```python
import pyrmathextreme
```

The package needs Python 3.11 or later. It has no runtime dependency.
Each wheel is an abi3 platform wheel (`pyrmathextreme-0.1.2-cp311-abi3-<platform>.whl`).
Wheels are built for Linux x86_64 and aarch64 (manylinux), macOS x86_64 and arm64, and Windows x64.
A wheel holds the pyo3 module `pyrmathextreme/_native_pyo3`.
It also holds the `ctypes` layer with the C library in `pyrmathextreme/_lib/`.

### Build from source

You need cargo and maturin. Run these commands from the repository root:

```sh
cargo build --release --locked -p ricemath-extreme-capi
mkdir -p python/pyrmathextreme/_lib
cp target/release/libricemath_extreme_capi.so python/pyrmathextreme/_lib/
cd python
maturin build --release --locked --out ../wheelhouse
```

The library name above is for Linux.
On macOS, copy `libricemath_extreme_capi.dylib`. On Windows, copy `ricemath_extreme_capi.dll`.

The wheel step of `tools/gate.sh` uses maturin when it is installed.
The gate runs offline.
Without maturin, it builds the pyo3 module with `cargo build --offline --locked`.
Then `tools/build_wheel_offline.py` packs the same wheel layout.
The step is never SKIPPED.
It installs the wheel in a fresh virtual environment.
It checks that `import pyrmathextreme` uses the compiled `pyrmathextreme._native_pyo3`.
Then it runs the fixture replay through that module.

## Status

The package name on PyPI is `pyrmathextreme`. Its source is in `python/pyrmathextreme`.
`.github/workflows/wheels.yml` builds the platform wheels with maturin as workflow artifacts.
The wheels are published to PyPI only on a `py-v*` tag (see `docs/python-release.md`).
The package uses only the Python standard library at runtime. Tests use pytest.

## The wheel uses the compiled pyo3 module

The wheel holds two layers with the same public names, signatures and error classes:

- `pyrmathextreme._native_pyo3`, the compiled pyo3 module (`python/pyo3`, abi3 for Python 3.11 and
  later), which calls the Rust core directly;
- the ctypes layer (`_native.py`, `_functions.py`, `_errors.py`), which calls the C library in
  `pyrmathextreme/_lib/`.

`import pyrmathextreme` uses `pyrmathextreme._native_pyo3` when it can import it, so an installed wheel
uses the compiled module. If the module cannot be imported (for example a checkout on
`PYTHONPATH=python` with no pyo3 build), the package uses the ctypes layer. `pyrmathextreme.BACKEND`
is `"pyo3"` or `"ctypes"`. Both layers give equal bits: `tools/gate.sh` replays the native
fixture stream through the ctypes layer from the checkout and through the pyo3 module of the
installed wheel, for f64 and f32.

### Call overhead: ctypes vs pyo3

The Rust core performs all statistical calculations through `libm`; the layers differ only in
the call path. A ctypes call converts each argument in Python, fills a detail struct and checks
the status in Python; a pyo3 call converts the arguments in Rust. The overhead per call is
therefore smaller with pyo3, and the difference matters most for cheap scalar functions:

| function | ctypes (us/call) | pyo3 (us/call) | ratio |
| --- | ---: | ---: | ---: |
| `gev_cdf` | 5.71 | 0.16 | 36.1x |
| `gev_cdf_f32` | 5.52 | 0.14 | 38.7x |
| `gev_fit_pwm` (10 values) | 6.99 | 3.21 | 2.2x |

Measured on 2026-12-07 on Linux x86_64 with Python 3.14, best of five runs of 20 000 calls,
by `tools/bench_python_overhead.py` (the wheel step of `tools/gate.sh` prints the table). A
scalar call is about 5.5 us through ctypes and about 0.15 us through pyo3. For a fit, the work
in Rust is a larger part of the time, so the gain is smaller.

## Why ctypes

`ctypes` ships with Python and loads the shared C library directly, without an extension build.
It is kept as the fallback when the compiled module is absent.

## Setup

From the repository root, build the C shared library and run the example:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-extreme-capi
PYTHONPATH=python python3 python/examples/example.py
```

The loader tries, in this order, the file named by `RICEMATH_EXTREME_LIB`, then
`_lib/<library name>` next to `_native.py` (an installed wheel), then
`target/release/libricemath_extreme_capi.so` on Linux,
`target/release/libricemath_extreme_capi.dylib` on macOS, and
`target/release/ricemath_extreme_capi.dll` on Windows, relative to this checkout.
To use a shared library at another location, set `RICEMATH_EXTREME_LIB` to its
file path. Keep `PYTHONPATH=python` (or otherwise put `python/` on `sys.path`)
so Python can find the package. A missing library raises `LibraryNotFoundError`
during import. `__version__` reports the loaded C library's version.

## API

Import as `import pyrmathextreme as rx`. Every numerical function has an f64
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
returns `(scale, log_likelihood)`. GEV scores have 3 components and information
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

Each numerical name maps to its C name. Scalars are `float`; cluster counts are `int`.

| Python name | C function | Python arguments | Result |
|---|---|---|---|
| `gev_pdf`, `gev_pdf_f32` | `rm_extreme_gev_pdf`, `rm_extreme_gev_pdf_f32` | x, loc, scale, shape | float |
| `gev_ln_pdf`, `gev_ln_pdf_f32` | `rm_extreme_gev_ln_pdf`, `rm_extreme_gev_ln_pdf_f32` | x, loc, scale, shape | float |
| `gev_cdf`, `gev_cdf_f32` | `rm_extreme_gev_cdf`, `rm_extreme_gev_cdf_f32` | x, loc, scale, shape | float |
| `gev_sf`, `gev_sf_f32` | `rm_extreme_gev_sf`, `rm_extreme_gev_sf_f32` | x, loc, scale, shape | float |
| `gpd_pdf`, `gpd_pdf_f32` | `rm_extreme_gpd_pdf`, `rm_extreme_gpd_pdf_f32` | x, loc, scale, shape | float |
| `gpd_ln_pdf`, `gpd_ln_pdf_f32` | `rm_extreme_gpd_ln_pdf`, `rm_extreme_gpd_ln_pdf_f32` | x, loc, scale, shape | float |
| `gpd_cdf`, `gpd_cdf_f32` | `rm_extreme_gpd_cdf`, `rm_extreme_gpd_cdf_f32` | x, loc, scale, shape | float |
| `gpd_sf`, `gpd_sf_f32` | `rm_extreme_gpd_sf`, `rm_extreme_gpd_sf_f32` | x, loc, scale, shape | float |
| `gev_quantile`, `gev_quantile_f32` | `rm_extreme_gev_quantile`, `rm_extreme_gev_quantile_f32` | p, loc, scale, shape | float |
| `gpd_quantile`, `gpd_quantile_f32` | `rm_extreme_gpd_quantile`, `rm_extreme_gpd_quantile_f32` | p, loc, scale, shape | float |
| `gev_log_likelihood`, `gev_log_likelihood_f32` | `rm_extreme_gev_log_likelihood`, `rm_extreme_gev_log_likelihood_f32` | data, loc, scale, shape | float |
| `gpd_log_likelihood`, `gpd_log_likelihood_f32` | `rm_extreme_gpd_log_likelihood`, `rm_extreme_gpd_log_likelihood_f32` | data, threshold, scale, shape | float |
| `gev_r_largest_log_likelihood`, `gev_r_largest_log_likelihood_f32` | `rm_extreme_gev_r_largest_log_likelihood`, `rm_extreme_gev_r_largest_log_likelihood_f32` | data, r, loc, scale, shape | float |
| `point_process_log_likelihood`, `point_process_log_likelihood_f32` | `rm_extreme_point_process_log_likelihood`, `rm_extreme_point_process_log_likelihood_f32` | data, threshold, blocks, loc, scale, shape | float |
| `gev_score`, `gev_score_f32` | `rm_extreme_gev_score`, `rm_extreme_gev_score_f32` | data, loc, scale, shape | tuple (3 values) |
| `gev_observed_information`, `gev_observed_information_f32` | `rm_extreme_gev_observed_information`, `rm_extreme_gev_observed_information_f32` | data, loc, scale, shape | tuple of rows (3 by 3) |
| `gpd_score`, `gpd_score_f32` | `rm_extreme_gpd_score`, `rm_extreme_gpd_score_f32` | data, threshold, scale, shape | tuple (2 values) |
| `gpd_observed_information`, `gpd_observed_information_f32` | `rm_extreme_gpd_observed_information`, `rm_extreme_gpd_observed_information_f32` | data, threshold, scale, shape | tuple of rows (2 by 2) |
| `gpd_fit_mle`, `gpd_fit_mle_f32` | `rm_extreme_gpd_fit_mle`, `rm_extreme_gpd_fit_mle_f32` | data, threshold | Params |
| `gpd_profile_log_likelihood`, `gpd_profile_log_likelihood_f32` | `rm_extreme_gpd_profile_log_likelihood`, `rm_extreme_gpd_profile_log_likelihood_f32` | data, threshold, shape | tuple (2 values) |
| `gpd_shape_profile_interval`, `gpd_shape_profile_interval_f32` | `rm_extreme_gpd_shape_profile_interval`, `rm_extreme_gpd_shape_profile_interval_f32` | data, threshold, critical | tuple (2 values) |
| `gev_mean`, `gev_mean_f32` | `rm_extreme_gev_mean`, `rm_extreme_gev_mean_f32` | loc, scale, shape | float |
| `gev_variance`, `gev_variance_f32` | `rm_extreme_gev_variance`, `rm_extreme_gev_variance_f32` | loc, scale, shape | float |
| `gpd_mean`, `gpd_mean_f32` | `rm_extreme_gpd_mean`, `rm_extreme_gpd_mean_f32` | loc, scale, shape | float |
| `gpd_variance`, `gpd_variance_f32` | `rm_extreme_gpd_variance`, `rm_extreme_gpd_variance_f32` | loc, scale, shape | float |
| `gev_l_moments`, `gev_l_moments_f32` | `rm_extreme_gev_l_moments`, `rm_extreme_gev_l_moments_f32` | loc, scale, shape | LMoments |
| `gev_l_kurtosis`, `gev_l_kurtosis_f32` | `rm_extreme_gev_l_kurtosis`, `rm_extreme_gev_l_kurtosis_f32` | shape | float |
| `gev_return_level`, `gev_return_level_f32` | `rm_extreme_gev_return_level`, `rm_extreme_gev_return_level_f32` | period, loc, scale, shape | float |
| `gev_return_level_gradient`, `gev_return_level_gradient_f32` | `rm_extreme_gev_return_level_gradient`, `rm_extreme_gev_return_level_gradient_f32` | period, loc, scale, shape | tuple (3 values) |
| `gev_return_level_variance`, `gev_return_level_variance_f32` | `rm_extreme_gev_return_level_variance`, `rm_extreme_gev_return_level_variance_f32` | period, loc, scale, shape, cov | float |
| `gev_return_level_interval`, `gev_return_level_interval_f32` | `rm_extreme_gev_return_level_interval`, `rm_extreme_gev_return_level_interval_f32` | period, loc, scale, shape, cov, z | tuple (2 values) |
| `gev_return_period`, `gev_return_period_f32` | `rm_extreme_gev_return_period`, `rm_extreme_gev_return_period_f32` | level, loc, scale, shape | float |
| `gpd_l_moments`, `gpd_l_moments_f32` | `rm_extreme_gpd_l_moments`, `rm_extreme_gpd_l_moments_f32` | loc, scale, shape | LMoments |
| `gpd_l_kurtosis`, `gpd_l_kurtosis_f32` | `rm_extreme_gpd_l_kurtosis`, `rm_extreme_gpd_l_kurtosis_f32` | shape | float |
| `gpd_return_level`, `gpd_return_level_f32` | `rm_extreme_gpd_return_level`, `rm_extreme_gpd_return_level_f32` | period, rate, threshold, scale, shape | float |
| `gpd_return_level_gradient`, `gpd_return_level_gradient_f32` | `rm_extreme_gpd_return_level_gradient`, `rm_extreme_gpd_return_level_gradient_f32` | period, rate, threshold, scale, shape | tuple (3 values) |
| `gpd_return_level_variance`, `gpd_return_level_variance_f32` | `rm_extreme_gpd_return_level_variance`, `rm_extreme_gpd_return_level_variance_f32` | period, rate, threshold, scale, shape, cov | float |
| `gpd_return_level_interval`, `gpd_return_level_interval_f32` | `rm_extreme_gpd_return_level_interval`, `rm_extreme_gpd_return_level_interval_f32` | period, rate, threshold, scale, shape, cov, z | tuple (2 values) |
| `gpd_return_period`, `gpd_return_period_f32` | `rm_extreme_gpd_return_period`, `rm_extreme_gpd_return_period_f32` | level, rate, threshold, scale, shape | float |
| `sample_l_moments`, `sample_l_moments_f32` | `rm_extreme_sample_l_moments`, `rm_extreme_sample_l_moments_f32` | data | LMoments |
| `gev_fit_pwm`, `gev_fit_pwm_f32` | `rm_extreme_gev_fit_pwm`, `rm_extreme_gev_fit_pwm_f32` | data | Params |
| `gpd_fit_pwm`, `gpd_fit_pwm_f32` | `rm_extreme_gpd_fit_pwm`, `rm_extreme_gpd_fit_pwm_f32` | data, threshold | Params |
| `gev_fit_mle`, `gev_fit_mle_f32` | `rm_extreme_gev_fit_mle`, `rm_extreme_gev_fit_mle_f32` | data | Params |
| `runs_cluster_count`, `runs_cluster_count_f32` | `rm_extreme_runs_cluster_count`, `rm_extreme_runs_cluster_count_f32` | data, threshold, run | int |
| `runs_extremal_index`, `runs_extremal_index_f32` | `rm_extreme_runs_extremal_index`, `rm_extreme_runs_extremal_index_f32` | data, threshold, run | float |
| `intervals_extremal_index`, `intervals_extremal_index_f32` | `rm_extreme_intervals_extremal_index`, `rm_extreme_intervals_extremal_index_f32` | data, threshold | float |
| `mean_excess`, `mean_excess_f32` | `rm_extreme_mean_excess`, `rm_extreme_mean_excess_f32` | data, threshold | float |
| `gpd_mean_excess`, `gpd_mean_excess_f32` | `rm_extreme_gpd_mean_excess`, `rm_extreme_gpd_mean_excess_f32` | level, threshold, scale, shape | float |
| `hill_estimator`, `hill_estimator_f32` | `rm_extreme_hill_estimator`, `rm_extreme_hill_estimator_f32` | data, k | float |
| `moment_estimator`, `moment_estimator_f32` | `rm_extreme_moment_estimator`, `rm_extreme_moment_estimator_f32` | data, k | float |
| `pickands_estimator`, `pickands_estimator_f32` | `rm_extreme_pickands_estimator`, `rm_extreme_pickands_estimator_f32` | data, k | float |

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
| `NearLimitWarning` | A `UserWarning`: a valid uncertain result lies near a limit of an input. |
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

## Uncertain inputs

Plain calls do not change: same value, type and bits as before. A scalar argument of a function that the scope table marks as in scope may be any object with numeric `nominal` and `std_dev` attributes (no import of another package). Plain numbers keep the plain path. The result is built with the caller's own operators as the nominal value plus the sum of gradient-weighted deviations (`arg - nominal`) from the C `_propagate` call. If the argument type has a `covariance(other)` method, the matching correlation matrix goes to C. Multi-field results (`*_l_moments`, `*_return_level_gradient`) are objects with an `unavailable` dict; an unavailable field is `None`. Near-limit results emit `NearLimitWarning`. An invalid `std_dev` raises `InvalidInputError` naming `std_dev`. Sample arrays reject uncertain elements with `TypeError`. The pyo3 module has no uncertain path yet.
