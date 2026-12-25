# Worker notes EXTREME-MORE-FUNCTIONS-IN-ADA
- Plan: check ada/ for gev_fit_mle, gev_fit_pwm, gpd_fit_pwm; add missing Ada functions from Rust source; add coverage test; update docs and CHANGELOG.
- Keep scope: ada/, docs/, tests/ new coverage tests, CHANGELOG.md.
- Run only focused tests, not the full gate.
- Docs: removed gev_fit_mle/pwm from Ada not-list (docs/ada.md, functions.md). Next: check Ada build, add replay tests.
- Fixed Ada style errors (gev_mle forward decls, pwm_fit line length). Next: build + add replay tests.
- Ada lib builds now. Next: add pwm/gev-mle replay test (ada/tests).
- Wrote ada/tests/extreme_fit_tests.{ads,adb}, registered in test_runner. Next: compile tests (aunit at /usr/share/gpr?).
- Ada tests compile (gprbuild -c). Trying link and run of test_runner.
- Last: committing. AUnit link needs capi .a not built offline; tests compile only.
