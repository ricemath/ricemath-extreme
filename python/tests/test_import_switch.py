"""The import switch of pyrmextreme: the pyo3 module when present, else the ctypes layer."""

from __future__ import annotations

import importlib.util
import inspect
import json
import os
import subprocess
import sys
from pathlib import Path

import pytest
from pyrmextreme._functions import PUBLIC

MODULE = "pyrmextreme._native_pyo3"
# The gate sets this where the module must import (wheel venv). Other runs skip without it.
REQUIRED = os.environ.get("RICEMATH_EXTREME_PYO3") == "1"
ERRORS = (
    "ExtremeError",
    "InvalidInputError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
# Prints the layer in use and the public names; argv[1] == "block" hides the pyo3 module.
PROBE = """
import json, sys
if sys.argv[1] == "block":
    sys.modules["pyrmextreme._native_pyo3"] = None
import pyrmextreme as rx
print(json.dumps({
    "backend": rx.BACKEND,
    "all": sorted(rx.__all__),
    "error_module": rx.ExtremeError.__module__,
    "missing": [n for n in rx.__all__ if not hasattr(rx, n)],
}))
"""


def _probe(mode: str) -> dict[str, object]:
    """Import pyrmextreme in a fresh interpreter with this process's sys.path."""
    env = dict(os.environ)
    env["PYTHONPATH"] = os.pathsep.join(p for p in sys.path if p)
    result = subprocess.run(  # noqa: S603 - fixed interpreter and fixed probe text
        [sys.executable, "-c", PROBE, mode],
        capture_output=True,
        text=True,
        check=True,
        env=env,
        cwd=Path(__file__).resolve().parent,
        timeout=60,
    )
    return json.loads(result.stdout)


def _pyo3_present() -> bool:
    return importlib.util.find_spec(MODULE) is not None


def test_fallback_to_ctypes_keeps_public_names() -> None:
    """Given the pyo3 module cannot be imported, when pyrmextreme imports, then it uses ctypes."""
    blocked = _probe("block")
    assert blocked["backend"] == "ctypes"
    assert blocked["error_module"] == "pyrmextreme._errors"
    assert blocked["missing"] == []
    expected = sorted(
        [*ERRORS, "Kind", "LMoments", "LibraryNotFoundError", "Params", "__version__", *PUBLIC]
    )
    assert blocked["all"] == expected


def test_pyo3_in_use_when_present() -> None:
    """Given the pyo3 module is importable, when pyrmextreme imports, then it uses that module."""
    if not (REQUIRED or _pyo3_present()):
        pytest.skip(f"{MODULE} is not built")
    found = _probe("open")
    assert found["backend"] == "pyo3"
    assert found["error_module"] == MODULE
    assert found["missing"] == []
    assert found["all"] == _probe("block")["all"]


def test_same_signatures_and_error_classes() -> None:
    """Given both layers, when their public names are compared, then signatures and errors match."""
    if not (REQUIRED or _pyo3_present()):
        pytest.skip(f"{MODULE} is not built")
    from pyrmextreme import _errors, _native_pyo3  # noqa: PLC0415 - optional module

    for name, function in PUBLIC.items():
        native = getattr(_native_pyo3, name)
        assert inspect.signature(native) == inspect.signature(function), name
    for name in ERRORS:
        ctypes_class, pyo3_class = getattr(_errors, name), getattr(_native_pyo3, name)
        assert [c.__name__ for c in pyo3_class.__mro__] == [c.__name__ for c in ctypes_class.__mro__]
