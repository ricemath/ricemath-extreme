# Compute mean excess to assess a threshold

Compute sample mean excess (mean residual life) with `mean_excess`, or generalized Pareto (GPD) mean excess with `gpd_mean_excess`, in the unit of your data, to assess a peaks-over-threshold model.

## Compare sample mean residual life with a GPD model

In a function returning `Result<(), ricemath_extreme::Error>`:

```rust
use ricemath_extreme::{Error, gpd_mean_excess, mean_excess};
// Rainfall observations in mm, in any order and in their original units.
let data = [16.0_f64, 8.0, 24.0, 10.0, 12.0];
for threshold in [10.0, 12.0, 16.0] {
    let sample = mean_excess(&data, threshold)?; // mm above this threshold
    let model = gpd_mean_excess(threshold, 10.0, 5.0, 0.1)?; // mm above this level
    println!("threshold {threshold} mm: sample {sample} mm, model {model} mm");
    assert!(sample > 0.0 && model > 0.0);
}
// A threshold equal to the sample maximum leaves no strict exceedances.
assert!(matches!(
    mean_excess(&data, 24.0),
    Err(Error::NoValue { .. })
));
```

The model parameters here are illustrative; [fit a GPD](fit-gev-gpd-parameters.md) to obtain parameters for your data. Repeat the sample calculation across candidate thresholds to form a mean residual life plot. The GPD model gives a straight line where its mean exists; threshold choice stays with you.

## Check the inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `data` (sample) | data unit | at least 1 finite value, any order | `InvalidInput` |
| `threshold` | data unit | finite | `InvalidInput` |
| `level` (GPD) | data unit | finite, `>= threshold` | `InvalidInput` |
| `scale` (GPD) | data unit | finite, `> 0` | `InvalidInput` |
| `shape` (GPD) | none | finite, `< 1` for a finite mean | non-finite: `InvalidInput`; `>= 1`: `NoValue` |

For negative shape, the GPD level must also be below `threshold - scale / shape`; at or above this upper endpoint the result is `NoValue`. Sample values at or below the sample threshold are excluded.

## Handle errors

- `InvalidInput { name, reason }`: empty or non-finite data, a non-finite argument, a nonpositive scale, or a GPD level below the model threshold.
- `NoValue`: no sample value strictly above the threshold, GPD shape `>= 1`, a level at or above a finite upper endpoint, or a non-finite result.
- `Error` is non-exhaustive: keep a wildcard arm when matching it exhaustively.

## Accuracy

From the [validation report](../validation-report.json): `worst` is the largest absolute oracle error divided by the product of machine epsilon and the condition scale. Each fixture sets its bound `k`. These are fixture results, not error bounds for every input.

| Function | f64 worst | f32 worst | k |
|---|---|---|---|
| `mean_excess` | 0.00 | 0.680 | 64 |
| `gpd_mean_excess` | 0.500 | 0.198 | 16 |

The sample calculation has a numpy comparison (route X). GPD mean excess uses the independent oracle route S instead; see the [spec](../../spec/threshold.yaml) and [validation plan](../../PLAN.md#sources-and-validation-routes).

## Avoid pitfalls

- Pass original observations, not excesses with the threshold already subtracted.
- The returned excess excludes the threshold or level; it is not the mean observation.
- In `gpd_mean_excess`, `threshold` is the fixed model threshold and `level` is the level being assessed.
- The theoretical mean excess rises with level for positive shape, is constant for zero shape, and falls for negative shape within support.
- This diagnostic does not select a threshold automatically.

## Related

[Fit GPD parameters](fit-gev-gpd-parameters.md) · [Compute return levels](return-levels-from-return-periods.md) · [Compute distribution means](moments-and-l-moments.md) · [Guide index](index.md)
