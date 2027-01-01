Will inspect the retained package and language-page review failures in the current implementation.
Will preserve the existing uncertainty forms and acceptance criteria, changing only remaining defects.
Will run focused tests and relevant gate steps; the factory runs the complete gate after this session.
Reproduced the Wasm README section-order failure. Moved the existing Rust-only measured-sample table into Functions as a subsection, preserving its reasons and the footer.
The corrected Wasm section-order check passes; full README examples need the packaged Wasm binary, so staging it offline. Verifying repository index, uncertainty arithmetic, and required Rust documentation tests next.
Found the same misplaced table in Go and C pages; moved those existing tables into Functions too. The package-only index test is already excluded in Cargo.toml; checking its focused tests. mw-test needs --full here to avoid passing Python collection flags to Cargo.
Offline Wasm build and npm staging passed. Bibliography (58 functions), all user-page checks, and number-form indexes pass. Running every Wasm README example and focused Go documentation tests.
All six focused Rust test binaries passed, including the 19-function coverage index, analytic uncertainty/bit-preservation tests, README tests and sverif. All four Wasm README tests, Go documentation tests, and the prior Python heading-order test passed. Cargo package listing excludes the repository-only index test as intended.
Rust formatting and all-target clippy passed. The first focused archive replay used a scratch folder under target, which Cargo treated as part of the outer workspace; retrying in the independent temporary folder used by the gate.
