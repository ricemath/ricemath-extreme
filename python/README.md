# pyrmathextreme

`pyrmathextreme` calculates extreme value statistics in Python.
It is for engineers and scientists who study rare high values, such as floods, wind speeds or loads.
It uses the generalized extreme value (GEV) distribution and the generalized Pareto distribution (GPD).
It fits them with Hosking probability-weighted moments (PWM, the L-moment method) or maximum likelihood.
It also gives return levels and their variances.

## Install

```sh
pip install pyrmathextreme
```

The package needs Python 3.11 or later.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux)
- macOS x86_64 and arm64
- Windows x64

A wheel has no runtime dependency. It uses only the Python standard library.
Each wheel holds a compiled pyo3 module and a `ctypes` layer with the C library.
The package uses the `ctypes` layer if it cannot import the compiled module.
`pyrmathextreme.BACKEND` is `"pyo3"` or `"ctypes"`.
Read the [install guide](https://github.com/ricemath/ricemath-extreme/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-extreme/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-extreme/blob/main/docs/python-notes.md).

## Example

This example calculates the 100-block return level of a GEV distribution.
If each block is one year, this is the 100-year level.

```python
import pyrmathextreme as rx

level = rx.gev_return_level(period=100, loc=10, scale=2, shape=0.1)
print(f"return level: {level:.6f}")
print(f"exceedance probability: {rx.gev_sf(level, loc=10, scale=2, shape=0.1):.6f}")
```

Output:

```text
return level: 21.681952
exceedance probability: 0.010000
```

## What you can calculate

Each function below also has an `_f32` form, for example `gev_cdf_f32`.

- Densities and probabilities: `gev_pdf`, `gev_ln_pdf`, `gev_cdf`, `gev_sf`, `gpd_pdf`, `gpd_ln_pdf`, `gpd_cdf`, `gpd_sf`.
- Quantiles: `gev_quantile`, `gpd_quantile`.
- Moments and L-moments: `gev_mean`, `gev_variance`, `gpd_mean`, `gpd_variance`, `gev_l_moments`, `gpd_l_moments`, `gev_l_kurtosis`, `gpd_l_kurtosis`, `sample_l_moments`.
- Parameter fits: `gev_fit_pwm`, `gpd_fit_pwm`, `gev_fit_mle`, `gpd_fit_mle`.
- Likelihoods: `gev_log_likelihood`, `gpd_log_likelihood`, `gev_r_largest_log_likelihood`, `point_process_log_likelihood`.
- Likelihood derivatives: `gev_score`, `gev_observed_information`, `gpd_score`, `gpd_observed_information`.
- Profile likelihood for the GPD shape: `gpd_profile_log_likelihood`, `gpd_shape_profile_interval`.
- GEV return levels: `gev_return_level`, `gev_return_level_gradient`, `gev_return_level_variance`, `gev_return_level_interval`, `gev_return_period`.
- GPD return levels: `gpd_return_level`, `gpd_return_level_gradient`, `gpd_return_level_variance`, `gpd_return_level_interval`, `gpd_return_period`.
- Threshold diagnostics: `mean_excess`, `gpd_mean_excess`.
- Clusters of exceedances: `runs_cluster_count`, `runs_extremal_index`, `intervals_extremal_index`.
- Tail estimators: `hill_estimator`, `moment_estimator`, `pickands_estimator`.

The shape follows Coles: a positive shape gives a heavy upper tail.
For comparisons, scipy `genextreme` uses `c = -shape` and `genpareto` uses `c = shape`.
Data, levels, locations, scales and thresholds have the unit of your data.
Probability, shape and rate have no unit.
GEV periods count blocks. GPD periods count observations.
The [Python document](https://github.com/ricemath/ricemath-extreme/blob/main/docs/python.md) gives all arguments and results.

## Errors and number types

All library errors are subclasses of `ExtremeError`:

- `InvalidInputError`: an input is not valid. It is also a `ValueError`.
- `NoValueError`: no finite result exists. It is also an `ArithmeticError`.
- `NoConvergenceError`: a solver reached its iteration limit. It is also an `ArithmeticError`.
- `NullPointerError`: a pointer was null. It is also a `ValueError`.
- `PanicError`: the library caught an internal error. It is also a `RuntimeError`.
- `UnknownError`: the error kind is not known. It is also a `RuntimeError`.

`LibraryNotFoundError` is an `OSError`. The import raises it if the C library is missing.
The package can also raise `TypeError` or `ValueError` for incorrect arguments.

Every numeric input must be finite. Scale must be positive.
Give numbers as `float` or `int`. Give data as a sequence of numbers.
PWM fits, sample L-moments and tail estimators need data in ascending order.
The runs and intervals estimators need data in time order.
Functions calculate in f64. The `_f32` forms round inputs and calculate in f32.
Results are Python `float` values; cluster counts are `int`.
Fits return `Params` and L-moment functions return `LMoments`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-extreme/blob/main/docs/validation-report.json) covers 27 functions of the Rust core.
It compares f64 and f32 results with reference values from mpmath at 60 digits.
Sample L-moments use exact rational arithmetic as the reference.
These are measured test results, not error bounds for all inputs.

## Rust core

The package calls the Rust crate [`ricemath-extreme`](https://crates.io/crates/ricemath-extreme).
The Python layers do no statistical arithmetic.

## Licence

`MIT OR Apache-2.0`
