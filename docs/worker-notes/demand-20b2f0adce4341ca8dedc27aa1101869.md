Repair the reported Python number-form typing and lint findings in the existing implementation.
Read the repository plan and rules, then change the generator where generated stubs need correction.
Run focused Python tests and relevant lint and generator checks; the full gate belongs to factory validation.
Focused number-form tests passed (122); pyright is clean after correcting exact-result fallback overloads, ctypes narrowing and test helper annotations. Fixed generated line wrapping and retained inspect.signature metadata through the function attribute dictionary; checking remaining linters next.
