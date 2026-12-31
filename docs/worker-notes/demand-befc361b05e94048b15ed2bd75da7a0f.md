Implement the assigned eleven modules' generated number forms and complete their manifests.
Preserve existing functions and fixtures; adjust only generated-form readers where needed.
Run focused Rust tests and the relevant generation, documentation, and lint checks.
The full gate is reserved for the factory by the session rules.
Generated eleven modules; filled all examples and missing uncertainty reasons, selected four exact GPD formulas, and added root exports. Generator check passes; library tests compiling.
Library tests pass: 104/104, including all 51 generated examples. Updated page readers to exclude only names declared in generated sources; existing handwritten function checks remain.
Workspace clippy passes. Added successful-result checks for all generated examples and exact-form integer-width tests; adjusted rustdoc and signature readers to leave generated forms to their generator.
