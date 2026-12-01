# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the versions of the fixture
header). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (the closed form of each function in mpmath at 60 digits, the sample L-moments in exact rationals, the PWM shape by bisection, the maximum likelihood estimate by a damped Newton iteration on the score) and the helpers of route S. |
| `gen_fixtures.py` | The grids, the samples, the input error rows, route S (derivatives, inverse Newton steps, quantile integrals, U-statistics, a second solve), route X (scipy.stats and numpy in float64), the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv`, `samples.tsv`, `src/generated/consts.rs` and `MANIFEST`. It stops when routes O and S differ or when a row cannot be computed. |

Run from the repository root (about 2 minutes with 8 processes):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until
the generator is run again. Function rows do not run it and do not edit this directory.

Use `--density K` (a positive integer, default 1) for K paired refinements of every grid and K deterministic samples per original sample, preserving the original rows and tolerance rules.
For K greater than 1, `--out DIR` is required and must be outside `tests/fixtures/`; for example, `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --procs 2 --density 10 --out /tmp/extreme-dense` writes density-labelled fixtures there without changing method constants.
