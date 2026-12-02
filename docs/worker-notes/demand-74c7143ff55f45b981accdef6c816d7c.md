Continue the retained r-largest and point-process implementation.
Reproduce the reported lint-baseline mismatch and fix only the permitted generator if possible.
Preserve likelihood behavior and acceptance criteria; run focused Rust tests and the project gate.
Focused Rust tests pass (6/6). Reproduced C901 and ANN001 in the generator; extracted error cases and annotated rounding inputs without changing fixture values or lint baselines.
Generator Ruff check passes. Gate lint standard and Python lint now pass with the existing baseline; full Rust and no_std checks are running.
Full gate exits 0 and ends GATE GREEN, including no_std and microcontroller builds. A supplementary generator comparison found a retained-fixture mismatch; checking whether it is only generation metadata before finishing.
