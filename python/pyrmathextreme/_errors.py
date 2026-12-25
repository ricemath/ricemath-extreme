"""Error classes: one per kind of the C result code."""

from __future__ import annotations

import enum

from ._native import LIB, Detail

BITS = {"expected": 1, "found": 2, "index": 4, "expected_value": 8, "found_value": 16}


class Kind(enum.IntEnum):
    """The kind in the low byte of a C result code."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NO_CONVERGENCE = 3
    NULL_POINTER = 4
    PANIC = 5
    UNKNOWN_ERROR = 6
    INVALID_STD_DEV = 7


class ExtremeError(Exception):
    """A failed call: the status and the detail of the C library."""

    def __init__(self, status: int, detail: Detail) -> None:
        self.status = status
        self.kind = LIB.rm_extreme_error_kind(status)
        self.kind_name = LIB.rm_extreme_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for key, bit in BITS.items():
            setattr(self, key, getattr(detail, key) if detail.set & bit else None)
        super().__init__(f"{self.kind_name} {self.name}: {self.reason}")


class InvalidInputError(ExtremeError, ValueError):
    """An input is not valid."""


class NoValueError(ExtremeError, ArithmeticError):
    """The result has no finite value."""


class NoConvergenceError(ExtremeError, ArithmeticError):
    """The iteration did not converge."""


class NullPointerError(ExtremeError, ValueError):
    """A pointer was null."""


class PanicError(ExtremeError, RuntimeError):
    """The library caught an internal error."""


class UnknownError(ExtremeError, RuntimeError):
    """The error is unknown to this version."""


CLASSES = {
    Kind.INVALID_INPUT: InvalidInputError,
    Kind.INVALID_STD_DEV: InvalidInputError,
    Kind.NO_VALUE: NoValueError,
    Kind.NO_CONVERGENCE: NoConvergenceError,
    Kind.NULL_POINTER: NullPointerError,
    Kind.PANIC: PanicError,
}


def check(code: int, detail: Detail) -> None:
    """Raise the class of the kind when the C result code is not zero."""
    if code:
        raise CLASSES.get(LIB.rm_extreme_error_kind(code), UnknownError)(code, detail)
