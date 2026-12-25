Plan: list C _u/_propagate fns, compare to ada/, add missing overloads + coverage test in gate.
Missing in ada: l_kurtosis, return_period, l_moments(3 out), return_level_gradient(3 out). Extending tools/gen_ada_uncertain.py + Measured_Support.Three.
generator extended, Three added; next: tests, coverage test, docs
tests written ada/tests/uncertain_tests.adb; building capi + running
uncertain tests pass; now docs/ada.md sections, coverage test in gate
docs, coverage test, changelog done; running tools/gate.sh
