# Open verification follow-ups

Independent recheck: 2027-01-01, base `99349b1f22eb6356da3ce316fe949cd0ad34608a`.
Grade B. Closed repairs and command results are in the current section of
`report.md`. No ignored SVERIF test remains to enable. These are evidence gaps,
not authorization to change the current task or repair implementation code.

| Finding | Remaining work and observable closure |
|---|---|
| F1 (B): D3.1 | Complete nonfinite precedence pairs involving covariance entries, interval critical values and applicable integer controls. Given two invalid positions, when each original public signature is exercised in both widths, then it reports the first in signature order and failed C calls retain outputs. Prove in `tests/sverif.rs` and its modules; existing scalar/data precedence already passes. |
| F1 (B): D3.2, D3.22 | Generate independent signed-zero, negative, smallest/largest-subnormal, MIN_POSITIVE and MAX classifications for every scalar float position and first/middle/last data/covariance positions of the remaining 41 functions. Given rounded typed inputs, when replayed in both widths, then each result meets its generated bound or exact error variant/name. Include independently classified solver outcomes and mathematically applicable f32 overflow with finite f64 results, plus subnormal-result policy. Prove in `tests/sverif.rs` and its modules; successful nonfinite checks do not close this gap. |
| F1 (B): D4.8, related D7.2 | Independently differentiate likelihood at the returned fresh fits and propagate the specified C9 operand bounds for score, PWM comparison and permutation/affine properties before evaluating results. Given the six fresh samples per width, when these properties run, then all components satisfy those independently derived bounds. Prove in `tests/sverif/protocol.rs` using generated references from `tools/sverif/`; the current `32 sqrt(eps)` rationale does not establish the frozen protocol. Do not widen bounds to close failures. |
| F2 (B): D6.1, D6.2 | Complete the frozen baseline's binding-public-item documentation checklist and compiling-example map. Given each present binding item, when its documentation/example coverage is checked, then range, result/error meaning, units, provenance and applicable numeric-width examples are explicit. Rust core coverage already passes; `-` entries in `example-map.md` cannot count as binding examples. Prove coverage in `tests/doc_examples.rs` and compile/run the relevant existing-language examples. Keep later or absent surfaces distinguished from the original baseline. |
| Source limit (B): D1.24 | Pinned permitted upstream public-method documentation is not supplied, and this offline task does not authorize external reading. Given owner-supplied documentation with permitted provenance, when its inventory is compared to the original scope/exclusion ledger, then every public name is covered, explicitly excluded or unresolved with a reason. Until then retain the named limit and grade B; do not read prohibited implementations or substitute remembered method names. |

Factory verification remains required for D7.7: given the completed head, when the
factory runs `tools/gate.sh`, then it exits 0 and ends exactly `GATE GREEN`.
This session was prohibited from running the whole gate. A factory failure must
be reported; historical green runs and focused checks are not substitutes.

The switch-derivative/density repairs, original L-kurtosis regressions and rule
generator reproducibility have passing evidence and need no repeat repair row.
