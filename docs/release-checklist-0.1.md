# Owner release checklist: 0.1.0

This is a release dry run. Version 0.1.0 remains unpublished with `publish = false`.
The commands below are owner actions; the dry run executes only the offline file listing and gate.

## Owner decisions

- Confirm the crate name `ricemath-extreme` and its availability before publication.
- Decide the repository visibility and verify that the repository URL in `Cargo.toml` is suitable
  for the public package. Check visibility with `gh repo view --json visibility,url` if available.
- Check `CITATION.cff`, the licence files and `NOTICE`; add the release date to `CHANGELOG.md`.

## Owner commands, in order

1. Review the dependency tree and licences: `cargo tree --offline --locked` and, if cargo-deny is
   installed, `cargo deny check licenses`. If it is unavailable, review the tree manually before release.
2. Recheck the release: `nice -n 10 tools/gate.sh` (must end with `GATE GREEN`).
3. Review the archive file list: `cargo package --list` (the offline dry-run form is
   `cargo package --offline --list --allow-dirty`). Confirm both licence files and `NOTICE`, and confirm
   that no oracle generation files or worker records enter the archive.
4. Remove `publish = false` from `Cargo.toml` only after the decisions and licence review.
   Command: `python3 -c 'from pathlib import Path; p = Path("Cargo.toml"); p.write_text(p.read_text().replace("publish = false\n", "", 1))'`.
5. Validate the publishable archive: `nice -n 10 cargo publish --dry-run -j 2`.
   This owner step may need network access. Review and commit the release metadata before tagging.
6. Tag the reviewed release commit: `git tag v0.1.0`.
7. Publish only when ready: `nice -n 10 cargo publish -j 2`.

## Dry-run validation

`nice -n 10 tools/gate.sh` exited 0 and ended with `GATE GREEN`, including the installed
`thumbv7em-none-eabihf` target build. All four focused Rust checks passed in under one second.

The offline package listing below completed without network access. It contains `LICENSE-APACHE`,
`LICENSE-MIT` and `NOTICE`, and no `tools/oracle/` files. Cargo synthesizes `.cargo_vcs_info.json` and
`Cargo.toml.orig`; the listing describes the proposed crate archive, not just tracked repository files.
Oracle generation remains in the repository; the crate archive needs only the generated fixtures.
Repository maintenance checks that verify generator hashes must run in the checkout with its tooling.

The release criteria are checked with a temporary Rust test harness (no changes to `tests/`):
`given_report_when_readme_read_then_all_27_ranges_and_errors_match`,
`given_head_when_metadata_read_then_version_and_publish_guard_match`,
`given_head_when_checklist_read_then_commands_and_package_list_present`, and
`given_head_when_protected_paths_compared_then_unchanged`.
These check every table row and range, release metadata, owner commands and archive contents,
and the unchanged `src/`, `tests/`, `tools/` paths. The repository gate validates the library in std
and no_std modes, report reproducibility, lint rules and documentation.

## Package file list

Command: `cargo package --offline --list --allow-dirty`.

```text
.cargo/config.toml
.cargo_vcs_info.json
.gitignore
AGENTS.md
CHANGELOG.md
CITATION.cff
CLAUDE.md
Cargo.lock
Cargo.toml
Cargo.toml.orig
LICENSE-APACHE
LICENSE-MIT
NOTICE
PLAN.md
PROVENANCE.md
README.md
deny.toml
docs/release-checklist-0.1.md
docs/validation-report.json
examples/validation_report.rs
rust-toolchain.toml
spec/gev.yaml
spec/gev_mle.yaml
spec/gpd.yaml
spec/gpd_mle.yaml
spec/likelihood.yaml
spec/lmoments.yaml
spec/moments.yaml
spec/pwm_fit.yaml
spec/return_level.yaml
spec/sample.yaml
spec/threshold.yaml
src/error.rs
src/float.rs
src/generated/consts.rs
src/gev.rs
src/gev_mle.rs
src/gpd.rs
src/gpd_mle.rs
src/lib.rs
src/likelihood.rs
src/lmoments.rs
src/moments.rs
src/newton.rs
src/pwm_fit.rs
src/return_level.rs
src/sample.rs
src/solve.rs
src/special.rs
src/threshold.rs
src/types.rs
tests/common/mod.rs
tests/fixtures/MANIFEST
tests/fixtures/samples.tsv
tests/fixtures/values.tsv
tests/fixtures/values_f32.tsv
tests/fixtures.rs
tests/gev.rs
tests/gev_mle.rs
tests/gpd.rs
tests/gpd_mle.rs
tests/likelihood.rs
tests/lmoments.rs
tests/moments.rs
tests/oracle_density.rs
tests/pwm_fit.rs
tests/reexports.rs
tests/replay_guard.rs
tests/return_level.rs
tests/sample.rs
tests/threshold.rs
tools/check_fixtures.py
tools/check_specs.py
tools/gate.sh
tools/lint/baseline.txt
tools/lint/check_lints.py
tools/lint/clang-tidy.yaml
tools/lint/clippy.toml
tools/lint/ruff-baseline.toml
tools/lint/ruff.toml
tools/lint/tsconfig.lint.json
```

## crates.io package

The `include` key of `Cargo.toml` holds the crate, the tests of its functions and the release files. The
gate step `crates.io package: file list and size` keeps the list closed. Its output line on this tree:

```text
crates.io package: 82 files, archive 527816 bytes
```

Extra paths (tuple `EXTRA` of the gate step): none. The data files of the packed tests are under
`tests/` (`tests/data/`, `tests/fixtures/`, `tests/sverif/generated/`).

Test files left out of the package with a `!` entry (owner decision 2026-12-07: they check the
repository, not the crate's functions):

| File | Reason |
| --- | --- |
| `tests/doc_examples.rs` | reads `docs/`, `spec/`, `tools/gate.sh` and `python/` |
| `tests/fixtures.rs` | reads and runs `tools/oracle/` and `tools/check_fixtures.py` |
| `tests/fn_docs.rs` | runs `tools/lint/check_fn_docs.py`, reads `tools/gate.sh` |
| `tests/lint_standard.rs` | runs `tools/lint/check_lints.py`, reads `tools/gate.sh` |
| `tests/oracle_density.rs` | runs `tools/oracle/gen_fixtures.py` and `tools/check_fixtures.py` |
| `tests/reexports.rs` | reads `docs/validation-report.json` and `tools/gate.sh` |
| `tests/sverif.rs` | runs `tools/sverif/`, reads `docs/sverif/report.md` |

Trusted publishing, owner steps after the first publish by hand (remove `publish = false` for it):

1. crates.io, crate `ricemath-extreme`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-extreme-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: create `crates-io` with required reviewers.
3. A later version: set the version in `Cargo.toml`, merge, push the tag `v<version>`. The workflow
   `.github/workflows/release.yml`: a tag `v*` starts a light check, and trusted publishing sends the
   crate. It publishes only a version that is not on crates.io. It stores no token.

Packed-crate proof (step 7: `cargo package --allow-dirty --offline`, then `cargo test --offline` in a
copy of `package/ricemath-extreme-0.1.0/` outside the repository): not run yet. The worker session could
not run a direct `cargo package` command (the permission was refused). Last lines: to be written by the
run that does it.
