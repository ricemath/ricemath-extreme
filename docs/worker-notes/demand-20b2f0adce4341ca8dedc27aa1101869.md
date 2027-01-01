I will inspect the plan, Python bindings, and number-form catalogue before changing code.
I will generate type-directed forms while preserving the plain backend and public names.
I will add focused Python coverage and run the relevant gate checks without the full gate.
The catalogue and scalar C ratio exports exist; Python currently rounds ints and has explicit f32 names. Initial tests could not collect before the C build; building that prerequisite now.
Confirmed the three new behavioral tests fail against the original binding. Added generated catalogue metadata and shared dispatch; next I am tightening error handling, typing, and exhaustive coverage.
Scalar Fraction dispatch now passes the initial tests. The generator loads no library; all existing names remain. I found identity assertions in wheel/replay checks that must instead verify backend delegation and bit equality.
Expanded tests now execute catalogue f32 and ratio examples, exact formulas, large integers, mixed values and no-numpy import. Compiling the optional backend in parallel with those tests; filling the page exceptions and generated hints next.
Catalogue tests exposed Rust repeat-array examples; the parser now expands them. Added generated exception lists and exact-result overloads, plus the Number types examples. Next checks target generation stability and both backends.
All 96 new tests passed after parsing catalogue matrix examples. Assistant and language coverage checks pass. Running full Python binding tests, Rust lint checks, and an installed-wheel backend check next.
The broader binding suite found one annotation compatibility assertion; generation now preserves uncertainty overload text. Rust clippy and lint-standard checks passed. The offline wheel built and installed successfully; checking compiled delegation and fixture replay.
The 102 focused number-form and uncertainty tests pass. Added integer-form and ndarray/overflow checks; installed-wheel replay is running against the compiled backend and checks delegation plus bit equality.
Installed-wheel checks passed: 1115 tests, including fixture replay, type dispatch, compiled parity and errors. The expanded 118-test number-form suite passes under ctypes in 0.80 seconds. Finishing the fallback replay and final lint checks; full gate remains reserved for the factory.
