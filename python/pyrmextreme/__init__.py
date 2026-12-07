"""Extreme value distributions from Rust: the pyo3 module, or the ctypes layer as fallback.

The package imports the compiled module `pyrmextreme._native_pyo3` when it is present (the
wheel holds it). If it cannot be imported, the package uses the ctypes layer over the C library.
`BACKEND` names the layer in use: "pyo3" or "ctypes". The public names are the same in both.
"""

from __future__ import annotations

from . import _errors
from ._errors import Kind
from ._functions import PUBLIC, LMoments, Params
from ._native import LIB, LibraryNotFoundError

try:
    from . import _native_pyo3 as _backend
except ImportError:
    _backend = _errors
    BACKEND: str = "ctypes"
    _public = dict(PUBLIC)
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
globals().update(_public)
__all__ = [
    "ExtremeError",
    "InvalidInputError",
    "Kind",
    "LMoments",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Params",
    "UnknownError",
    "__version__",
]

__all__ += list(PUBLIC)
