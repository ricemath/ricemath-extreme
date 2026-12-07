KEY_TAIL: SVERIF-FIX-R2-1-C-BINDING-REPLAY-AND-ERRORS
TITLE: Complete C replay and binding error parity for the extended functions
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the binding part of F1 (SKIPPED D5.1, D5.2, D5.7, D5.9, D5.11, D5.12). No ignored test in tests/sverif.rs belongs to this row. Add C replay for the 20 functions that capi/tests omits (GEV/GPD L-kurtosis, score, observed information, return period, return-level interval, GPD profile and shape-profile interval, r-largest and point-process likelihood, runs and intervals index, Hill, moment, Pickands) and binding-edge error parity against Rust for C, wasm, Go and ctypes. Preserve formulas, signatures and fixture bounds.
Files it may change: capi/tests/, wasm/ test files, go/*_test.go, python/tests/.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the 20 functions without C replay, when the C replay test runs, then each function replays its generated fixture rows within the fixture bounds (capi/tests/).
2. Given a nonfinite or out-of-range argument, when each binding calls a function, then it returns the same error kind as the Rust call (binding test folders).
3. Given the binding test suites, when they run, then each new test finishes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R2-2-CORE-EDGE-GRID-AND-ROUTE-MAP
TITLE: Add core edge, switch and route-map evidence to SVERIF tests
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the core part of F1 (SKIPPED D1.24, D2.21, D3.1, D3.2, D3.8, D3.22, D3.23, D4.3, D4.8, D4.10, D4.12, D4.14, D7.3, D7.7). No ignored test in tests/sverif.rs belongs to this row. Add fresh O/S agreement for quantile-integral and second-solver routes, nonfinite checks for covariance and integer-control slots, the switch and subnormal grid, and a per-component O/X/S/P route map. Pinned upstream documentation stays SKIPPED unless the owner authorizes a source.
Files it may change: tests/sverif.rs, tests/sverif/, tools/sverif/, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each quantile-integral or second-solver route, when the fresh replay runs, then O and S agree within the generated bound (tests/sverif.rs).
2. Given NaN and both infinities in each covariance and integer-control slot, when each public function is called in both widths, then it returns the declared error (tests/sverif.rs).
3. Given the switch and subnormal grid points of each function, when they are replayed in both widths, then each result meets its generated bound (tests/sverif.rs).
4. Given the route map in docs/sverif/report.md, when it is compared with the 51 functions, then each returned component names its O, X, S or P route (tests/sverif.rs).
KEY_TAIL: SVERIF-FIX-R2-3-PUBLIC-ITEM-DOCS-EXAMPLE-MAP
TITLE: Document public types and map examples to every public item
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F2 for D6.1 and D6.2. No ignored test in tests/sverif.rs belongs to this row. Document range, error meaning, unit and provenance for public types, fields and constants, and add an example-to-item map that includes checked C, Node, Go and ctypes examples. Do not change formulas or signatures.
Files it may change: src/*.rs documentation comments, tests/doc_examples.rs, docs/sverif/, binding example files.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every public type, field and constant, when its documentation is read, then it states range or not applicable, unit and provenance (tests/doc_examples.rs).
2. Given the example-to-item map, when it is compared with the public items, then each item has at least one compiling example (tests/doc_examples.rs).
3. Given the binding examples, when they are compiled or run, then each runs without error (tests/doc_examples.rs and binding test folders).
KEY_TAIL: SVERIF-FIX-R2-4-F32-EVALUATION-RULE-WITNESS
TITLE: Prove each documented f32 evaluation rule with discriminating points
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F2 for D6.3. No ignored test in tests/sverif.rs belongs to this row. For each function, generate f32 points where caller-type arithmetic and one final rounding of f64 coefficients give different results, and check that the result matches the documented rule. Do not impose f64 promotion on general algorithms.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given a function that states f64 coefficients rounded once, when a discriminating f32 point is evaluated, then the result equals the once-rounded f64 value (tests/sverif.rs).
2. Given a function that states caller-type arithmetic, when a discriminating f32 point is evaluated, then the result meets the caller-type bound (tests/sverif.rs).
3. Given the generator, when it runs twice with the same tool versions, then the generated rows are identical (tests/sverif.rs).
