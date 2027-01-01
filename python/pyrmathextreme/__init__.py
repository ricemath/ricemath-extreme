"""Extreme value distributions from Rust: the pyo3 module, or the ctypes layer as fallback.

The package imports the compiled module `pyrmathextreme._native_pyo3` when it is present (the
wheel holds it). If it cannot be imported, the package uses the ctypes layer over the C library.
`BACKEND` names the layer in use: "pyo3" or "ctypes". The public names are the same in both.
"""

from __future__ import annotations

import importlib

from . import _errors
from ._errors import Kind
from ._functions import PUBLIC, LMoments, Params
from ._native import LIB, LibraryNotFoundError
from ._number_forms import _install
from ._uncertain import NearLimitWarning

try:
    # The compiled module has a stub but no source, so it is imported by name.
    _backend = importlib.import_module(f"{__name__}._native_pyo3")
except ImportError:
    _backend = _errors
    BACKEND: str = "ctypes"
    _public = PUBLIC.copy()
else:
    BACKEND = "pyo3"
    _public = {name: getattr(_backend, name) for name in PUBLIC}

ExtremeError = _backend.ExtremeError
InvalidInputError = _backend.InvalidInputError
NoConvergenceError = _backend.NoConvergenceError
NoValueError = _backend.NoValueError
NullPointerError = _backend.NullPointerError
PanicError = _backend.PanicError
UnknownError = _backend.UnknownError

__version__: str = LIB.rm_extreme_version().decode()

_public.update(_install(_public))
globals().update(_public)
__all__ = [
    "ExtremeError",
    "InvalidInputError",
    "Kind",
    "LMoments",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Params",
    "UnknownError",
    "__version__",
]

__all__ += list(PUBLIC)
