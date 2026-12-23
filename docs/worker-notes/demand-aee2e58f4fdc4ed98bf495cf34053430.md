Plan: read AGENTS.md, scope doc, existing C API and ABI-1 shared support; then add uncertain exports via generator and C99 tests.
- 2026-12-23T23:08:03Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-aee2e58f4fdc4ed98bf495cf34053430.md.
- Design: capi/src/uncertain_calls.rs holds generic staging + macros for 25 fns x 4 exports; tools/gen_capi_uncertain.py writes the header block; C99 test capi/tests/uncertain.c replays the TSV; Rust harness compiles it.
