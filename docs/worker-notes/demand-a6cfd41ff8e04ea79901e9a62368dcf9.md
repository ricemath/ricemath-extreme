Continue the existing gate implementation and resolve the missing prerequisite regression test.
Read the plan and gate before editing; preserve the task's scope and existing behavior.
Add focused Node tests for prerequisite failures and action pinning, then run the full gate.
Record validation results and any remaining environment limits here.

Update: added regression tests and reproduced failures for target isolation and remaining tool skips; removing skips and fixing the test sandbox next.

Update: removed every missing-tool skip; regression tests now use real shell utilities instead of PATH wrappers. Full gate remains blocked by the missing Windows Rust target.
