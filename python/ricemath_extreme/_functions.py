"""The public functions, made from one table by one factory."""

from __future__ import annotations

import ctypes
import inspect
import math
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from . import _native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable


@dataclass(frozen=True)
class Params:
    """Parameters of a fit: location, scale and shape."""

    loc: float
    scale: float
    shape: float


# Name, parameter names in C order, shape of the result: () one number, (n,) a vector,
# (n, m) a matrix of n rows, None a Params.
_TABLE: tuple[tuple[str, str, tuple[int, ...] | None], ...] = (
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
)
_ANNOTATIONS = {"data": "Sequence[float]", "r": "int"}


def _make(
    name: str,
    names: str,
    shape: tuple[int, ...] | None,
    suffix: str,
) -> Callable[..., Any]:
    kinds = _native.PROTOTYPES[name][0]
    single = suffix == "_f32"
    number = ctypes.c_float if single else ctypes.c_double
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
        return_annotation="Params" if shape is None else "float | tuple",
    )

    def call(*args: object, **kwargs: object) -> object:
        values: list[object] = []
        for kind, value in zip(kinds, signature.bind(*args, **kwargs).args, strict=True):
            if kind == "D":
                data = [float(v) for v in value]  # type: ignore[attr-defined]
                values += [(number * len(data))(*data), len(data)]
            else:
                values.append(int(value) if kind == "z" else float(value))
        if shape is None:
            out = (_native.ParamsF32 if single else _native.Params)()
        else:
            out = (number * math.prod(shape))()
        detail = _native.Detail()
        check(function(*values, ctypes.byref(out), ctypes.byref(detail)), detail)
        if shape is None:
            return Params(out.loc, out.scale, out.shape)
        flat = list(out)
        if len(shape) == 2:
            return tuple(tuple(flat[i : i + shape[1]]) for i in range(0, len(flat), shape[1]))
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
