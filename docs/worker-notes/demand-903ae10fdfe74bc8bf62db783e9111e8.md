Start: inspect python/ and uncertainty scope; assess feasibility of Python uncertain overloads.
Plan: add _uncertain.py in python/pyrmathextreme; wrap in-scope fns in _functions.py; NearLimitWarning; stubs; rust test tests/python_uncertain.rs? ; building capi in bg
capi built OK; writing python/pyrmathextreme/_uncertain.py
wrote _uncertain.py, wired _functions, stubs, errors; next: pytest python/tests/test_uncertain.py, rust runner, docs
lint clean, tests pass; running gate
