# Notes: version 0.1.1 in the whole tree
Plan: bump every current-version place to 0.1.1, edit only own-package lines in lock files,
add a gate check (python/pyproject.toml version == root Cargo.toml), update docs/python-release.md, run gate.
- start: listed 0.1.0 hits; next read gate.sh and tests.
- bumped all places and lock files, added check_python_version + tests/python_version.rs; next: focused tests, gate.
- focused tests pass, metadata --locked ok; running the full gate.
- 2026-12-08T21:45:10Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/python-release.md, docs/python.md, docs/worker-notes/demand-abed37ac66b04b009cc68e68d598aaa1.md, excel/manifest.xml, excel/package.json, go/extreme.go, matlab/pkg/DESCRIPTION, perl/lib/Math/RiceMath/Extreme.pm.
