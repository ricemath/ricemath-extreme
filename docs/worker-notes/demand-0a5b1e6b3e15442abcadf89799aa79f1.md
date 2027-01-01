Plan: read AGENTS.md, number-forms.tsv, capi generator; add f32/ratio/i64 forms to capi via generator; fix other-language checks.
t1: read gen_capi.py, number-forms.tsv, core generated ratio fns. next: write tools/gen_capi_forms.py
- 2027-01-01T04:04:15Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-0a5b1e6b3e15442abcadf89799aa79f1.md.
t10: wrote tools/gen_capi_forms.py (forms.rs, tests/forms.rs, header via gen_capi.py). next: rustfmt in generator, build, fix other-language checks, docs
t25: capi forms.rs+tests+page done, RmRatio in lib.rs. next: run capi tests, fix gen_*.py / api_names / other langs
t33: capi done; gens php/swift/kotlin/keep updated; next api_names FORMS, python/wasm/other lang coverage tests, changelog, gate.d
t45: fixing ruff for gen_capi_forms.py, lint baseline; then changelog, gate.d, final
t50: lint ok; remaining changelog, clippy capi, wasm/py/php tests check
