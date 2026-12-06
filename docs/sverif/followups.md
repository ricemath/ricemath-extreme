KEY_TAIL: SVERIF-FIX-1-DOCS
TITLE: Document evaluation types and complete numeric examples
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F2 (D1.25, D6.1-D6.3). Allowed files: src/*.rs documentation, PLAN.md scope ledger, docs/ and tests/doc_examples.rs. No ignored numeric tests belong to F2. Preserve formulas, public signatures and fixture bounds. Add per-function caller-type versus coefficient evaluation rules, units and provenance, and examples for both supported widths; reconcile implemented additions with old exclusions.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each of the 51 public functions, when its documentation is inspected and examples compile, then both supported numeric widths and its evaluation rule are documented (tests/doc_examples.rs).
2. Given the implemented spec inventory, when the scope ledger is compared, then implemented additions are distinguished from remaining exclusions (tests/doc_examples.rs).

KEY_TAIL: SVERIF-FIX-2-VERIFICATION
TITLE: Complete unresolved independent and binding verification
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 and every SKIPPED statement of docs/sverif/report.md. Allowed files: tests/, tools/sverif/, docs/sverif/, and binding test folders only. No ignored numeric tests currently belong to F1. Limits: tests only. Establish a public iteration-limit witness; cover missing positional special values, switch sides, boundary marshalling, fresh binding parity, and item/example maps. Use permitted independent oracle value calls; keep protected fixtures and their bounds unchanged. Obtain owner authorization before extending source provenance.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given unresolved scalar and solver cases, when new Rust tests run, then both widths assert independent expected values or exact errors within one minute per test (tests/sverif.rs).
2. Given each present binding, when replay tests run, then all declared functions and reachable errors have independent parity evidence and unresolved additions remain explicitly deferred (binding replay tests).
3. Given each SKIPPED report entry, when evidence is updated, then it names a completed check or the exact unavailable tool/source and no skip is counted as success (tests/sverif.rs).

KEY_TAIL: SVERIF-FIX-3-L-KURTOSIS
TITLE: Restore GEV L-kurtosis accuracy at fresh interior shapes
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F3 (D2.7, D7.2). Turn on f3_l_kurtosis_f64 and f3_l_kurtosis_f32 in tests/sverif.rs. Allowed files: src/lmoments.rs, tests/l_kurtosis.rs, tests/sverif.rs, spec/l_kurtosis.yaml. Improve numerical evaluation without changing independent oracle values, generator bounds, or other modules.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the two F3 fresh inputs, when both ignored regressions are enabled, then both meet the original generated condition bounds (tests/sverif.rs).
2. Given zero, small positive/negative shapes and existence-boundary cases, when L-kurtosis tests run, then both numeric types retain their oracle bounds and error variants (tests/l_kurtosis.rs).
