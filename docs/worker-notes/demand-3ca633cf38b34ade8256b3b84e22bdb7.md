Continue the existing C number-forms implementation and resolve the retained Fortran generator failure.
Read repository rules and reproduce the named failing test before editing.
Keep existing APIs and strict coverage checks intact; change only the affected integration.
Run focused Rust tests and relevant generator and lint checks; the factory runs the whole gate.
Reproduced fortran_generator_is_current_and_generic: the header parser passes rm_ratio into the Fortran wrapper and raises KeyError. Add narrowly paired exclusions, a generated page block, and regression coverage.
Implemented paired ratio/i64 exclusions and generated their documented names in the Fortran page. Added Rust checks for complete exclusion coverage and unknown-type rejection; running focused tests and formatting/lints.
All four Fortran Rust tests and workspace clippy passed. mw-test needs --full to avoid its Python collection mode. Fixed string layout findings from linting the generator; building the C library to run native Fortran programs as well.
