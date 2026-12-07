Attempt: fix post-check findings (pyright, refurb) on the pyo3 import switch.
- __init__.py: import _native_pyo3 by importlib (stub without source), PUBLIC.copy().
- __init__.pyi: declare BACKEND so test_replay.py sees it.
- test_import_switch.py: cast None to ModuleType; _shape takes a Callable.
Next: run ruff, pyright, pytest, then tools/gate.sh.
- ruff check clean. pytest import_switch + replay: 2 passed, 3 skipped (pyo3 not built), 2 need RICEMATH_EXTREME_RESULTS (gate env).
- pyright and tools/gate.sh were refused by the permission layer here; not run in this session.
- Last: fixes committed; the gate must confirm GATE GREEN.
