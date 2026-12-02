I will inspect the plan, provenance rules, existing C boundary, and core signatures.
I will add f64/f32 regression tests before implementing the 30 missing wrappers.
I will preserve pointer-check ordering and caller-owned error details, then run the focused tests and project gate.
Only the authorized C API source and these required worker notes will change unless lint accounting is necessary.
Read the C boundary and scoped core contracts; current base has later out-of-scope APIs. Implementation comparison identifies gpd_fit_mle as changed; parity tests will use the current core and retain the required export list.
- 2026-12-02T09:49:49Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-60a2dc89a5ea4470beaaf7993cc20c17.md.
Added tests first and confirmed unresolved new exports on the base; implemented all 30 wrappers. Focused C API tests pass: 22 tests, including f64/f32 parity, error preservation, covariance and dirty-detail cases. Next: formatting, lint and full gate.
Formatting, clippy and lint checks pass; the full gate is running workspace tests. The scoped gpd_fit_mle difference is a refactor of its initial checks into profile_data, preserving signature, check order, error variants, names and reasons; other scoped implementation bodies are unchanged.
Workspace tests and doctests passed, including all 22 C API tests; validation report matches. Source inventory confirms exactly 65 C exports. Gate is now checking no_std mode and documentation; no lint baseline change was needed.
Complete: tools/gate.sh exited 0 with final line GATE GREEN, including no_std host tests, docs and microcontroller build. Compiled shared-library symbols match exactly the 65 required exports. No dependency, fixture, core implementation or lint baseline changes; only capi/src/lib.rs and the required worker notes were authored.
