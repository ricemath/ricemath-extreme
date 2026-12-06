# Release verification

Base: ed45fec7bdb1e3e799800f7efc4d83d70a80183a; date: 2026-12-06. Implementation files are unchanged. The scope is the 51 public functions in 19 specs on this base. Missing later bindings are deferred, including pyo3; no task-service state was read.

Evidence keys: E1 = `python3 -I tools/check_specs.py`: 19 specs, 51 functions, 51 implemented. E2 = `rg -n 'todo!|unimplemented!|panic!' src/`: no matches. E3 = `python3 -I tools/lint/check_fn_docs.py`: 51 functions have sections. E4 = existing Rust tests and 52 doctests passed in the first gate, including no-default-features tests. These are finite test evidence, not proofs over all inputs. F1 groups unresolved checks. A grouped table cell applies its status and evidence separately to every listed ID.

| Statement ID | Result | Evidence / limitation |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.20, D1.21, D1.22, D1.23, D1.26 | yes | E1/E2/E4; src/float.rs, error.rs, types.rs, lib.rs and Cargo.toml; tests/reexports.rs. |
| D1.24, D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18, D2.19, D2.20, D2.21, D3.1, D3.2, D3.3, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21, D3.22, D3.23, D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D5.1, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D7.2, D7.3, D7.4, D7.5, D7.7 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D1.25 | no | F2: PLAN scope exclusions still list implemented additions; 19 implemented specs include those additions. |
| D6.1, D6.2, D6.3 | no | F2: doc sections exist (E3), but per-item evaluation rules and examples for both widths are absent; see src/gev.rs::gev_pdf. |
| D6.4, D6.5, D6.6 | yes | Public docs and spec range/citation metadata; distribution conventions match PROVENANCE.md; E3/E4. |
| D7.1 | yes | Manifest checker: 6 files match; independent repository oracle definitions, no crate invocation in generator. |
| D7.6 | yes | Rust harness uses local TSV and function calls only; no board, history or Petri operations. |

F1 (B): all SKIPPED rows above are unresolved verification, not successful checks. Pinned upstream documentation and public-method completeness are unavailable; source reading via --upstream-src conflicts with PROVENANCE.md, so only installed permitted value calls are used. cargo public-api is unavailable; root pub use declarations are the fallback. Public NoConvergence reachability remains unproved. Exhaustive scalar-position special values, all switches, all binding fresh-edge parity and all component route maps remain unresolved.

F2 (B): D1.25 and D6.1-D6.3 documentation gaps. E3 checks headings only. gev_pdf has an f64 example but no f32 example or caller-type evaluation rule; the same omission spans the public functions. No numerical failure has been established by this documentation finding.

Tools: pinned mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 are available from local caches, installed under target; no download and no upstream source read. Coverage is diagnostic, never correctness evidence. Verification results below are finalized after the fresh replay and gate.

SVERIF: B 2026-12-06 ed45fec7bdb1e3e799800f7efc4d83d70a80183a
