Implement the Python part 2 bindings through the existing ctypes factory.
Read the plan and provenance first; preserve the existing API and generated fixture rules.
Add focused return-bit and error-detail coverage, adding missing C exports only as authorized.
Run the Python checks and full project gate; record outcomes and remaining issues here.
Inspected the ctypes factory and C generator: eleven exports and three argument shapes are missing; the current gate has no Python package step. Added the first failing Python test before implementation.
The initial sample test failed as expected. Added missing C exports and Python table entries; now checking result conversion and collecting direct Rust core bit patterns for both widths.
Implemented L-moment dataclasses, covariance validation, separate gradient pointers, integer counts and matching stubs. Fixed a C wrapper parameter shadowing the boundary runner; recording core results next.
The first binding tests now pass. The native bit recorder needs the same Rust toolchain as cargo; checking toolchain paths before generating the full parameterized tests.
Added C smoke checks and documentation for the twelve appended exports, adjusted the wasm export-count assertion, and added Python lint/format/pytest gate steps. Recording bits with a temporary Cargo driver because standalone rustc could not locate Cargo dependencies.
The full bit-test source is now generated from direct Rust calls, including integer cluster results. Full gate started; reviewing focused failures and gate diagnostics next.
