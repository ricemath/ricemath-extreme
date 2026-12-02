Implement the caller-owned C error details in capi/src/lib.rs and document the boundary rules in AGENTS.md.
Read the plan, provenance, core errors and existing boundary before changing behavior.
Add failing Rust tests first, then implement Fault, run/finish and the last detail argument.
Run the focused C crate tests, no_std check and repository gate; preserve existing codes and output behavior.
Read the existing C exports and core Error variants; tests will cover layout, both precisions, null details, reuse, truncation, panic and independent threads before implementation.
Added the new tests first and confirmed the base fails to compile for the missing error detail type and trailing arguments; implementing the boundary helpers next.
Implemented the shared detail layout, compact Fault conversion, UTF-8 copying and run/finish boundary; all 18 C crate tests pass in 0.00s. Checking no_std and the full gate next.
The gate found safety comments separated from unsafe blocks by rustfmt; corrected placement. The host no_std check exposes the existing final-library panic handler/runtime limitation; checking an allocation-free validation route within scope.
Clippy now passes without lint exceptions. The installed bare-metal target provides the existing no_std panic policy, so validation uses CARGO_BUILD_TARGET=thumbv7em-none-eabihf rather than adding a hosted std dependency or changing panic handling.
The no-default-features C crate check passed for thumbv7em-none-eabihf (unsupported cdylib omitted by rustc). Workspace tests and all 18 boundary tests pass; the gate is completing documentation and no_std checks.
Finished: all requested source, tests and documentation are written; 18 C tests pass, the bare-metal no_std check passes, and tools/gate.sh exits 0 with last line GATE GREEN. The unqualified host C crate no_std check retains the base panic-handler/unwinding limitation. No git writes, pushes or publishing performed.
