"""Uncertain scalar inputs: duck-typed `nominal` and `std_dev`, C `_propagate` calls.

Nothing here runs for plain numbers. The caller's own operators build each result as the
nominal value plus the sum of gradient-weighted deviations from the input nominals.
"""

from __future__ import annotations

import ctypes
import warnings
from contextlib import suppress
from typing import TYPE_CHECKING, Any

from . import _native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator, Sequence

NOTE_NEAR_LIMIT = 1
NOTE_UNAVAILABLE = 2


class NearLimitWarning(UserWarning):
    """A valid result lies near a limit, a corner or a seam of an input."""


class MeasuredOut(ctypes.Structure):
    """Mirror of `rm_measured_out`."""

    _fields_ = (("value", ctypes.c_double), ("std_dev", ctypes.c_double), ("note", ctypes.c_int32))


class MeasuredOutF32(ctypes.Structure):
    """Mirror of `rm_measured_out_f32`."""

    _fields_ = (("value", ctypes.c_float), ("std_dev", ctypes.c_float), ("note", ctypes.c_int32))


class Measured:
    """A result with several fields: unavailable fields are None, `unavailable` names why."""

    _names: tuple[str, ...] = ()

    def __init__(self, values: dict[str, Any], unavailable: dict[str, str]) -> None:
        for key in self._names:
            setattr(self, key, values.get(key))
        self.unavailable = unavailable

    def __iter__(self) -> Iterator[object]:
        return iter(getattr(self, key) for key in self._names)

    def __repr__(self) -> str:
        body = ", ".join(f"{key}={getattr(self, key)!r}" for key in self._names)
        return f"{type(self).__name__}({body}, unavailable={self.unavailable!r})"


def result_type(name: str, fields: tuple[str, ...]) -> type[Measured]:
    """Make a result class with the given field names."""
    return type(name, (Measured,), {"_names": fields})


def _split(arg: object) -> tuple[float, float, object | None]:
    """Return nominal, std_dev and the object itself (None when the argument is a number)."""
    with suppress(TypeError):
        return float(arg), 0.0, None  # type: ignore[arg-type]
    if not (hasattr(arg, "nominal") and hasattr(arg, "std_dev")):
        raise TypeError
    return float(arg.nominal), float(arg.std_dev), arg  # type: ignore[attr-defined]


def has_uncertain(args: tuple) -> bool:
    """Return True when some argument is a non-number with `nominal` and `std_dev`."""
    for arg in args:
        try:
            float(arg)
        except (TypeError, ValueError):
            if hasattr(arg, "nominal") and hasattr(arg, "std_dev"):
                return True
    return False


def _correlation(items: list[tuple[float, float, object | None]]) -> list[float] | None:
    count = len(items)
    matrix = [1.0 if i == j else 0.0 for i in range(count) for j in range(count)]
    linked = False
    for i, (_, sd_i, a) in enumerate(items):
        facility = getattr(type(a), "covariance", None) if a is not None else None
        if facility is None:
            continue
        for j, (_, sd_j, b) in enumerate(items):
            if i == j or b is None or sd_i <= 0.0 or sd_j <= 0.0:
                continue
            matrix[i * count + j] = float(a.covariance(b)) / (sd_i * sd_j)  # type: ignore[attr-defined]
            linked = True
    return matrix if linked else None


def _assemble(
    spec: tuple[str, tuple[str, ...], tuple[str, ...], type[Measured] | None],
    items: list[tuple[float, float, object | None]],
    raw: tuple[Sequence[float], list[Any], ctypes.Structure, Callable[[int], bytes]],
) -> object:
    """Build the caller-typed result of each available output and collect the unavailable ones."""
    name, names, fields, cls = spec
    grad, outs, detail, note_text = raw
    count = len(items)
    built: dict[str, Any] = {}
    unavailable: dict[str, str] = {}
    for k, (field, out) in enumerate(zip(fields, outs, strict=True)):
        kind = out.note & 255
        if kind == NOTE_UNAVAILABLE:
            reason = note_text(out.note).decode()
            if detail.field.decode() == field and detail.reason:
                reason = detail.reason.decode()
            unavailable[field] = reason
            continue
        if kind == NOTE_NEAR_LIMIT:
            position = (out.note >> 8) - 1
            label = names[position] if 0 <= position < len(names) else "input"
            warnings.warn(
                f"{name}: {field} is near a limit of input {label}",
                NearLimitWarning,
                stacklevel=5,
            )
        total: Any = None
        for j, (nominal, _, obj) in enumerate(items):
            if obj is None:
                continue
            term = float(grad[k * count + j]) * (obj - nominal)  # type: ignore[operator]
            total = term if total is None else total + term
        built[field] = float(out.value) + total
    if cls is None:
        return built[fields[0]]
    for field in cls._names:
        if field not in fields:
            unavailable[field] = "no propagated output for this field"
    return cls(built, unavailable)


def make(
    name: str,
    suffix: str,
    names: tuple[str, ...],
    fields: tuple[str, ...],
    cls: type[Measured] | None,
) -> Callable[[tuple], object] | None:
    """Return `propagate(args)` for one function, or None when the C library lacks it."""
    function = getattr(_native.LIB, f"{_native.PREFIX}{name}{suffix}_propagate", None)
    if function is None:
        return None
    spec = (name, names, fields, cls)
    single = suffix == "_f32"
    number: Any = ctypes.c_float if single else ctypes.c_double
    out_type = MeasuredOutF32 if single else MeasuredOut
    ptr = ctypes.POINTER
    function.argtypes = [
        ptr(number),
        ptr(number),
        ptr(ctypes.c_double),
        *[ptr(out_type)] * len(fields),
        ptr(number),
        ptr(_native.Detail),
    ]
    function.restype = ctypes.c_int32
    note_text = _native.LIB.rm_extreme_note_text
    note_text.restype = ctypes.c_char_p
    note_text.argtypes = [ctypes.c_int32]

    def propagate(args: tuple) -> object:
        items = [_split(a) for a in args]
        count = len(items)
        values = (number * count)(*(i[0] for i in items))
        sds = (number * count)(*(i[1] for i in items))
        matrix = _correlation(items)
        corr = (ctypes.c_double * (count * count))(*matrix) if matrix else None
        outs = [out_type() for _ in fields]
        grad = (number * (len(fields) * count))()
        detail = _native.Detail()
        code = function(
            values,
            sds,
            corr,
            *[ctypes.byref(o) for o in outs],
            grad,
            ctypes.byref(detail),
        )
        check(code, detail)
        return _assemble(spec, items, (grad, outs, detail, note_text))

    return propagate
