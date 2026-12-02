Implement runs declustering and extremal-index estimators within the assigned paths.
Start with failing Rust tests; generate independent rational and loop reference routes.
Check f32/f64 replay, properties, input errors, then run the project gate.
Initial tests fail: public estimator imports and generated data are absent; correcting test quoting before baseline rerun.
Generated exact-rational and independent-loop references; clean baseline fails only on missing API. Implemented all three functions and spec; checking replay next.
Focused tests pass for both types. Gate found one test semicolon lint; fixed. Packed generated records to keep the row below 400 added lines.
Spec checker and clippy pass. Gate flags new generator lint; inspecting and fixing only the new generator.
Corrected generator pairwise and line-length lint; exact replay counts are 38 cases per function and type, including errors.
Full gate reached GATE GREEN, including std/no_std tests, docs, and microcontroller build. Tightened assertion formatting to keep the complete row below 400 lines; final gate follows.
Complete: final gate ends GATE GREEN; f32/f64 replay and properties, std/no_std suites, docs, lint, and thumbv7em build pass. Changes remain in the six task paths plus this required note.
