# ricemath_extreme (Ada)

`Ricemath_Extreme` is the Ada library for extreme-value distributions. It implements the same functions as the Rust library in native Ada 2022. The calls of `Ricemath_Extreme.Gev`, `Ricemath_Extreme.Gpd`, `Ricemath_Extreme.Moments`, `Ricemath_Extreme.Return_Level` and `Ricemath_Extreme.Threshold` (and the packages that they use) need the C library `libricemath_extreme_capi`; the other packages are native Ada. See [the Ada page](../docs/ada.md) for the link line.

## Build and test

```sh
bash ada/gate.sh
```

## Functions

- `Ricemath_Extreme.Gev`: GEV PDF, CDF, quantile, and return level.
- `Ricemath_Extreme.Gpd`: GPD PDF, CDF, quantile, and return level.
- `Ricemath_Extreme.Moments`: GEV and GPD moments and probability-weighted moments.
- `Ricemath_Extreme.Sample`: sample L-moments and PWM estimators.
- `Ricemath_Extreme.Likelihood`: GEV and GPD log-likelihood and MLE.
- `Ricemath_Extreme.Gpd_Mle`: GPD MLE, `Gpd_Profile_Log_Likelihood`, and `Gpd_Shape_Profile_Interval`.
- `Ricemath_Extreme.Return_Level`: `Gev_Return_Level_Variance`, `Gev_Return_Level_Interval`, `Gpd_Return_Level_Variance`, and `Gpd_Return_Level_Interval`.
- `Ricemath_Extreme.Threshold`: mean residual life and parameter stability.
- `Ricemath_Extreme.Uncertain`: uncertainty propagation (`_U` forms).
