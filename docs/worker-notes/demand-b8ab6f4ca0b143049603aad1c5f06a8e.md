I will continue the C number-forms implementation and resolve the retained binding coverage findings.
I will first check the repository rules and the existing generators and tests.
I will preserve the plain API and fixtures, and use focused tests and lint steps; the factory runs the whole gate.
The Fortran and C generator checks pass; Java already has paired-name exclusions. C# still requires methods for the new forms, so I will add documented paired exclusions and regression assertions.
C# coverage now recognizes only paired ratio/integer forms, checks the page reason and accounts for every declaration. The focused test command has started; next I will validate the C forms, retained Fortran test and relevant generators.
C forms (21), edge checks (6), and plain replay suites (9) pass. C# builds with zero warnings. mw-test cannot invoke this project runner (cargo rejects its --collect-only); using focused native commands. An extra ruff scan of COBOL reported existing style issues outside the gate scan; the exact tools/tests lint scope is next.
C# and Java now account for 105 existing functions plus 42 documented number-form exclusions. C# replayed 15,447 rows with equal bits. Rust forms, API names and Fortran checks pass; workspace clippy, cargo fmt, lint self-tests and the gate's tools/tests ruff scope pass. Header generators and fixture hashes are current.
