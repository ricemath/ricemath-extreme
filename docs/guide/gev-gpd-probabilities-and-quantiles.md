# Compute GEV and GPD densities, probabilities and quantiles

Compute the density, cumulative probability (CDF), exceedance probability (survival function) or quantile of a generalized extreme value (GEV: Gumbel, Fréchet, Weibull types) or generalized Pareto (GPD) distribution with `gev_pdf`, `gev_cdf`, `gev_sf`, `gev_quantile` and their `gpd_` twins. Values keep your data unit; probabilities and the shape `xi` (Coles convention) have no unit.

## Compute an exceedance probability and a quantile

Run inside a function that returns `Result<(), ricemath_extreme::Error>`.

```rust
use ricemath_extreme::{gev_quantile, gev_sf, gpd_quantile, gpd_sf};
// GEV of annual maximum water level in metres.
let (loc, scale, shape) = (3.0_f64, 0.5, 0.1);
let p_exceed = gev_sf(5.0, loc, scale, shape)?; // P(X > 5 m)
let q99 = gev_quantile(0.99, loc, scale, shape)?; // metres
println!("P(X > 5 m) = {p_exceed}, 0.99 quantile = {q99} m");
// GPD of values above a threshold of 10 mm (loc is the threshold).
let tail = gpd_sf(15.0_f64, 10.0, 2.0, 0.1)?;
let median = gpd_quantile(0.5_f64, 10.0, 2.0, 0.1)?; // mm
println!("P(Y > 15 mm | Y > 10 mm) = {tail}, median = {median} mm");
```

`gev_ln_pdf` and `gpd_ln_pdf` give log densities; `gev_pdf` and `gpd_pdf` give densities in 1/unit.

## Check the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `x` | data unit | finite | `InvalidInput` if not finite |
| `p` | none (not a percentage) | `[0, 1]` | `InvalidInput` |
| `loc` (GPD: threshold) | data unit | finite | `InvalidInput` |
| `scale` | data unit | finite, `> 0` | `InvalidInput` |
| `shape` | none | finite | `InvalidInput` |

The support is `1 + xi z > 0` with `z = (x - loc) / scale`; the GPD also needs `z >= 0`. Outside it, densities are 0, CDF and survival are 0 or 1, and log densities return `NoValue`.

## Handle errors

All functions return `Result<_, Error>`. `InvalidInput { name, reason }` names the first bad argument. `NoValue` means no finite result: an unbounded end (`quantile(0)` needs `shape > 0` for a finite GEV lower end; `quantile(1)` needs `shape < 0`), a log density outside the support, or a non-finite computation. `Error` is non-exhaustive, so keep a wildcard arm.

## Accuracy

From the [validation report](../validation-report.json): `worst` is the largest error divided by machine epsilon times the condition scale; the bound is `k`. These are fixture results, not bounds for every input.

| Function | f64 worst | f32 worst | k |
|---|---|---|---|
| `gev_pdf` | 1.78 | 2.08 | 16 |
| `gev_ln_pdf` | 0.676 | 0.873 | 16 |
| `gev_cdf` | 0.648 | 0.518 | 16 |
| `gev_sf` | 0.715 | 0.347 | 16 |
| `gev_quantile` | 0.489 | 0.354 | 16 |
| `gpd_pdf` | 1.22 | 1.27 | 16 |
| `gpd_ln_pdf` | 0.811 | 0.430 | 16 |
| `gpd_cdf` | 0.459 | 0.380 | 16 |
| `gpd_sf` | 0.488 | 0.314 | 16 |
| `gpd_quantile` | 0.259 | 0.222 | 16 |

## Avoid pitfalls

- scipy `genextreme` uses `c = -xi`; `genpareto` uses `c = xi`.
- In the upper tail call the `sf` function, not `1 - cdf`. In `f32` a probability close to 1 rounds to 1.
- Use one unit for `x`, `loc` and `scale`. Changing units changes densities.
- For the GPD, pass observations in original units, not excesses already shifted by the threshold.

## Related

[Return levels](return-levels-from-return-periods.md) · [Moments and L-moments](moments-and-l-moments.md) · [Fit parameters](fit-gev-gpd-parameters.md) · `gev_log_likelihood`, `gpd_log_likelihood`
