# Bibliography register

Every public function of the listed modules shows where its method comes from and how it works.
The statement must be true, so a gap stays visible until it is closed.

Files:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`, `volume`,
  `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says where the data were checked and when,
  or "no". It proves the publication data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the
  plain accessors of a type. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`), `refs`, `note`, and
  for `same-as` the key `of`. Each ref has `work`, `locator`, `read` (direct, via or none), `via` (the key of the
  work that was read, when `read` is via) and `role` (formula, algorithm, constants, range, see-also).
- `kind`: published, textbook, derived, definition, algorithm, constants, same-as.
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation,
  the steps of the code, the range and errors, and a line `Definition: ...` or `Derivation: ...` or `Source: ...`.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete.
- `first-gaps.txt`: the gap names at the start. It only gets shorter.
- `modules.txt`: the source files that the check covers.
- `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the `Sources` line of
  `docs/pages/functions.md` and one line of `README.md` are written by `tools/bibliography.py --write`. Do not edit them.

A function is complete when it is `definition` or `derived` with a `Definition:` or `Derivation:` line in its
section, or has one ref with a locator and `read` direct or via, or is `same-as` a complete function. Fitted
coefficients cannot be derived. A work that nobody read has `read: none` and `locator: "missing"`.

Check: `python3 -I tools/bibliography.py --check`. Write: `python3 -I tools/bibliography.py --write`.
Owner decision of 2026-12-25 about sources: see `AGENTS.md`, section 1. Paid standards are not a source.
