# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py`; called for values, source not read |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the random samples of `samples.tsv` (PCG64) and route X of the mean excess; called for values, source not read |
| scipy (`scipy.stats.genextreme`, `genpareto`, `lmoment`) | 1.18.1 | BSD-3-Clause | documentation | route X values; called for values, source not read |
| Coles, S., An Introduction to Statistical Modeling of Extreme Values (2001) | as published | book (cite, no text copied) | text | named by the plan (row STAT-5) as the source; not read for the seed (`read: none`), not on the machine of the seed session |
| Hosking, J. R. M., papers on L-moments and PWM (1985, 1987, 1990) | as published | papers (cite, no text copied) | text | the L-moment and PWM estimators; not read for the seed (`read: none`) |

The oracle ran in a private Python environment (Python 3.14.4, scipy 1.18.1, mpmath 1.4.1, numpy 2.5.5).
The fixture header names these versions.

The Rust code is written new from the mathematical definitions (the GEV and GPD distribution functions,
their moments and L-moments, the unbiased probability-weighted moments, the PWM estimators and the
likelihood). No upstream code is ported. The stable forms of the seed and of the stub docs (`log1p_ratio`,
`exprel`, the zeta series of `ln Gamma(1 + x) / x`, the one-sign series of the GEV variance, the L-skewness
form `2 a(3) / a(2) - 3` with `a(c) = ln(c) exprel(xi ln c)`) were derived in the seed session from these
definitions and checked against the oracle.

scipy, numpy and mpmath were called for values only; their source code was not read. scipy uses `c = -xi`
for `genextreme` and `c = xi` for `genpareto`; the generator converts.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL, the R
packages `ismev`, `evd`, `extRemes` and `lmom`, the Python package `lmoments3`, and any other GPL or LGPL
code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library or of
Numerical Recipes while writing this repository. Nothing was downloaded.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
