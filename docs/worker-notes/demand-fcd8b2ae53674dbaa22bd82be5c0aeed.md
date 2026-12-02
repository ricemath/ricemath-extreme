Implement the caller-owned C error details in capi/src/lib.rs and document the boundary rules in AGENTS.md.
Read the plan, provenance, core errors and existing boundary before changing behavior.
Add failing Rust tests first, then implement Fault, run/finish and the last detail argument.
Run the focused C crate tests, no_std check and repository gate; preserve existing codes and output behavior.
Read the existing C exports and core Error variants; tests will cover layout, both precisions, null details, reuse, truncation, panic and independent threads before implementation.
Added the new tests first and confirmed the base fails to compile for the missing error detail type and trailing arguments; implementing the boundary helpers next.
