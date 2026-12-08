# Notes: version 0.1.1 in the whole tree
Plan: bump every current-version place to 0.1.1, edit only own-package lines in lock files,
add a gate check (python/pyproject.toml version == root Cargo.toml), update docs/python-release.md, run gate.
- start: listed 0.1.0 hits; next read gate.sh and tests.
- bumped all places and lock files, added check_python_version + tests/python_version.rs; next: focused tests, gate.
- focused tests pass, metadata --locked ok; running the full gate.
