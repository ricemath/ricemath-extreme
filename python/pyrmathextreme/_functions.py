"""The public functions, made from one table by one factory."""

from __future__ import annotations

import ctypes
import inspect
import math
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from . import _native, _uncertain
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable


@dataclass(frozen=True)
class Params:
    """Parameters of a fit: location, scale and shape."""

    loc: float
    scale: float
    shape: float


@dataclass(frozen=True)
class LMoments:
    """L-location, L-scale, third L-moment and L-skewness."""

    l1: float
    l2: float
    l3: float
    t3: float


# Name, parameter names in C order, shape of the result: () one number, (n,) a vector,
# (n, m) a matrix of n rows, None a Params.
_TABLE: tuple[tuple[str, str, tuple[int, ...] | str | None], ...] = (
    *(
        (f"{m}_{f}", "x loc scale shape", ())
        for m in ("gev", "gpd")
        for f in ("pdf", "ln_pdf", "cdf", "sf")
    ),
    *((f"{m}_quantile", "p loc scale shape", ()) for m in ("gev", "gpd")),
    ("gev_log_likelihood", "data loc scale shape", ()),
    ("gpd_log_likelihood", "data threshold scale shape", ()),
    ("gev_r_largest_log_likelihood", "data r loc scale shape", ()),
    ("point_process_log_likelihood", "data threshold blocks loc scale shape", ()),
    ("gev_score", "data loc scale shape", (3,)),
    ("gev_observed_information", "data loc scale shape", (3, 3)),
    ("gpd_score", "data threshold scale shape", (2,)),
    ("gpd_observed_information", "data threshold scale shape", (2, 2)),
    ("gpd_fit_mle", "data threshold", None),
    ("gpd_profile_log_likelihood", "data threshold shape", (2,)),
    ("gpd_shape_profile_interval", "data threshold critical", (2,)),
    *((f"{m}_{f}", "loc scale shape", ()) for m in ("gev", "gpd") for f in ("mean", "variance")),
    ("gev_l_moments", "loc scale shape", "LMoments"),
    ("gev_l_kurtosis", "shape", ()),
    ("gev_return_level", "period loc scale shape", ()),
    ("gev_return_level_gradient", "period loc scale shape", (3,)),
    ("gev_return_level_variance", "period loc scale shape cov", ()),
    ("gev_return_level_interval", "period loc scale shape cov z", (2,)),
    ("gev_return_period", "level loc scale shape", ()),
    ("gpd_l_moments", "loc scale shape", "LMoments"),
    ("gpd_l_kurtosis", "shape", ()),
    ("gpd_return_level", "period rate threshold scale shape", ()),
    ("gpd_return_level_gradient", "period rate threshold scale shape", (3,)),
    ("gpd_return_level_variance", "period rate threshold scale shape cov", ()),
    ("gpd_return_level_interval", "period rate threshold scale shape cov z", (2,)),
    ("gpd_return_period", "level rate threshold scale shape", ()),
    ("sample_l_moments", "data", "LMoments"),
    ("gev_fit_pwm", "data", None),
    ("gpd_fit_pwm", "data threshold", None),
    ("gev_fit_mle", "data", None),
    ("runs_cluster_count", "data threshold run", ()),
    ("runs_extremal_index", "data threshold run", ()),
    ("intervals_extremal_index", "data threshold", ()),
    ("mean_excess", "data threshold", ()),
    ("gpd_mean_excess", "level threshold scale shape", ()),
    ("hill_estimator", "data k", ()),
    ("moment_estimator", "data k", ()),
    ("pickands_estimator", "data k", ()),
)
_ANNOTATIONS = {
    "data": "Sequence[float]",
    "cov": "Sequence[Sequence[float]]",
    "r": "int",
    "run": "int",
    "k": "int",
}


# Register exports appended after the initial binding table.
for _name, _kinds, _out in (
    ("gev_l_kurtosis", "d", "s"),
    ("gev_return_level_interval", "ddddcd", "a"),
    ("gev_return_period", "dddd", "s"),
    ("gpd_l_kurtosis", "d", "s"),
    ("gpd_return_level_interval", "dddddcd", "a"),
    ("gpd_return_period", "ddddd", "s"),
    ("runs_cluster_count", "Ddz", "z"),
    ("runs_extremal_index", "Ddz", "s"),
    ("intervals_extremal_index", "Dd", "s"),
    ("hill_estimator", "Dz", "s"),
    ("moment_estimator", "Dz", "s"),
    ("pickands_estimator", "Dz", "s"),
):
    _native.PROTOTYPES[_name] = (_kinds, _out)
    for _suffix in ("", "_f32"):
        _function = getattr(_native.LIB, _native.PREFIX + _name + _suffix)
        _types = _native.argtypes(_kinds, _out, _suffix)
        if _out == "z":
            _types[-2] = ctypes.POINTER(ctypes.c_size_t)
        _function.argtypes = _types
        _function.restype = ctypes.c_int32


def _inputs(kinds: str, args: tuple, kind_of: type) -> list[object]:
    number: Any = kind_of
    values: list[object] = []
    for kind, value in zip(kinds, args, strict=True):
        if kind == "D":
            try:
                data = [float(v) for v in value]  # type: ignore[attr-defined]
            except TypeError:
                if _uncertain.has_uncertain(tuple(value)):  # type: ignore[arg-type]
                    message = "uncertain values are not accepted in a sample array"
                    raise TypeError(message) from None
                raise
            values += [(number * len(data))(*data), len(data)]
        elif kind == "c":
            matrix = [list(row) for row in value]  # type: ignore[attr-defined]
            if len(matrix) != 3 or any(len(row) != 3 for row in matrix):
                message = "cov must be a 3 by 3 matrix"
                raise ValueError(message)
            values.append((number * 9)(*(float(v) for row in matrix for v in row)))
        else:
            if kind == "z" and not 0 <= int(value) <= ctypes.c_size_t(-1).value:
                message = "count must fit size_t"
                raise ValueError(message)
            values.append(int(value) if kind == "z" else float(value))
    return values


_GRADIENT = {"gev": ("loc", "scale", "shape"), "gpd": ("rate", "scale", "shape")}


def _propagator(
    name: str, names: str, shape: tuple[int, ...] | str | None, suffix: str, kinds: str
) -> Callable[[tuple], object] | None:
    """Return the uncertain-input path of a function, or None when it has none."""
    if set(kinds) != {"d"} or shape is None:
        return None
    cls = None
    if shape == "LMoments":
        fields = ("l1", "l2", "l3")
        cls = _uncertain.result_type("MeasuredLMoments", ("l1", "l2", "l3", "t3"))
    elif shape == (3,):
        fields = _GRADIENT[name[:3]]
        cls = _uncertain.result_type("MeasuredGradient", fields)
    elif shape == ():
        fields = ("value",)
    else:
        return None
    return _uncertain.make(name, suffix, tuple(names.split()), fields, cls)


def _make(
    name: str,
    names: str,
    shape: tuple[int, ...] | str | None,
    suffix: str,
) -> Callable[..., Any]:
    kinds = _native.PROTOTYPES[name][0]
    single = suffix == "_f32"
    number: Any = ctypes.c_float if single else ctypes.c_double
    output = _native.PROTOTYPES[name][1]
    function = getattr(_native.LIB, f"{_native.PREFIX}{name}{suffix}")
    signature = inspect.Signature(
        [
            inspect.Parameter(
                n,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=_ANNOTATIONS.get(n, "float"),
            )
            for n in names.split()
        ],
        return_annotation="Params"
        if shape is None
        else "LMoments"
        if shape == "LMoments"
        else "int"
        if output == "z"
        else "float | tuple",
    )

    propagate = _propagator(name, names, shape, suffix, kinds)

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).args
        try:
            values = _inputs(kinds, bound, number)
        except TypeError:
            if propagate is None or not _uncertain.has_uncertain(bound):
                raise
            return propagate(bound)
        out: Any
        if shape is None:
            out = (_native.ParamsF32 if single else _native.Params)()
        elif isinstance(shape, str):
            out = (_native.LMomentsF32 if single else _native.LMoments)()
        else:
            unit: Any = ctypes.c_size_t if output == "z" else number
            out = (unit * math.prod(shape))()
        detail = _native.Detail()
        outputs = [ctypes.byref(out)] if shape is None or shape == "LMoments" else [out]
        if output == "g":
            outputs = [
                ctypes.cast(ctypes.byref(out, i * ctypes.sizeof(number)), ctypes.POINTER(number))
                for i in range(3)
            ]
        check(function(*values, *outputs, ctypes.byref(detail)), detail)
        if shape is None:
            return Params(out.loc, out.scale, out.shape)
        if isinstance(shape, str):
            return LMoments(out.l1, out.l2, out.l3, out.t3)
        flat = list(out)
        if len(shape) == 2:
            width = shape[1]
            return tuple(tuple(flat[i : i + width]) for i in range(0, len(flat), width))
        return flat[0] if shape == () else tuple(flat)

    call.__name__ = call.__qualname__ = name + suffix
    call.__doc__ = f"Call {_native.PREFIX}{name}{suffix}; raise ExtremeError on failure."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


PUBLIC = {
    name + suffix: _make(name, names, shape, suffix)
    for name, names, shape in _TABLE
    for suffix in ("", "_f32")
}
