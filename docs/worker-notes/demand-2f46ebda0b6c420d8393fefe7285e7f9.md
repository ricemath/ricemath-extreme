# Worker notes: EXTREME-PYTHON-PYO3-PYRMEXTREME-3

Plan: switch python/pyproject.toml to maturin (pyo3, abi3, module pyrmextreme._native_pyo3),
make __init__.py prefer the pyo3 module with ctypes fallback, run test_replay through both backends,
add test_import_switch.py, rewrite wheels.yml with maturin-action (same platforms, no publish),
update the gate wheel step (build wheel, fresh venv, check import + replay), document in docs/python.md.

- read the package, pyproject, gate wheel step, wheels.yml.
