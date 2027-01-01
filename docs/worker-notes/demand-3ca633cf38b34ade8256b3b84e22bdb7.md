Continue the existing C number-forms implementation and resolve the retained Fortran generator failure.
Read repository rules and reproduce the named failing test before editing.
Keep existing APIs and strict coverage checks intact; change only the affected integration.
Run focused Rust tests and relevant generator and lint checks; the factory runs the whole gate.
Reproduced fortran_generator_is_current_and_generic: the header parser passes rm_ratio into the Fortran wrapper and raises KeyError. Add narrowly paired exclusions, a generated page block, and regression coverage.
Implemented paired ratio/i64 exclusions and generated their documented names in the Fortran page. Added Rust checks for complete exclusion coverage and unknown-type rejection; running focused tests and formatting/lints.
All four Fortran Rust tests and workspace clippy passed. mw-test needs --full to avoid its Python collection mode. Fixed string layout findings from linting the generator; building the C library to run native Fortran programs as well.
C number-form examples (21), edge/coverage checks (6), and plain fixture/thread replay checks (9) all passed. Header generators for C, PHP, Swift, Kotlin, COBOL, MATLAB, C#, Ada and Python keep symbols all passed --check; language coverage reports 245 functions across 13 languages.
Native Fortran Rust tests now pass against the release C library (4 tests in 2.57 seconds). Added the task changelog part; preparing the Fortran fixture replay and final focused checks.
Final checks: generator --check, language coverage, cargo fmt, workspace Clippy with warnings denied, lint-standard check/self-test, Ruff, and git diff --check passed. No C API or fixture changes were needed for this retained finding.
Complete: Fortran fpm test with -Wall -Werror passed, including 15,447 fixture rows with zero failures, errors and uncertainty programs. All written changes are ready; the whole gate remains for the factory under this session's explicit restriction.
