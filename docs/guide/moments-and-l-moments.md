# Compute means, variances and L-moments of extreme value data and distributions

Compute the mean and variance of a GEV or GPD distribution, or its L-moments (Hosking: L-location `l1`, L-scale `l2`, `l3`, L-skewness `t3`), or the unbiased sample L-moments of your data from probability-weighted moments. `l1`, `l2`, `l3` keep the data unit; variance has the unit squared; `t3` has no unit.

## Compare sample L-moments with distribution L-moments

Run inside a function that returns `Result<(), ricemath_extreme::Error>`.

```rust
use ricemath_extreme::{gev_l_moments, gev_mean, gev_variance, sample_l_moments};
// Annual maximum rainfall in mm; the data must be sorted ascending.
let mut data = [61.0_f64, 48.0, 90.0, 55.0, 72.0, 66.0, 120.0, 52.0];
data.sort_unstable_by(f64::total_cmp);
let sample = sample_l_moments(&data)?;
println!(
    "sample l1 = {} mm, l2 = {} mm, t3 = {}",
    sample.l1, sample.l2, sample.t3
);
let (loc, scale, shape) = (60.0, 12.0, 0.1);
let model = gev_l_moments(loc, scale, shape)?;
println!(
    "model l1 = {} mm, l2 = {} mm, t3 = {}",
    model.l1, model.l2, model.t3
);
let mean = gev_mean(loc, scale, shape)?; // mm
let variance = gev_variance(loc, scale, shape)?; // mm squared
println!("mean = {mean} mm, variance = {variance} mm^2");
```

The GPD functions are `gpd_mean`, `gpd_variance` and `gpd_l_moments`.

## Check the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `data` | data unit | at least 3 finite values, sorted ascending | `InvalidInput`; all equal: `NoValue` |
| `loc` (GPD: threshold) | data unit | finite | `InvalidInput` |
| `scale` | data unit | finite, `> 0` | `InvalidInput` |
| `shape` for mean and L-moments | none | finite, `< 1` | `>= 1`: `NoValue` |
| `shape` for variance | none | finite, `< 1/2` | `>= 1/2`: `NoValue` |

## Handle errors

`InvalidInput { name, reason }` reports a bad argument, including unsorted data. `NoValue` reports a divergent moment, constant data (`l2 = 0`, so `t3` has no value) or a non-finite result. `Error` is non-exhaustive.

## Accuracy

From the [validation report](../validation-report.json): `worst` is the largest error divided by machine epsilon times the condition scale; the bound is `k`. These are fixture results, not bounds for every input.

| Function | f64 worst | f32 worst | k |
|---|---|---|---|
| `gev_mean` | 0.776 | 0.499 | 64 |
| `gev_variance` | 0.680 | 0.443 | 64 |
| `gpd_mean` | 0.400 | 0.183 | 16 |
| `gpd_variance` | 0.565 | 0.472 | 16 |
| `gev_l_moments` | 32.4 | 8.51 | 128 |
| `gpd_l_moments` | 0.977 | 0.472 | 16 |
| `sample_l_moments` | 1.53 | 0.819 | 64 |

The GEV L-skewness passes zero near `xi = -0.3`, which is why `gev_l_moments` has a wider bound.

## Avoid pitfalls

- `l2` is not the variance or the standard deviation; `t3` is not the ordinary skewness.
- `sample_l_moments` does not sort. Sort a copy first; the crate allocates nothing.
- In `f32`, integer counts are exact only below `2^24` values.
- A mean can exist when the variance does not (`1/2 <= shape < 1`).

## Related

[Fit parameters with PWM](fit-gev-gpd-parameters.md) · [Probabilities and quantiles](gev-gpd-probabilities-and-quantiles.md) · [Mean excess](mean-excess-for-threshold-selection.md)
