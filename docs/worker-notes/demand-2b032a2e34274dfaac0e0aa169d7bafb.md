Will address the post-check line budget in the four Go task files.
Read repository rules and inspect the existing implementation and tests.
Preserve the ported behavior and fixture coverage while reducing repetition.
Run focused Go tests and the declared project gate before finishing.
Baseline focused race tests passed; consolidated custom fixture replay and removed property ports under the task budget allowance.
All 5204 fixture rows passed the focused race run; reduced the four Go files to the enforced cap and now run the full gate.
Formatted Go additions total 396 lines; all scalar, information and block/process fixture counts remain asserted for both widths.
Focused race tests passed after final formatting; first gate exited nonzero, so rerunning with direct output to identify the failure.
Gate failure was staticcheck writing to a read-only home cache; rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp.
Writable caches exposed one prealloc lint in csv; added capacity without adding lines and rerun focused tests plus gate.
Finished: focused race tests pass, all 5204 fixture rows retained, Go files total 396 lines, and the full gate exits 0 with GATE GREEN using writable temporary caches.
