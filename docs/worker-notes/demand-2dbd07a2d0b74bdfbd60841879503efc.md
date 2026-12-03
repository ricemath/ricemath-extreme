This row adds tests for the forty reported threshold and maximum-likelihood mutants.
I will use exact boundary cases and existing reference fixtures, with private helper tests where needed.
Production code and generated fixtures remain unchanged; surviving equivalent mutants will be documented.
Focused Rust tests, mutation checks where available, and the project gate will validate the change.
Baseline mutation run started (609 mutants); empty CodeGraph index required direct source reads.
Added strict-threshold, unclamped-interval, overflow and private derivative tests; focused test compilation started.
Corrected exact gap calculations after failing focused tests; using sum overflow to exercise unusable GPD starts.
Seven integration regressions and four private helper tests now pass; clippy and baseline mutation run remain in progress.
Added strict series-switch tests using one-ulp changes to the cached ratio, avoiding copied derivative formulas.
Focused mutation selection contains 39 candidates; checking moved GPD validation locations and equivalents while gate runs.
Added exact error-reason assertions and nonzero-shape curvature; these distinguish redundant-looking guards with different public error details.
