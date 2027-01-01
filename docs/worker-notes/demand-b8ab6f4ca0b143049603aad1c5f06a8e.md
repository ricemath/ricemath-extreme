I will continue the C number-forms implementation and resolve the retained binding coverage findings.
I will first check the repository rules and the existing generators and tests.
I will preserve the plain API and fixtures, and use focused tests and lint steps; the factory runs the whole gate.
The Fortran and C generator checks pass; Java already has paired-name exclusions. C# still requires methods for the new forms, so I will add documented paired exclusions and regression assertions.
C# coverage now recognizes only paired ratio/integer forms, checks the page reason and accounts for every declaration. The focused test command has started; next I will validate the C forms, retained Fortran test and relevant generators.
