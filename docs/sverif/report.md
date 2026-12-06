# Release verification

Base: ed45fec7bdb1e3e799800f7efc4d83d70a80183a; date: 2026-12-06. Implementation files are unchanged. The scope is the 51 public functions in 19 specs on this base. Missing later bindings are deferred, including pyo3; no task-service state was read.

Evidence keys: E1 = `python3 -I tools/check_specs.py`: 19 specs, 51 functions, 51 implemented. E2 = `rg -n 'todo!|unimplemented!|panic!' src/`: no matches. E3 = `python3 -I tools/lint/check_fn_docs.py`: 51 functions have sections. E4 = existing Rust tests and 52 doctests passed in the first gate, including no-default-features tests. These are finite test evidence, not proofs over all inputs. F1 groups unresolved checks. A grouped table cell applies its status and evidence separately to every listed ID.

| Statement ID | Result | Evidence / limitation |
|---|---|---|
| D1.1 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.2 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.3 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.4 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.5 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.6 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.7 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.8 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.9 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.10 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.11 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.12 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.13 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.14 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.15 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.16 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.17 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.18 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.19 | yes | E1; tests/sverif.rs typed dispatch compiles both signatures and output components. |
| D1.20 | yes | E1/E2/E4; src/float.rs, error.rs, types.rs, lib.rs and Cargo.toml; tests/reexports.rs. |
| D1.21 | yes | E1/E2/E4; src/float.rs, error.rs, types.rs, lib.rs and Cargo.toml; tests/reexports.rs. |
| D1.22 | yes | E1/E2/E4; src/float.rs, error.rs, types.rs, lib.rs and Cargo.toml; tests/reexports.rs. |
| D1.23 | yes | E1/E2/E4; src/float.rs, error.rs, types.rs, lib.rs and Cargo.toml; tests/reexports.rs. |
| D1.24 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D1.25 | no | F2: PLAN scope exclusions still list implemented additions; 19 implemented specs include those additions. |
| D1.26 | yes | E1/E2/E4; src/float.rs, error.rs, types.rs, lib.rs and Cargo.toml; tests/reexports.rs. |
| D2.1 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.2 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.3 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.4 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.5 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.6 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.7 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.8 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.9 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.10 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.11 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.12 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.13 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.14 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.15 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.16 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.17 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.18 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.19 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.20 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D2.21 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.1 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.2 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.3 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.4 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.5 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.6 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.7 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.8 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.9 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.10 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.11 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.12 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.13 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.14 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.15 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.16 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.17 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.18 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.19 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.20 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.21 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.22 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D3.23 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.1 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.2 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.3 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.4 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.5 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.6 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.7 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.8 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.9 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.10 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.11 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.12 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.13 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.14 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.15 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.16 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D4.17 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.1 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.2 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.3 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.4 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.5 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.6 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.7 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.8 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.9 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.10 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.11 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D5.12 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D6.1 | no | F2: doc sections exist (E3), but per-item evaluation rules and examples for both widths are absent; see src/gev.rs::gev_pdf. |
| D6.2 | no | F2: doc sections exist (E3), but per-item evaluation rules and examples for both widths are absent; see src/gev.rs::gev_pdf. |
| D6.3 | no | F2: doc sections exist (E3), but per-item evaluation rules and examples for both widths are absent; see src/gev.rs::gev_pdf. |
| D6.4 | yes | Public docs and spec range/citation metadata; distribution conventions match PROVENANCE.md; E3/E4. |
| D6.5 | yes | Public docs and spec range/citation metadata; distribution conventions match PROVENANCE.md; E3/E4. |
| D6.6 | yes | Public docs and spec range/citation metadata; distribution conventions match PROVENANCE.md; E3/E4. |
| D7.1 | yes | Manifest checker: 6 files match; independent repository oracle definitions, no crate invocation in generator. |
| D7.2 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D7.3 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D7.4 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D7.5 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |
| D7.6 | yes | Rust harness uses local TSV and function calls only; no board, history or Petri operations. |
| D7.7 | SKIPPED | F1: full prescribed fresh/edge protocol not yet established; existing tests alone do not complete this statement. |

F1 (B): all SKIPPED rows above are unresolved verification, not successful checks. Pinned upstream documentation and public-method completeness are unavailable; source reading via --upstream-src conflicts with PROVENANCE.md, so only installed permitted value calls are used. cargo public-api is unavailable; root pub use declarations are the fallback. Public NoConvergence reachability remains unproved. Exhaustive scalar-position special values, all switches, all binding fresh-edge parity and all component route maps remain unresolved.

F2 (B): D1.25 and D6.1-D6.3 documentation gaps. E3 checks headings only. gev_pdf has an f64 example but no f32 example or caller-type evaluation rule; the same omission spans the public functions. No numerical failure has been established by this documentation finding.

Tools: pinned mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 are available from local caches, installed under target; no download and no upstream source read. Coverage is diagnostic, never correctness evidence. Verification results below are finalized after the fresh replay and gate.

SVERIF: B 2026-12-06 ed45fec7bdb1e3e799800f7efc4d83d70a80183a
