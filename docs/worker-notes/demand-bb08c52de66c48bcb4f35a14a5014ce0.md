# EXTREME-COMMITTED-OUTPUT

Find tracked compiler output, built libraries, scratch files, run logs, and absolute home-directory paths.
Remove those generated files from the tree and ignore the same kinds in `.gitignore`.
Keep sources and hand-written summaries. If a script or the gate reads a removed file, point it at a rebuild or drop the read.
Do not copy lines from removed files into new text. Then run `tools/gate.sh`.

Tracked build output is `ada/obj/` (objects, static library, compile logs, binder exchange with a home path). Scratch is `.scratch-gen/` and `ada/ed_tmp.py`. No source reads them. Next: ignore those kinds, delete the files, and prove it with a Rust test.
Removed those paths and ignored the same kinds. `tests/no_committed_output.rs`: 3 passed. Next: clippy, then `tools/gate.sh`.
Clippy on the new test is clean. Generated paths are gone from the index. Starting `tools/gate.sh`.
- 2026-12-17T15:24:23Z launcher: no commit for 60 s; 123 s elapsed. Files changed so far: docs/worker-notes/demand-bb08c52de66c48bcb4f35a14a5014ce0.md.
- 2026-12-17T15:25:24Z launcher: no commit for 60 s; 184 s elapsed. Files changed so far: docs/worker-notes/demand-bb08c52de66c48bcb4f35a14a5014ce0.md.
- 2026-12-17T15:26:27Z launcher: no commit for 61 s; 247 s elapsed. Files changed so far: docs/worker-notes/demand-bb08c52de66c48bcb4f35a14a5014ce0.md.
- 2026-12-17T15:27:31Z launcher: no commit for 60 s; 311 s elapsed. Files changed so far: docs/worker-notes/demand-bb08c52de66c48bcb4f35a14a5014ce0.md.
- 2026-12-17T15:28:36Z launcher: no commit for 62 s; 376 s elapsed. Files changed so far: docs/worker-notes/demand-bb08c52de66c48bcb4f35a14a5014ce0.md.
- 2026-12-17T15:29:40Z launcher: no commit for 60 s; 440 s elapsed. Files changed so far: docs/worker-notes/demand-bb08c52de66c48bcb4f35a14a5014ce0.md.
- 2026-12-17T15:33:34Z launcher: no commit for 60 s; 674 s elapsed. Files changed so far: .gitignore, .scratch-gen/gen.py, .scratch-gen/sync.py, ada/ed_tmp.py, ada/obj/lib/libricemath_extreme.a, ada/obj/lib/ricemath_extreme-float_gev.ali, ada/obj/lib/ricemath_extreme-float_gpd.ali, ada/obj/lib/ricemath_extreme-float_gpd_mle.ali, ada/obj/lib/ricemath_extreme-float_helpers.ali, ada/obj/lib/ricemath_extreme-float_likelihood.ali, ada/obj/lib/ricemath_extreme-gev.ali, ada/obj/lib/ricemath_extreme-gpd.ali.
- 2026-12-17T15:34:38Z launcher: no commit for 62 s; 738 s elapsed. Files changed so far: .gitignore, .scratch-gen/gen.py, .scratch-gen/sync.py, ada/ed_tmp.py, ada/obj/lib/libricemath_extreme.a, ada/obj/lib/ricemath_extreme-float_gev.ali, ada/obj/lib/ricemath_extreme-float_gpd.ali, ada/obj/lib/ricemath_extreme-float_gpd_mle.ali, ada/obj/lib/ricemath_extreme-float_helpers.ali, ada/obj/lib/ricemath_extreme-float_likelihood.ali, ada/obj/lib/ricemath_extreme-gev.ali, ada/obj/lib/ricemath_extreme-gpd.ali.
- 2026-12-17T15:35:43Z launcher: no commit for 60 s; 802 s elapsed. Files changed so far: .gitignore, .scratch-gen/gen.py, .scratch-gen/sync.py, ada/ed_tmp.py, ada/obj/lib/libricemath_extreme.a, ada/obj/lib/ricemath_extreme-float_gev.ali, ada/obj/lib/ricemath_extreme-float_gpd.ali, ada/obj/lib/ricemath_extreme-float_gpd_mle.ali, ada/obj/lib/ricemath_extreme-float_helpers.ali, ada/obj/lib/ricemath_extreme-float_likelihood.ali, ada/obj/lib/ricemath_extreme-gev.ali, ada/obj/lib/ricemath_extreme-gpd.ali.
- 2026-12-17T15:36:48Z launcher: no commit for 62 s; 868 s elapsed. Files changed so far: .gitignore, .scratch-gen/gen.py, .scratch-gen/sync.py, ada/ed_tmp.py, ada/obj/lib/libricemath_extreme.a, ada/obj/lib/ricemath_extreme-float_gev.ali, ada/obj/lib/ricemath_extreme-float_gpd.ali, ada/obj/lib/ricemath_extreme-float_gpd_mle.ali, ada/obj/lib/ricemath_extreme-float_helpers.ali, ada/obj/lib/ricemath_extreme-float_likelihood.ali, ada/obj/lib/ricemath_extreme-gev.ali, ada/obj/lib/ricemath_extreme-gpd.ali.
