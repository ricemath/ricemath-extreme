# ricemath-extreme

Extreme value statistics in Rust for `f32` and `f64`: the generalized extreme value (GEV) and the
generalized Pareto (GPD) distributions (density, log density, distribution function, survival function,
quantile), return levels, the mean and the variance, sample and distribution L-moments, fits by
probability-weighted moments and by maximum likelihood, the log-likelihood and the mean excess.
`no_std`, no allocation, no unsafe code, results bit-identical on every platform (all transcendental math
through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the helpers for a shape near 0, the GEV distribution functions,
the moments, the sample L-moments, the oracle fixtures of every planned function and the gate. The SkyBuild
factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

The shape `xi` follows Coles (`xi > 0`: heavy upper tail; `xi = 0`: Gumbel and exponential). scipy's
`genextreme` uses `c = -xi`; its `genpareto` uses `c = xi`.

Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against scipy in float64 where scipy has the function, and by properties (`cdf + sf = 1`, quantile
round trips, continuity at shape 0, location and scale rules). Each tolerance comes from the condition of
the problem and is tight enough that the textbook forms fail for a shape near 0. There is no comparison
with another extreme value package or with printed examples yet.

```rust
use ricemath_extreme::{gev_cdf, gev_quantile};

// The 100-block return level of a GEV(loc 10, scale 2, shape 0.1) maximum.
let level = gev_quantile(0.99_f64, 10.0, 2.0, 0.1).unwrap();
let p = gev_cdf(level, 10.0, 2.0, 0.1).unwrap();
```

The crate is unit-neutral: `x`, `loc`, `scale`, a threshold and a return level are in the unit of the
data; probabilities, the shape, a return period and a rate have no unit.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
