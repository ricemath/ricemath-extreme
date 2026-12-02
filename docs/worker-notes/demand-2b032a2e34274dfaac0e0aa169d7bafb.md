Port the GPD and likelihood APIs to Go using the repository Rust implementations and existing Go helpers.
Write fixture replays and property tests first, preserving validation order and float operation rounding.
Change only the four requested Go files plus this required progress record; run focused tests and the project gate.
- 2026-12-02T18:58:54Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-2b032a2e34274dfaac0e0aa169d7bafb.md, go/gpd_test.go, go/likelihood_test.go.
Read the Rust formulas, ordered checks and three fixture formats; wrote replay tests before implementations and started the expected failing build. Next port distribution and likelihood formulas with explicit generic rounding.
The initial tests failed with undefined functions as required. Implementations now pass every main, derivative and block/process fixture in float64 and float32; next add Rust property ports and run the gate.
Added Rust property ports for density sums, reversal, shape-zero continuity, support/input boundaries, r=1 identity, block density decomposition and point-process shifts. Added independent finite-difference checks of score/information; focused race tests and full gate are running.
- 2026-12-02T19:01:28Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: docs/worker-notes/demand-2b032a2e34274dfaac0e0aa169d7bafb.md, go/gpd.go, go/gpd_test.go, go/likelihood.go, go/likelihood_test.go.
Focused race tests pass, including every property port. Go lint reports zero issues; its default cache is read-only, so subsequent gate runs will use a writable temporary lint cache. Added fitted-score stationarity using generated fit references, avoiding calls to not-yet-ported Go MLE APIs.
