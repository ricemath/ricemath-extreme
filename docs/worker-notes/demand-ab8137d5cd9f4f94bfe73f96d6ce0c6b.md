Implement the JavaScript wrapper, declarations, and Wasm documentation.
Read the ABI and preserve all core behavior; resolve function numbers from module names.
Verify with focused Node assertions, then run the declared project gate.
- 2026-12-03T10:38:37Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ab8137d5cd9f4f94bfe73f96d6ce0c6b.md.
Confirmed all 51 ABI calls and detail offsets; initial Node import fails because the wrapper is absent.
- 2026-12-03T10:40:08Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-ab8137d5cd9f4f94bfe73f96d6ce0c6b.md, wasm/js/extreme.js, wasm/js/package.json.
Added all 51 named members, raw named calls, typed result shapes, package metadata, and repeatable documentation checks.
Wasm release build succeeded; documented Node checks pass: core values 0.36787944117144233 and 1; errors and declaration members PASS.
All 102 named calls match raw module results; all load forms, memory growth, and frozen snapshots pass. Added these checks to the documentation.
Documented focused script passes in 469 ms, including proof that unknown names preserve the module result without calling it. Gate lint stages pass; Rust checks continue.
Gate workspace tests and documentation tests pass; no_std, C, and Go stages remain. No protected implementation files changed.
Gate Rust, no_std, rustdoc, and C checks pass, including 143 C smoke checks. Go gate checks are running.
Gate stopped at Go staticcheck because its default cache is read-only. Rerun the same gate with XDG_CACHE_HOME in writable temporary storage.
Rerun with writable cache passes wrapper lint and workspace tests; remaining gate checks continue.
- 2026-12-03T10:46:11Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-ab8137d5cd9f4f94bfe73f96d6ce0c6b.md, wasm/js/extreme.d.ts, wasm/js/extreme.js, wasm/js/package.json.
Writable cache resolved staticcheck; Go linters report zero issues. Gate race tests and cross builds remain.
- 2026-12-03T10:47:42Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-ab8137d5cd9f4f94bfe73f96d6ce0c6b.md, wasm/js/extreme.d.ts, wasm/js/extreme.js, wasm/js/package.json.
Go race tests and benchmarks pass; final cross builds continue without reported errors.
Completed: gate exits 0 and ends GATE GREEN with XDG_CACHE_HOME=/tmp/extreme-wasm-3-cache. Wrapper, declarations, documentation, and focused checks are complete.
