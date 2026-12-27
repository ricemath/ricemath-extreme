Plan: fix tests/workflow_files.rs failure (gate exit 101, Cargo.toml missing at root test path), add capi/build.rs, SONAME test, workflow steps.
- step count 18->20 after the two new steps; re-running workflow_files
- soname test passes (2/2), workflow_files passes; running c_release_workflow
- last: all focused tests pass; committing notes. Full gate not run (session rule).
