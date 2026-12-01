# Fit GEV and GPD parameters with PWM (L-moments) or maximum likelihood

Estimate location, scale and shape of a generalized extreme value (GEV) distribution from block maxima, or scale and shape of a generalized Pareto distribution (GPD) from values over a known threshold. Methods: probability-weighted moments (Hosking, Wallis and Wood 1985 for GEV; Hosking and Wallis 1987 for GPD) and maximum likelihood (MLE).

## Fit block maxima and threshold exceedances

Run inside a function that returns `Result<(), ricemath_extreme::Error>`.

```rust
use ricemath_extreme::{gev_fit_mle, gev_fit_pwm, gpd_fit_mle, gpd_fit_pwm};
// Annual maximum river level in m, sorted ascending (PWM needs this).
let maxima = [2.1_f64, 2.4, 2.5, 2.8, 3.0, 3.1, 3.4, 3.9, 4.3, 5.2];
let pwm = gev_fit_pwm(&maxima)?;
let mle = gev_fit_mle(&maxima)?;
println!(
    "GEV PWM: loc {} m, scale {} m, shape {}",
    pwm.loc, pwm.scale, pwm.shape
);
println!(
    "GEV MLE: loc {} m, scale {} m, shape {}",
    mle.loc, mle.scale, mle.shape
);
// Rain above 10 mm, original values (not excesses), sorted ascending.
let peaks = [10.4_f64, 10.9, 11.5, 12.3, 13.1, 14.8, 17.0, 21.5];
let pwm = gpd_fit_pwm(&peaks, 10.0)?;
let mle = gpd_fit_mle(&peaks, 10.0)?;
println!("GPD PWM: scale {} mm, shape {}", pwm.scale, pwm.shape);
println!("GPD MLE: scale {} mm, shape {}", mle.scale, mle.shape);
```

The result is `Params { loc, scale, shape }`. For a GPD, `loc` is your threshold.

## Check the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `data` (PWM) | data unit | at least 3 finite values, sorted ascending | `InvalidInput` |
| `data` (MLE) | data unit | at least 3 finite values, any order | `InvalidInput`; all equal: `NoValue` |
| `threshold` (GPD) | data unit | finite, every value `>= threshold` | `InvalidInput` |

## Handle errors

- `InvalidInput { name, reason }`: bad or too little data, unsorted PWM data, or a value below the threshold.
- `NoValue`: constant data; PWM with L-scale not positive, no GEV shape in `[-20, 0.999]`, or GPD shape `>= 1`; MLE with an unusable start; a non-finite result.
- `NoConvergence`: an iterative solve did not meet its stop rule in its step limit. Do not use the parameters; check the data.

`Error` is non-exhaustive.

## Accuracy

From the [validation report](../validation-report.json): `worst` is the largest error divided by machine epsilon times the condition scale; the bound is `k`. The fits are checked on a small set of samples (the report gives the row counts); these are not bounds for every sample.

| Function | f64 worst | f32 worst | k |
|---|---|---|---|
| `gev_fit_pwm` | 1.53 | 1.48 | 256 |
| `gpd_fit_pwm` | 0.230 | 1.28 | 256 |
| `gev_fit_mle` | 0.797 | 0.673 | 1024 |
| `gpd_fit_mle` | 0.153 | 0.336 | 1024 |

This is agreement with the reference solution of each method, not the statistical error of the estimate.

## Avoid pitfalls

- Do not mix maxima from different block durations, or give threshold exceedances to a GEV fit.
- The shape follows Coles: scipy `genextreme` has `c = -shape`.
- `gev_fit_mle` starts from the PWM fit when the data are sorted and from Gumbel moments otherwise.
- For a small sample the two methods can differ much (compare the GPD shapes above).
- The crate does not choose the threshold for you.

## Related

[Return levels](return-levels-from-return-periods.md) · [L-moments](moments-and-l-moments.md) · [Mean excess](mean-excess-for-threshold-selection.md) · `gev_log_likelihood`, `gpd_log_likelihood` compare supplied parameters
