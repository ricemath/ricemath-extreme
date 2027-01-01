Repair the reported Python number-form typing and lint findings in the existing implementation.
Read the repository plan and rules, then change the generator where generated stubs need correction.
Run focused Python tests and relevant lint and generator checks; the full gate belongs to factory validation.
Focused number-form tests passed (122); pyright is clean after correcting exact-result fallback overloads, ctypes narrowing and test helper annotations. Fixed generated line wrapping and retained inspect.signature metadata through the function attribute dictionary; checking remaining linters next.
Generator --check, targeted pyright, Python Ruff lint/format and targeted refurb passed. Running the Python suite, fixture/thread replay, workspace fmt/clippy and lint standard checks; full-package vulture includes the generated caller of _wrap.
Python suite passed: 416 passed, 993 skipped; fixture/thread replay passed: 5 passed, 1 skipped. Workspace fmt/clippy, lint standard/self-test, assistant and language coverage checks passed. The wheel environment is absent, so prepare an offline wheel for the required installed-backend assertions.
