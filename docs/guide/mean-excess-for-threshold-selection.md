# Compute mean excess (mean residual life) to assess a threshold

For peaks-over-threshold analysis, `mean_excess` gives the sample mean of `x - threshold` over the values above the threshold. Computed over several thresholds it is the mean residual life plot; if a GPD fits, the plot is close to a straight line. `gpd_mean_excess` gives the model value `(scale + xi (level - threshold)) / (1 - xi)`. Both are in the data unit.

## Compute mean excess over several thresholds

Run inside a function that returns `Result<(), ricemath_extreme::Error>`.

```rust
use ricemath_extreme::{gpd_mean_excess, mean_excess};
// Daily rainfall in mm, any order.
let data = [3.0_f64, 12.5, 7.0, 21.0, 9.5, 15.0, 11.0, 30.0, 5.5, 13.5];
for threshold in [8.0, 10.0, 12.0] {
    let excess = mean_excess(&data, threshold)?;
    println!("threshold {threshold} mm: sample mean excess {excess} mm");
}
// Model line for a GPD fitted over 10 mm with scale 6 mm and shape 0.1.
let model = gpd_mean_excess(12.0_f64, 10.0, 6.0, 0.1)?;
println!("GPD mean excess over 12 mm: {model} mm");
```

## Check the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `data` | data unit | at least 1 finite value, any order | `InvalidInput` |
| `threshold` | data unit | finite; for `mean_excess` some value above it | not finite: `InvalidInput`; none above: `NoValue` |
| `level` (GPD) | data unit | finite, `>= threshold`, below the upper end | below threshold: `InvalidInput`; at the end: `NoValue` |
| `scale` (GPD) | data unit | finite, `> 0` | `InvalidInput` |
| `shape` (GPD) | none | finite, `< 1` | `>= 1`: `NoValue` |

Argument order: `gpd_mean_excess(level, threshold, scale, shape)`.

## Handle errors

`InvalidInput { name, reason }` names the bad argument. `NoValue` means no value lies above the threshold, the model mean excess is infinite (`shape >= 1`), `level` is at or above the upper end (`shape < 0`), or the result is not finite. In a threshold loop, match on `NoValue` to stop at the top of the data. `Error` is non-exhaustive.

## Accuracy

From the [validation report](../validation-report.json): `worst` is the largest error divided by machine epsilon times the condition scale; the bound is `k`. These are fixture results, not bounds for every input.

| Function | f64 worst | f32 worst | k |
|---|---|---|---|
| `mean_excess` | 0.00 | 0.680 | 64 |
| `gpd_mean_excess` | 0.500 | 0.198 | 16 |

## Avoid pitfalls

- Only values strictly above the threshold count.
- Few values above a high threshold give a noisy mean; the function does not report the count.
- The sample sum runs in data order; in `f32` the count of exceedances is a float.
- Mean excess is a diagnostic. Choosing the threshold stays with you.
- `gpd_mean_excess` at `level = threshold` is the GPD mean minus the threshold.

## Related

[Fit a GPD](fit-gev-gpd-parameters.md) · [Return levels from exceedances](return-levels-from-return-periods.md) · [Means and variances](moments-and-l-moments.md)
