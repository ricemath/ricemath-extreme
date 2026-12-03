"""Extreme value distributions over the C library, with ctypes and the standard library only."""

from __future__ import annotations

from ._errors import (
    ExtremeError,
    InvalidInputError,
    Kind,
    NoConvergenceError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ._functions import PUBLIC, LMoments, Params
from ._native import LIB, LibraryNotFoundError

__version__: str = LIB.rm_extreme_version().decode()
globals().update(PUBLIC)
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
