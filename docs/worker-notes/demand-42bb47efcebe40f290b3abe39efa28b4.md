Plan: edit c-release.yml matrix (10 entries), arch step, replay, cpu.rs, release count, docs table, test, changelog.
edited yml, cpu.rs, docs, test; running tests+gate
fixed template test, fmt; rerun gate
- 2026-12-24T23:50:31Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-42bb47efcebe40f290b3abe39efa28b4.md, tests/c-archives/cpu.rs.
- 2026-12-24T23:51:31Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-42bb47efcebe40f290b3abe39efa28b4.md, tests/c-archives/cpu.rs.
- 2026-12-24T23:52:32Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: .github/workflows/c-release.yml, CHANGELOG.md, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-42bb47efcebe40f290b3abe39efa28b4.md, tests/c-archives/cpu.rs.
gate fails in Java PackagingTest (count==5); out of scope; wrote NEEDS_OWNER.json
