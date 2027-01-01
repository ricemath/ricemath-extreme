Review gate scope task: inspect the repository rules and existing selector.
Add regression coverage for language, Rust-test, documentation and unknown paths.
Update only review selection behavior; retain the complete merge gate.
Run the selector self-test and focused Rust integration tests, not the whole gate.
Found the selector and existing Rust wrapper; support paths and tests-only changes currently select the whole gate. Implementing the supplied behavior directly from the task rules without an unavailable external checkout.
