Plan: list C _u/_propagate fns, compare to ada/, add missing overloads + coverage test in gate.
Missing in ada: l_kurtosis, return_period, l_moments(3 out), return_level_gradient(3 out). Extending tools/gen_ada_uncertain.py + Measured_Support.Three.
generator extended, Three added; next: tests, coverage test, docs
tests written ada/tests/uncertain_tests.adb; building capi + running
uncertain tests pass; now docs/ada.md sections, coverage test in gate
docs, coverage test, changelog done; running tools/gate.sh
- 2026-12-25T06:08:00Z launcher: no commit for 60 s; 577 s elapsed. Files changed so far: CHANGELOG.md, ada/src/ricemath_extreme-c_uncertain.ads, ada/src/ricemath_extreme-measured_support.adb, ada/src/ricemath_extreme-measured_support.ads, ada/src/ricemath_extreme-moments.adb, ada/src/ricemath_extreme-moments.ads, ada/src/ricemath_extreme-return_level.adb, ada/src/ricemath_extreme-return_level.ads, ada/tests/test_runner.adb, ada/tests/uncertain_tests.adb, ada/tests/uncertain_tests.ads, docs/ada.md.
- 2026-12-25T06:09:00Z launcher: no commit for 60 s; 637 s elapsed. Files changed so far: CHANGELOG.md, ada/src/ricemath_extreme-c_uncertain.ads, ada/src/ricemath_extreme-measured_support.adb, ada/src/ricemath_extreme-measured_support.ads, ada/src/ricemath_extreme-moments.adb, ada/src/ricemath_extreme-moments.ads, ada/src/ricemath_extreme-return_level.adb, ada/src/ricemath_extreme-return_level.ads, ada/tests/test_runner.adb, ada/tests/uncertain_tests.adb, ada/tests/uncertain_tests.ads, docs/ada.md.
