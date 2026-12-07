Restore L-kurtosis accuracy at the two fresh F3 interior shapes.
Read the plan, provenance, implementation, and independent fixture test rules first.
Enable and reproduce the regressions before improving numerical evaluation.
Preserve oracle values and bounds; validate focused Rust tests and the full project gate.
Enabled the two F3 regressions; inspecting their original bounds and the canceling exponential numerator before selecting a stable series evaluation.
Confirmed both original F3 failures. Extended the numerator Taylor expansion through degree 23 across |shape| <= 1; added continuity and existence-boundary properties for both numeric types.
All 12 focused L-kurtosis and fresh-verification tests pass, including both enabled F3 regressions with unchanged bounds; full gate started.
