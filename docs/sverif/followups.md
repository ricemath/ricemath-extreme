KEY_TAIL: SVERIF-FIX-1-VERIFICATION-DOCS
TITLE: Complete core verification evidence and evaluation documentation
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 and F2 (D1.25, D6.1-D6.3 and every SKIPPED report statement). Allowed files: src/*.rs documentation, PLAN.md scope ledger, docs/, tests/, tools/sverif/, and binding test folders. Limits: tests and documentation only. No ignored numeric tests belong to F1/F2. Establish a public iteration-limit witness, missing positional/switch/edge and binding-parity evidence, and the route map. Obtain owner authorization before extending source provenance. Preserve formulas, public signatures and fixture bounds. Add per-function caller-type versus coefficient evaluation rules, units and provenance, and examples for both supported widths; reconcile implemented additions with old exclusions.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each of the 51 public functions, when its documentation is inspected and examples compile, then both supported numeric widths and its evaluation rule are documented (tests/doc_examples.rs).
2. Given the implemented spec inventory, when the scope ledger is compared, then implemented additions are distinguished from remaining exclusions (tests/doc_examples.rs).
3. Given unresolved core and binding cases, when project-language replay tests run, then each declared component and reachable error has independent evidence within the time limits (tests/sverif.rs and binding replay tests).

KEY_TAIL: SVERIF-FIX-2-L-KURTOSIS
TITLE: Restore GEV L-kurtosis accuracy at fresh interior shapes
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 (D2.7, D7.2). Turn on f3_l_kurtosis_f64 and f3_l_kurtosis_f32 in tests/sverif.rs. Allowed files: src/lmoments.rs, tests/l_kurtosis.rs, tests/sverif.rs, spec/l_kurtosis.yaml. Improve numerical evaluation without changing independent oracle values, generator bounds, or other modules.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the two F3 fresh inputs, when both ignored regressions are enabled, then both meet the original generated condition bounds (tests/sverif.rs).
2. Given zero, small positive/negative shapes and existence-boundary cases, when L-kurtosis tests run, then both numeric types retain their oracle bounds and error variants (tests/l_kurtosis.rs).
