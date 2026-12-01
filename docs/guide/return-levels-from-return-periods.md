# Compute return levels from return periods

A return level (for example the 100-year flood level or design wind speed) is the value exceeded with probability `1 / period` per block. Use `gev_return_level` for block maxima (generalized extreme value) and `gpd_return_level` for peaks over threshold (generalized Pareto; Coles calls it the m-observation return level). The result is in your data unit.

## Compute a 100-year level from annual maxima or from threshold exceedances

Run inside a function that returns `Result<(), ricemath_extreme::Error>`.

```rust
use ricemath_extreme::{gev_return_level, gpd_return_level};
// Annual maxima in m/s: one block is one year, so period counts years.
let annual = gev_return_level(100.0_f64, 25.0, 3.0, -0.1)?;
println!("100-year wind speed from block maxima: {annual} m/s");
// Daily values: period counts observations; rate is P(value > threshold).
let period = 100.0 * 365.25; // observations in 100 years
let rate = 0.02; // fraction of days above the threshold
let daily = gpd_return_level(period, rate, 20.0, 2.5, -0.1)?;
println!("100-year wind speed from exceedances: {daily} m/s");
```

## Check the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `period` (GEV) | blocks | finite, `> 1` | `InvalidInput` |
| `period` (GPD) | observations | finite, `> 0`, `period * rate >= 1` | `<= 0`: `InvalidInput`; product `< 1`: `NoValue` |
| `rate` (GPD) | none | `(0, 1]` | `InvalidInput` |
| `threshold`, `loc` | data unit | finite | `InvalidInput` |
| `scale` | data unit | finite, `> 0` | `InvalidInput` |
| `shape` | none | finite | `InvalidInput` |

Argument order: GEV `(period, loc, scale, shape)`; GPD `(period, rate, threshold, scale, shape)`.

## Handle errors

`InvalidInput { name, reason }` names the first bad argument, checked in argument order. `NoValue` means the result is not finite, or (GPD) `period * rate < 1`, where the level would lie below the threshold. When `period * rate = 1`, the level equals the threshold. `Error` is non-exhaustive.

## Accuracy

From the [validation report](../validation-report.json): `worst` is the largest error divided by machine epsilon times the condition scale; the bound is `k`. Fixtures use periods from `1 + 2^-20` to `1e8` and rates 1, 0.05 and 1e-3. These are fixture results, not bounds for every input.

| Function | f64 worst | f32 worst | k |
|---|---|---|---|
| `gev_return_level` | 0.558 | 0.395 | 16 |
| `gpd_return_level` | 0.784 | 0.344 | 16 |

These figures describe the arithmetic only, not the statistical uncertainty of your fitted parameters.

## Avoid pitfalls

- A "100-year" period is `100` for annual blocks, but about `36525` observations for daily data.
- Do not compute `gev_quantile(1 - 1 / period, ...)`: the subtraction rounds, most of all in `f32`. `gev_return_level` avoids it.
- `rate` is a probability per observation, not a count of events per year.
- The shape follows Coles: `xi > 0` is a heavy upper tail.

## Related

[Probabilities and quantiles](gev-gpd-probabilities-and-quantiles.md) (`gev_sf` checks a level) · [Fit parameters](fit-gev-gpd-parameters.md) · [Mean excess and threshold choice](mean-excess-for-threshold-selection.md)
