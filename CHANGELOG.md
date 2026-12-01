# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, `Params` and
  `LMoments`, and the helpers for a shape near 0 (`log1p_ratio`, `exprel`, the zeta series of
  `ln Gamma(1 + x) / x`).
- `gev_pdf`, `gev_ln_pdf`, `gev_cdf`, `gev_sf`, `gev_quantile`, `gev_mean`, `gev_variance`, `gpd_mean`,
  `gpd_variance` and `sample_l_moments`, with unit tests and the replay of every fixture row (f64 and
  f32).
- Stub modules and specs for the other 17 functions; fixtures for all of them with an mpmath oracle, an
  independent mpmath route and scipy values; fixture and spec checks in the gate.
