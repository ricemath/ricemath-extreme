Attempt: fix post-check findings (pyright, refurb) on the pyo3 import switch.
- __init__.py: import _native_pyo3 by importlib (stub without source), PUBLIC.copy().
- __init__.pyi: declare BACKEND so test_replay.py sees it.
- test_import_switch.py: cast None to ModuleType; _shape takes a Callable.
Next: run ruff, pyright, pytest, then tools/gate.sh.
