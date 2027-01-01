I will inspect the plan, Python bindings, and number-form catalogue before changing code.
I will generate type-directed forms while preserving the plain backend and public names.
I will add focused Python coverage and run the relevant gate checks without the full gate.
The catalogue and scalar C ratio exports exist; Python currently rounds ints and has explicit f32 names. Initial tests could not collect before the C build; building that prerequisite now.
Confirmed the three new behavioral tests fail against the original binding. Added generated catalogue metadata and shared dispatch; next I am tightening error handling, typing, and exhaustive coverage.
Scalar Fraction dispatch now passes the initial tests. The generator loads no library; all existing names remain. I found identity assertions in wheel/replay checks that must instead verify backend delegation and bit equality.
