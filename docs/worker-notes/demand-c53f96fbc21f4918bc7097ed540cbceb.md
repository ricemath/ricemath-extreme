Repair the extremal-index generator post-check findings.
Inspect current code and keep the estimator behavior and generated data stable.
Reduce function count and generator complexity; fix TSV row typing.
Run focused Rust tests, generator checks, and the project gate.
Flattened generator iteration, serialized mixed TSV fields, and removed two wrapper functions; checking lint and output stability next.
Ruff, Pyright, and focused Rust tests pass; regenerated both data files unchanged. Gate found rustfmt layout; formatted the test and will rerun.
Full project gate ended GATE GREEN, including std/no_std tests and microcontroller build. Complexity tool absent from PATH; checking existing offline cache before final verification.
Kept all property assertions in the replay test, bringing the task to eight named functions; replaced nested validation expressions with explicit branches.
Final verification: Pyright and Ruff pass; regenerated f32/f64 TSV hashes match the originals; final gate ends GATE GREEN. Eight named task functions remain. Complexipy could not run because it is unavailable offline. Work complete.
