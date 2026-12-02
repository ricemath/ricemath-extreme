This attempt addresses the reported function-count budget in the extremal-index work.
I will inspect the existing implementation and reduce one redundant function without changing behavior.
I will run the focused Rust tests and the declared project gate, then record the outcome.
Inspection found nine functions in src/threshold.rs; the private log_moments helper is the removable ninth function.
The CodeGraph index returned no symbols, so I used direct reads without creating an index.
Removed log_moments; Hill now owns validation and the first moment, and the moment estimator reuses Hill.
Focused extremal-index and tail-index tests pass. The gate caught direct indexing; replaced it with checked access.
