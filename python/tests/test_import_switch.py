"""The import switch of pyrmathextreme: the pyo3 module when present, else the ctypes layer."""

from __future__ import annotations

import importlib
import importlib.util
import inspect
import os
import sys
from typing import TYPE_CHECKING

import pytest
from pyrmathextreme._functions import PUBLIC

if TYPE_CHECKING:
    from collections.abc import Callable

PACKAGE = "pyrmathextreme"
MODULE = "pyrmathextreme._native_pyo3"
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


def _probe(*, block: bool) -> dict[str, object]:
    """Import pyrmathextreme again, pyo3 module hidden if `block`; then restore sys.modules.

    A pyo3 module initialises once per process, so a loaded pyo3 module stays in sys.modules.
    """
    saved = {k: v for k, v in sys.modules.items() if k == PACKAGE or k.startswith(PACKAGE + ".")}
    for name in saved:
        if name != MODULE:
            del sys.modules[name]
    if block:
        # A None entry makes the import raise ImportError, as a missing module does.
        # vars(sys) gives the untyped dict view, so the None entry needs no cast.
        vars(sys)["modules"][MODULE] = None
    try:
        rx = importlib.import_module(PACKAGE)
        return {
            "backend": rx.BACKEND,
            "all": sorted(rx.__all__),
            "error_module": rx.ExtremeError.__module__,
            "missing": [n for n in rx.__all__ if not hasattr(rx, n)],
        }
    finally:
        for name in [k for k in sys.modules if k == PACKAGE or k.startswith(PACKAGE + ".")]:
            if name not in saved or name == MODULE:
                sys.modules.pop(name)
        sys.modules.update(saved)


def _shape(function: Callable[..., object]) -> list[tuple[str, object, object]]:
    """Return name, kind and default of each parameter (a built-in has no annotations)."""
    parameters = inspect.signature(function).parameters.values()
    return [(p.name, p.kind, p.default) for p in parameters]


def _pyo3_present() -> bool:
    return MODULE in sys.modules or importlib.util.find_spec(MODULE) is not None


def test_fallback_to_ctypes_keeps_public_names() -> None:
    """Given no pyo3 module, when pyrmathextreme imports, then it uses ctypes."""
    blocked = _probe(block=True)
    assert blocked["backend"] == "ctypes"
    assert blocked["error_module"] == "pyrmathextreme._errors"
    assert blocked["missing"] == []
    expected = sorted(
        [
            *ERRORS,
            "Kind",
            "LMoments",
            "LibraryNotFoundError",
            "NearLimitWarning",
            "Params",
            "__version__",
            *PUBLIC,
        ]
    )
    assert blocked["all"] == expected


def test_pyo3_in_use_when_present() -> None:
    """Given the pyo3 module is importable, when pyrmathextreme imports, then use it."""
    if not (REQUIRED or _pyo3_present()):
        pytest.skip(f"{MODULE} is not built")
    found = _probe(block=False)
    assert found["backend"] == "pyo3"
    assert found["error_module"] == MODULE
    assert found["missing"] == []
    assert found["all"] == _probe(block=True)["all"]


def test_same_signatures_and_error_classes() -> None:
    """Given both layers, when their public names are compared, then signatures and errors match."""
    if not (REQUIRED or _pyo3_present()):
        pytest.skip(f"{MODULE} is not built")
    errors = importlib.import_module("pyrmathextreme._errors")
    native = importlib.import_module(MODULE)
    for name, function in PUBLIC.items():
        assert _shape(getattr(native, name)) == _shape(function), name
    for name in ERRORS:
        ctypes_mro = [c.__name__ for c in getattr(errors, name).__mro__]
        assert [c.__name__ for c in getattr(native, name).__mro__] == ctypes_mro, name
