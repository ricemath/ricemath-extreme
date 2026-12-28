I will read PLAN.md and the relevant dependency declarations and uses.
I will update only current Rust crate dependency wording, preserving historical and non-Rust package claims.
I will run focused checks for wording and the changed Rust documentation scope, since the full gate exceeds the session budget.
Confirmed Cargo.toml declares libm and ricemath-core (aliased num_core); src/float.rs and src/uncertain.rs show their roles.
Updated the current README bullet and crate-level docs, and preserved the old release-history sentence.
Next I will review the diff and run focused checks for the documentation and unchanged manifest.
Focused check passed: cargo test --offline --locked --doc -j 2 (160 passed); final phrase, diff, and unchanged Cargo.toml/CHANGELOG checks passed.
