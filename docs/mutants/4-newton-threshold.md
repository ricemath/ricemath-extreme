Previously uncaught: 19; killed by this row: 11; equivalent: 8.

Locations below use the original production line numbers, which are unchanged.
The tests inspect public error reasons, exact arithmetic and zero signs, and private
solver evaluation counts. Half-boundary references are algebraic identities, not
values copied from the implementation.

| Location | Mutation | Classification and checkable reason |
| --- | --- | --- |
| `gev.rs:160`, `gev_cdf` | `>` to `>=` | Equivalent: `checked` cannot return `None` for zero shape because the support product is zero for every finite standardized input. |
| `gev.rs:196`, `gev_sf` | `>` to `>=` | Equivalent: zero shape always reaches the `Some` arm after successful standardization, so the changed guard is never evaluated at equality. |
| `gev.rs:237`, `gev_quantile` | `>` to `>=` | Killed: zero shape must report the specific missing-lower-end reason rather than the generic nonfinite-result reason. |
| `gev.rs:244`, `gev_quantile` | `<` to `<=` | Killed: zero shape must report the specific missing-upper-end reason. |
| `gpd.rs:247`, `gpd_quantile` | `<` to `<=` | Killed: zero shape must report the specific missing-upper-end reason. |
| `likelihood.rs:274`, `ratio_derivatives` | `<` to `<=` | Killed: the exact half-boundary derivative identity distinguishes the rounded series and closed-form results. |
| `likelihood.rs:311:27`, `derivatives` | `||` to `&&` | Killed: a finite standardized input can have a nonfinite shape product, so that product must independently trigger the support-validation reason. |
| `likelihood.rs:311:45`, `derivatives` | `||` to `&&` | Killed: finite positive standardized input with overflowing shape product must report the support-validation reason. |
| `newton.rs:15`, `direction` | `>` to `>=` | Killed: tied positive pivots select different rows and give different signs for an exactly zero solution component. |
| `newton.rs:20`, `direction` | `||` to `&&` | Killed: a one-dimensional infinite pivot must return `None` rather than a finite zero direction. |
| `newton.rs:40`, `direction` | `+` to `*` | Equivalent: `skip(i * 1)` includes only one extra term, the finite diagonal multiplied by the still-zero `d[i]`, which adds zero to the initial zero accumulator. |
| `newton.rs:69`, `newton_max` | `>` to `>=` | Killed: zero slope at negative zero must use the gradient fallback and return positive zero. |
| `newton.rs:73`, `newton_max` | `+` to `*` | Killed: an objective of zero still permits a decrease of four epsilons under the eight-epsilon slack. |
| `return_level.rs:162`, `delta_h` | `<` to `<=` | Killed: at negative one half the identity `h = 4 - 6 / sqrt(e)` distinguishes the rounded evaluation paths. |
| `threshold.rs:109`, `intervals_extremal_index` | `+` to `-` | Equivalent: this sum is used only for gaps one or two and negating both appearances in the final product preserves its value. |
| `threshold.rs:110`, `intervals_extremal_index` | `*` to `+` | Equivalent: in the small-gap branch `gap + gap` is twice the gap, so the uncapped result is the mean gap, at least one, and both versions cap at one. |
| `threshold.rs:110`, `intervals_extremal_index` | `*` to `/` | Equivalent: in the small-gap branch every positive gap divided by itself is one, so the uncapped result is at least two and both versions cap at one. |
| `threshold.rs:111`, `intervals_extremal_index` | `+` to `-` | Equivalent: negating the shifted sum negates both factors of the final product and preserves the result. |
| `threshold.rs:126`, `intervals_extremal_index` | `||` to `&&` | Equivalent: no intervals makes both operands zero, while any interval makes the chosen denominator positive, including a positive product from a gap of at least three in the large-gap branch. |

The public regressions are in `tests/mutants_4_newton_threshold.rs`; private
regressions are in the test modules of `newton.rs`, `likelihood.rs`, and
`return_level.rs`. Production code and fixtures are unchanged.

Verification with cargo-mutants 27.1.0 selected exactly the 19 operators above
and ran the library tests plus the new integration test: 11 caught, 8 missed,
zero timeouts and zero unviable mutations. Every survivor is classified above.
The unrestricted six-file scan discovers 856 mutants; it was interrupted after
its passing baseline because it exceeds the session budget. The targeted run
verifies the reported 19, rather than claiming coverage of all 856 mutations.

The complete project gate passed with `XDG_CACHE_HOME` directed to `target/cache`;
it exited zero and ended with `GATE GREEN`. The new tests report runtimes below
five seconds in both default and no_std runs.
