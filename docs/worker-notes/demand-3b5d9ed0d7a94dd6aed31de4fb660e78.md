Plan: list C _u/_propagate functions, compare with cobol/, add missing -U entries + coverage test.
Missing in cobol MEASURED: l_kurtosis, return_period, l_moments(3 out), return_level_gradient(3 out) x gev/gpd. Plan: extend gen.py, gen, add coverage test in tests/cobol_uncertainty.rs
gen.py extended with 9 functions; uncertain.cob rows per output; next: scenarios, rust tests, coverage test, README
- 2026-12-25T06:46:13Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: cobol/copy/rmuncert.cpy, cobol/test/udispatch.cob, cobol/test/uncertain.cob, cobol/tools/gen.py, docs/worker-notes/demand-3b5d9ed0d7a94dd6aed31de4fb660e78.md, tests/cobol_uncertainty.rs.
tests pass (5); remaining: README/docs, CHANGELOG, gate
