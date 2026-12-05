Not caught before this row: 55; killed by this row: 50 (by reasoning; cargo-mutants could not run on this machine, so it is not confirmed by a re-run); listed as equivalent: 5.

The tests are in the `#[cfg(test)]` module of `src/solve.rs`, because `solve_monotone` is `pub(crate)`.

| Location | Mutation | Reason |
|---|---|---|
| src/solve.rs line 20 `opposite`, col 8 | `<` to `<=` | `a` is `flo - target` or `fx - target`; the value zero was already returned before `opposite` is used with that sign pair, and a difference of zero means equal values, so `a == 0` never reaches this test. |
| src/solve.rs line 20 `opposite`, col 23 | `>` to `>=` | `b` is `fhi - target` or `fx - target`; the code returns early when `fhi == target` or `fx == target`, so `b == 0` never reaches this test. |
| src/solve.rs line 20 `opposite`, col 40 | `>` to `>=` | `a == 0` never reaches this test, for the same reason as col 8. |
| src/solve.rs line 20 `opposite`, col 55 | `<` to `<=` | `b == 0` never reaches this test, for the same reason as col 23. |
| src/solve.rs line 32 `candidate`, col 49 | `<` to `<=` | `illinois == b.hi` makes the point equal to the end of the bracket; the next value the solver tries is then an end, and `fx == target` would already have been returned, so only a case of exact floating-point equality of the point and the end differs. |

Mutants that change the value `step` (line 113 `+=` to `*=`) stop the loop from ending; the test run is stopped by its time limit, so they are reported as TIMEOUT and not as MISSED.
