# Notes
- Plan: write tests that kill the 18 listed mutants (tests/mutants_9_*.rs + cfg(test) modules), list equivalents in docs/mutants/9-threshold-gpd-mle.md.
- Why: mutation run found tests that miss these changes. Tests only.
- 2026-12-08T22:11:19Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-e4a3edd09a7b431eba7d06990cd0f5a9.md, tests/tmp_search.rs.
- 2026-12-08T22:12:49Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-e4a3edd09a7b431eba7d06990cd0f5a9.md, src/gev_mle.rs, tests/tmp_search.rs.
- Found a kill for the gev_fit_mle mutant (f32 scale underflow). Snapshot had committed the hand mutant; src restored from base, scratch test moved to target/.
- Hand check of 17 other mutants passed all tests; doc written. Next: gate.
- 2026-12-08T22:16:53Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: docs/mutants/9-threshold-gpd-mle.md, docs/worker-notes/demand-e4a3edd09a7b431eba7d06990cd0f5a9.md, tests/mutants_9_threshold_gpd_mle.rs.
- 2026-12-08T22:17:53Z launcher: no commit for 60 s; 545 s elapsed. Files changed so far: docs/mutants/9-threshold-gpd-mle.md, docs/worker-notes/demand-e4a3edd09a7b431eba7d06990cd0f5a9.md, tests/mutants_9_threshold_gpd_mle.rs.
- 2026-12-08T22:18:53Z launcher: no commit for 60 s; 606 s elapsed. Files changed so far: docs/mutants/9-threshold-gpd-mle.md, docs/worker-notes/demand-e4a3edd09a7b431eba7d06990cd0f5a9.md, tests/mutants_9_threshold_gpd_mle.rs.
