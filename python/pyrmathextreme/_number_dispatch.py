"""Shared type selection for generated Python number forms."""

from __future__ import annotations

import ctypes
import inspect
import sys
from fractions import Fraction
from functools import wraps
from typing import TYPE_CHECKING

from . import _errors, _native
from ._functions import _TABLE, PUBLIC

if TYPE_CHECKING:
    from collections.abc import Callable


class _Ratio(ctypes.Structure):
    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _float32(value: object) -> bool:
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _checked_float(value: object) -> float:
    result = float(value)  # type: ignore[arg-type]
    if isinstance(value, int) and result != value:
        message = "integer cannot be represented exactly as float64"
        raise ValueError(message)
    return result


def _ratio(value: int | Fraction) -> _Ratio:
    number = Fraction(value)
    if not -(2**63) <= number.numerator < 2**63 or not 0 < number.denominator < 2**63:
        message = "ratio numerator and denominator must fit signed 64-bit integers"
        raise ValueError(message)
    return _Ratio(number.numerator, number.denominator)


def _leaves(value: object) -> list:
    if isinstance(value, (tuple, list)):
        return [v for item in value for v in _leaves(item)]
    return [value]


def _convert(value: object) -> object:
    if isinstance(value, (tuple, list)):
        return tuple(_convert(item) for item in value)
    return _checked_float(value)


def _ratio_call(function: Callable, values: tuple, *, exact: bool) -> object:
    out = _Ratio() if exact else ctypes.c_double()
    detail = _native.Detail()
    code = function(*(_ratio(value) for value in values), ctypes.byref(out), ctypes.byref(detail))
    try:
        _errors.check(code, detail)
    except _errors.ExtremeError as error:
        backend = sys.modules.get("pyrmathextreme._native_pyo3")
        if backend is None:
            raise
        wrapped = getattr(backend, type(error).__name__)(str(error))
        wrapped.__dict__.update(error.__dict__)
        raise wrapped from None
    return Fraction(out.num, out.den) if exact else out.value


def _wrap(name: str, public: dict, forms: tuple) -> Callable:
    single, ratio, ratio_name, _integer_name = forms
    plain = public[name]
    narrow = public.get(name + "_f32") if single else None
    signature = inspect.signature(PUBLIC[name])
    names = next(names.split() for key, names, _ in _TABLE if key == name)
    real = [i for i, arg in enumerate(names) if arg not in ("r", "run", "k")]
    function = None
    if ratio_name:
        function = getattr(_native.LIB, ratio_name)
        function.argtypes = [_Ratio] * len(names) + [
            ctypes.POINTER(_Ratio if ratio == "exact" else ctypes.c_double),
            ctypes.POINTER(_native.Detail),
        ]
        function.restype = ctypes.c_int32

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        values = signature.bind(*args, **kwargs).args
        values = tuple(
            tuple(tuple(row) for row in value)
            if names[i] == "cov"
            else tuple(value)
            if names[i] == "data"
            else value
            for i, value in enumerate(values)
        )
        leaves = [v for i in real for v in _leaves(values[i])]
        if any(isinstance(v, bool) for v in leaves) or any(
            isinstance(v, bool) for i, v in enumerate(values) if i not in real
        ):
            message = "bool is not a numeric input"
            raise TypeError(message)
        if leaves and all(_float32(v) for v in leaves) and narrow is not None:
            return narrow(*values)
        if any(isinstance(v, (int, Fraction)) for v in leaves):
            if function is not None and all(isinstance(v, (int, Fraction)) for v in leaves):
                return _ratio_call(function, values, exact=ratio == "exact")
            values = tuple(_convert(v) if i in real else v for i, v in enumerate(values))
        return plain(*values)

    call.__signature__ = signature  # type: ignore[attr-defined]
    return call
