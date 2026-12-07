Restore L-kurtosis accuracy at the two fresh F3 interior shapes.
Read the plan, provenance, implementation, and independent fixture test rules first.
Enable and reproduce the regressions before improving numerical evaluation.
Preserve oracle values and bounds; validate focused Rust tests and the full project gate.
Enabled the two F3 regressions; inspecting their original bounds and the canceling exponential numerator before selecting a stable series evaluation.
Confirmed both original F3 failures. Extended the numerator Taylor expansion through degree 23 across |shape| <= 1; added continuity and existence-boundary properties for both numeric types.
All 12 focused L-kurtosis and fresh-verification tests pass, including both enabled F3 regressions with unchanged bounds; full gate started.
- 2026-12-07T01:58:11Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-0f36f54e2e5b4d8b924a04b3afdda13a.md, spec/l_kurtosis.yaml, src/lmoments.rs, tests/l_kurtosis.rs, tests/sverif.rs.
Gate prerequisite, provenance, spec, formatting, clippy, and language lint checks passed; workspace test builds are in progress.
Workspace tests and unchanged validation-report comparison passed, including core, C, and WebAssembly wrappers; gate continues through no_std and platform checks.
Full gate passed core/no_std/platform checks but failed two Python binding tests freezing old L-kurtosis bits at shape 0.2. Their expected bits are outside the authorized paths; investigating the reference generation before deciding whether owner scope is required.
Stopped at the scope boundary: numerical implementation, enabled F3 regressions, and Rust edge tests are complete; gate is blocked by two historical bit expectations in protected python/tests/test_part2.py:26. Wrote NEEDS_OWNER.json recommending permission to refresh only those expectations from a direct Rust core run; no oracle values, bounds, or gate checks were changed.
