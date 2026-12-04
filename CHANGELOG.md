# Changelog

## Unreleased

- Local Python ctypes package with f64 and f32 calls, fixture and thread replay, and a checked example in `docs/python.md` (not published; no wheel).

- Private WebAssembly module and JavaScript wrapper with f64 and f32 calls, fixture replay and a gate-checked Node example in `docs/wasm.md` (not published).

- C library `capi/` (static and shared library, no_std static library, stateless error codes, error details, generated header `capi/include/ricemath_extreme.h`, 31 functions in f64 and f32, not published).

## 0.1.0

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, `Params` and
  `LMoments`, and the helpers for a shape near 0 (`log1p_ratio`, `exprel`, the zeta series of
  `ln Gamma(1 + x) / x`).
- `gev_pdf`, `gev_ln_pdf`, `gev_cdf`, `gev_sf`, `gev_quantile`, `gev_mean`, `gev_variance`, `gpd_mean`,
  `gpd_variance` and `sample_l_moments`, with unit tests and the replay of every fixture row (f64 and
  f32).
- GPD distribution: `gpd_pdf`, `gpd_ln_pdf`, `gpd_cdf`, `gpd_sf`, `gpd_quantile`.
- Return levels: `gev_return_level`, `gpd_return_level`.
- Distribution L-moments: `gev_l_moments`, `gpd_l_moments`.
- PWM fits: `gev_fit_pwm`, `gpd_fit_pwm`.
- Log-likelihoods: `gev_log_likelihood`, `gpd_log_likelihood`.
- Mean excess: `mean_excess`, `gpd_mean_excess`.
- Maximum likelihood fits: `gpd_fit_mle`, `gev_fit_mle`.
- Crate-root re-exports for all 27 functions, with Rust fixture and property tests, independent mpmath
  validation routes and scipy values where available; fixture and spec checks in the gate.
- Gate-checked validation report, README function ranges and measured agreement, and owner release
  checklist. Version 0.1.0 retains `publish = false`; nothing is published.
