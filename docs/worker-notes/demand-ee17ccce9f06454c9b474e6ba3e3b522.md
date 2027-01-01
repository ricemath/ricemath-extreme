Review gate scope task: inspect the repository rules and existing selector.
Add regression coverage for language, Rust-test, documentation and unknown paths.
Update only review selection behavior; retain the complete merge gate.
Run the selector self-test and focused Rust integration tests, not the whole gate.
Found the selector and existing Rust wrapper; support paths and tests-only changes currently select the whole gate. Implementing the supplied behavior directly from the task rules without an unavailable external checkout.
Added five Rust regression scenarios; the base fails support-path, tests-only and documentation coverage. The initial implementation now passes those; checking dependency expectations and extending the built-in self-test next.
Path ownership now recognizes language support files and neutral pages; tests-only selection retains Rust checks. Preserved the existing NEEDS mapping and dependency behavior; expanded --self-test to exercise real gate titles and fallback cases.
All six focused Rust tests pass in about 12 seconds; selector self-test and Ruff pass. mw-test cannot run this Rust target because it sends --collect-only to Cargo; direct offline locked Cargo test succeeded. Reviewing the final diff and focused lint checks next.
Checked actual generated selections without executing them: PHP keeps 33 top-level steps and only PHP binding steps; tests-only keeps 40 and no binding steps. Removed the blanket exclusion of checks for all bindings so repository-wide checks remain selected.
Focused lint found unnecessary Rust raw-string hashes; corrected them without lint exceptions. The selector self-test and Rust regressions pass after preserving repository-wide checks; final Clippy, formatting, parts and user-text checks are in progress.
Complete: six focused Rust tests pass (12 seconds), selector self-test reports ok, Ruff and focused Clippy pass, and formatting, lint-standard/self-test, parts and user-text checks pass. Whole gate was not run per session instructions; merge-gate script is unchanged.
