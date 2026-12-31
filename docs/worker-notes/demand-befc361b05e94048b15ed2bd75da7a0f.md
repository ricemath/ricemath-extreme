Implement the assigned eleven modules' generated number forms and complete their manifests.
Preserve existing functions and fixtures; adjust only generated-form readers where needed.
Run focused Rust tests and the relevant generation, documentation, and lint checks.
The full gate is reserved for the factory by the session rules.
Generated eleven modules; filled all examples and missing uncertainty reasons, selected four exact GPD formulas, and added root exports. Generator check passes; library tests compiling.
Library tests pass: 104/104, including all 51 generated examples. Updated page readers to exclude only names declared in generated sources; existing handwritten function checks remain.
Workspace clippy passes. Added successful-result checks for all generated examples and exact-form integer-width tests; adjusted rustdoc and signature readers to leave generated forms to their generator.
Focused tests exposed README-parser trailing empty names and fixture checker treating number forms as oracle constants. Fixed those readers, retained constant hashes, and reran PHP/Kotlin generators as requested.
Successful-result tests caught the documented constant-sample profile-interval example returning an error. Replaced its manifest example with the nonconstant MLE sample, then regenerated; existing module fixture tests passed so far.
Generation, fixture integrity, bibliography, specs, page checks, formatting, workspace clippy, ruff and lint-standard checks pass. Checking no_std and plain API pins next; no generator code or fixtures changed.
The first replacement profile sample still lacks a profile crossing at the documented critical value; selecting a successful example from the existing Rust profile tests. No implementation change needed.
No_std library tests pass (103). Profile example now uses a smaller positive deviance to obtain both crossings; running all expansion-module checks and final clippy. Changelog part added.
All 12 new tests pass, including the successful profile interval. Plain API signature and bit pins pass; all eleven modules' fixture replays and expansion-module tests pass. Final checks cover callers and rustdoc.
Caller tests pass (batch, edge inputs, properties, reexports, replay guards and measured forms). Added a rustdoc-reader regression proving handwritten *_ratio names remain checked. TSV empty final columns are generator output and retained.
Complete: eleven manifests and 51 ratio exports written, four exact formulas, native f32 paths preserved, no forms disabled. Focused Rust tests, no_std tests, rustdoc, fmt, workspace clippy, ruff, lint-standard and generation checks pass. F <<cut 45 chars by kit>>

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 21 bytes)
