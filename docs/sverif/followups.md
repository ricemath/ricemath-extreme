KEY_TAIL: SVERIF-FIX-R3-1-BINDING-EDGE-AND-NOCONVERGENCE
TITLE: Extend Go, wasm and ctypes error parity to infinities, ranges and NoConvergence
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the binding part of F1 that remains open (SKIPPED D5.1, D5.2, D5.7, D5.9, D5.11, D5.12). No ignored test in tests/sverif.rs belongs to this row. The Go, wasm and ctypes edge tests check NaN only. Add both infinities and the out-of-range values that capi/tests/replay_extended.rs uses, and add one public NoConvergence witness through each binding. Preserve formulas, signatures and fixture bounds.
Files it may change: go/edge_parity_test.go, wasm/tests/edge_parity.mjs, python/tests/test_edge_parity.py, capi/tests/.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given positive or negative infinity in each float argument of the 20 extended functions, when Go, wasm and ctypes call the function, then each returns the same error kind as the Rust call (binding test folders).
2. Given the out-of-range values -1 and 0 and an empty data slice, when each binding calls the function, then the error kind equals the Rust error kind (binding test folders).
3. Given the GEV and GPD MLE inputs of the Rust iteration-limit witness, when each binding calls the fit, then it returns the NoConvergence kind (binding test folders and capi/tests/).
4. Given the binding test suites, when they run, then each new test finishes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R3-2-CORE-SECOND-SOLVER-AND-PROTOCOLS
TITLE: Add MLE and profile second-solver routes and full fresh protocols
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the core part of F1 that remains open (SKIPPED D2.21, D3.8, D4.3, D4.8, D4.10, D4.12, D4.14). No ignored test in tests/sverif.rs belongs to this row. Add a second independent mpmath route S for the GEV/GPD MLE and profile functions, the likelihood and return-gradient switch points, and the full fresh integral, fit and interval protocol. D1.24 (pinned upstream documentation) stays SKIPPED unless the owner authorizes a source.
Files it may change: tests/sverif.rs, tests/sverif/, tools/sverif/, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the GEV/GPD MLE and profile functions, when the fresh replay runs, then O and the second solver S agree within the generated bound in both widths (tests/sverif.rs).
2. Given the switch points of the likelihood and return-level gradient, when they are replayed in both widths, then each result meets its generated bound (tests/sverif.rs).
3. Given the route map in docs/sverif/report.md, when it is compared with the 51 functions, then each MLE and profile component names S (tests/sverif.rs).
KEY_TAIL: SVERIF-FIX-R3-3-RULE-GENERATOR-PORTABLE
TITLE: Make the f32 evaluation-rule witness rows the same on every machine
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F4. No ignored test in tests/sverif.rs belongs to this row. tools/sverif/fresh_points.py --rules uses numpy float32 log/expm1 for the mirror, and numpy selects a CPU-specific code path for these. As a result, k, rule_value and other_value differ between machines with the same tool versions. Compute the mirror in fresh_points.py with correctly rounded f32 elementary values (the mpmath value rounded once to f32), regenerate tests/sverif/generated/eval_rule_points.tsv, and make rule_generator_is_reproducible compare all columns again.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/eval_rule_points.tsv, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the generator, when it runs on two machines with the same mpmath and numpy versions, then the rows are identical (tests/sverif.rs rule_generator_is_reproducible).
2. Given the regenerated rows, when f32_caller_type_arithmetic_witness and f32_coefficient_rounded_once_witness run, then they pass (tests/sverif.rs).
3. Given rule_generator_is_reproducible, when the header matches the committed file, then it compares every column (tests/sverif.rs).
