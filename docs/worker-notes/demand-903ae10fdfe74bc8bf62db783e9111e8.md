Start: inspect python/ and uncertainty scope; assess feasibility of Python uncertain overloads.
Plan: add _uncertain.py in python/pyrmathextreme; wrap in-scope fns in _functions.py; NearLimitWarning; stubs; rust test tests/python_uncertain.rs? ; building capi in bg
capi built OK; writing python/pyrmathextreme/_uncertain.py
wrote _uncertain.py, wired _functions, stubs, errors; next: pytest python/tests/test_uncertain.py, rust runner, docs
lint clean, tests pass; running gate
- 2026-12-25T09:26:42Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-903ae10fdfe74bc8bf62db783e9111e8.md, python/pyrmathextreme/__init__.py, python/pyrmathextreme/__init__.pyi, python/pyrmathextreme/_errors.py, python/pyrmathextreme/_functions.py, python/pyrmathextreme/_uncertain.py, python/tests/test_import_switch.py, python/tests/test_uncertain.py, tests/python_uncertain.rs.
- 2026-12-25T09:27:42Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-903ae10fdfe74bc8bf62db783e9111e8.md, python/pyrmathextreme/__init__.py, python/pyrmathextreme/__init__.pyi, python/pyrmathextreme/_errors.py, python/pyrmathextreme/_functions.py, python/pyrmathextreme/_uncertain.py, python/tests/test_import_switch.py, python/tests/test_uncertain.py, tests/python_uncertain.rs.
