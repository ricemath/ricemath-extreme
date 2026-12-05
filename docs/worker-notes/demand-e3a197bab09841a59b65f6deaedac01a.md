This attempt addresses the 436-line budget finding in the MATLAB documentation row.
Inspect the existing package builder, example, and tests; preserve their behavior while removing repetition.
Keep all changes within the task paths and this required notes file.
Run focused MATLAB checks and the declared project gate before handing back.
Focused Octave documentation and package tests pass, including the altered-output diagnostic and isolated installation; condensed guide prose while preserving the API table and executable blocks.
Reduced the task files from 436 to 385 lines by consolidating repeated setup instructions and tightening prose; runtime code and all tests remain unchanged. Full gate is running.
The gate has passed Rust, Python, C, Go, WebAssembly, Perl and MATLAB lint checks; its Octave stage has passed the documentation tests. Final task count is 385/400 lines (202 MATLAB/package lines).
All MATLAB tests pass; replay checked 15429 rows with zero differences. The full gate exits 1 at existing XLL misc-include-cleaner size_t errors in excel-xll/src/xll.c and excel-xll/tests/harness.c, both outside this task's allowed paths.
Finished the budget fix at 385 task lines (394 including these notes); retained all API rows, checked example and package tests. No protected files or git metadata were changed.
