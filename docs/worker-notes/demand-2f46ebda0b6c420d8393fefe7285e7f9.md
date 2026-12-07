# Worker notes: EXTREME-PYTHON-PYO3-PYRMEXTREME-3

Plan: switch python/pyproject.toml to maturin (pyo3, abi3, module pyrmextreme._native_pyo3),
make __init__.py prefer the pyo3 module with ctypes fallback, run test_replay through both backends,
add test_import_switch.py, rewrite wheels.yml with maturin-action (same platforms, no publish),
update the gate wheel step (build wheel, fresh venv, check import + replay), document in docs/python.md.

- read the package, pyproject, gate wheel step, wheels.yml.
- wrote maturin pyproject (C lib copied into pyrmextreme/_lib before build), __init__ switch (BACKEND), test_import_switch.py, replay backend test, gate wheel step, wheels.yml with maturin-action; removed setup.py.
- gate run 1 failed: lint standard forbids noqa; ruff S603 on subprocess -> probe in-process via sys.modules. Gate run 2 in progress.
- gate run 2 failed: test_example needs section "## Why ctypes" -> kept that title. Run 3 failed on a transient B023 in the new tools/bench_python_overhead.py (fixed). Gate run 4 in progress; then measure overhead and fill docs table.
- 2026-12-07T22:05:55Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2f46ebda0b6c420d8393fefe7285e7f9.md, python/pyproject.toml, python/pyrmextreme/__init__.py, python/setup.py, python/tests/test_import_switch.py, python/tests/test_replay.py, tools/bench_python_overhead.py, tools/gate.sh.
- 2026-12-07T22:06:56Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2f46ebda0b6c420d8393fefe7285e7f9.md, python/pyproject.toml, python/pyrmextreme/__init__.py, python/setup.py, python/tests/test_import_switch.py, python/tests/test_replay.py, tools/bench_python_overhead.py, tools/gate.sh.
- 2026-12-07T22:07:56Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2f46ebda0b6c420d8393fefe7285e7f9.md, python/pyproject.toml, python/pyrmextreme/__init__.py, python/setup.py, python/tests/test_import_switch.py, python/tests/test_replay.py, tools/bench_python_overhead.py, tools/gate.sh.
- 2026-12-07T22:08:57Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2f46ebda0b6c420d8393fefe7285e7f9.md, python/pyproject.toml, python/pyrmextreme/__init__.py, python/setup.py, python/tests/test_import_switch.py, python/tests/test_replay.py, tools/bench_python_overhead.py, tools/gate.sh.
- 2026-12-07T22:10:57Z launcher: no commit for 60 s; 635 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2f46ebda0b6c420d8393fefe7285e7f9.md, python/pyproject.toml, python/pyrmextreme/__init__.py, python/setup.py, python/tests/test_import_switch.py, python/tests/test_replay.py, tools/bench_python_overhead.py, tools/gate.sh.
- 2026-12-07T22:11:58Z launcher: no commit for 60 s; 695 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-2f46ebda0b6c420d8393fefe7285e7f9.md, python/pyproject.toml, python/pyrmextreme/__init__.py, python/setup.py, python/tests/test_import_switch.py, python/tests/test_replay.py, tools/bench_python_overhead.py, tools/gate.sh.
