"""Locate the C library, mirror its structs and declare every prototype."""

from __future__ import annotations

import ctypes
import importlib.util
import os
import sys
from pathlib import Path

ENV = "RICEMATH_EXTREME_LIB"
PREFIX = "rm_extreme_"


class LibraryNotFoundError(OSError):
    """The C library is not at the environment path, in _lib/, in the build directory or in the pyo3 module."""


class Detail(ctypes.Structure):
    """Mirror of `rm_extreme_error_detail`; each call makes its own."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


def _struct(name: str, kind: type, fields: str) -> type[ctypes.Structure]:
    return type(name, (ctypes.Structure,), {"_fields_": [(f, kind) for f in fields.split()]})


Params = _struct("Params", ctypes.c_double, "loc scale shape")
ParamsF32 = _struct("ParamsF32", ctypes.c_float, "loc scale shape")
LMoments = _struct("LMoments", ctypes.c_double, "l1 l2 l3 t3")
LMomentsF32 = _struct("LMomentsF32", ctypes.c_float, "l1 l2 l3 t3")

# Name, C argument kinds, output kind, in the export order of capi/src/lib.rs.
# Kinds: d number, D data pointer and length, z size_t, c cov pointer.
# Outputs: s one value, p params, l L-moments, g three values, a an array of values.
_ROWS = (
    ("sample_l_moments", "D", "l"),
    ("gev_fit_pwm", "D", "p"),
    ("gpd_fit_pwm", "Dd", "p"),
    ("gev_fit_mle", "D", "p"),
    ("gpd_fit_mle", "Dd", "p"),
    ("gev_log_likelihood", "Dddd", "s"),
    ("gpd_log_likelihood", "Dddd", "s"),
    ("mean_excess", "Dd", "s"),
    ("gev_return_level", "dddd", "s"),
    ("gpd_return_level", "ddddd", "s"),
    ("gpd_mean_excess", "dddd", "s"),
    ("gev_return_level_gradient", "dddd", "g"),
    ("gev_return_level_variance", "ddddc", "s"),
    ("gpd_return_level_gradient", "ddddd", "g"),
    ("gpd_return_level_variance", "dddddc", "s"),
    *(
        (f"{m}_{f}", "dddd", "s")
        for m in ("gev", "gpd")
        for f in ("pdf", "ln_pdf", "cdf", "sf", "quantile")
    ),
    *((f"{m}_{f}", "ddd", "s") for m in ("gev", "gpd") for f in ("mean", "variance")),
    ("gev_l_moments", "ddd", "l"),
    ("gpd_l_moments", "ddd", "l"),
    ("gev_r_largest_log_likelihood", "Dzddd", "s"),
    ("point_process_log_likelihood", "Dddddd", "s"),
    ("gev_score", "Dddd", "a"),
    ("gev_observed_information", "Dddd", "a"),
    ("gpd_score", "Dddd", "a"),
    ("gpd_observed_information", "Dddd", "a"),
    ("gpd_profile_log_likelihood", "Ddd", "a"),
    ("gpd_shape_profile_interval", "Ddd", "a"),
)
PROTOTYPES = {name: (kinds, out) for name, kinds, out in _ROWS}
FIXED = {
    "error_kind": ((ctypes.c_int32,), ctypes.c_int32),
    "error_kind_name": ((ctypes.c_int32,), ctypes.c_char_p),
    "version": ((), ctypes.c_char_p),
}


def argtypes(kinds: str, out: str, suffix: str) -> list[type]:
    """Return the ctypes argument types of one C function at one precision."""
    single = suffix == "_f32"
    number = ctypes.c_float if single else ctypes.c_double
    params = ParamsF32 if single else Params
    moments = LMomentsF32 if single else LMoments
    ptr = ctypes.POINTER
    types: list[type] = []
    for kind in kinds:
        if kind == "D":
            types += [ptr(number), ctypes.c_size_t]
        else:
            types.append({"d": number, "z": ctypes.c_size_t, "c": ptr(number)}[kind])
    outputs = {"p": [ptr(params)], "l": [ptr(moments)], "g": [ptr(number)] * 3}
    return [*types, *outputs.get(out, [ptr(number)]), ptr(Detail)]


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    prefix = "" if sys.platform == "win32" else "lib"
    return f"{prefix}ricemath_extreme_capi{suffix}"


def _wheel_path() -> Path:
    return Path(__file__).resolve().parent / "_lib" / library_name()


def _package_dir() -> Path:
    return Path(__file__).resolve().parent


def _default_path() -> Path:
    root = Path(__file__).resolve().parents[2]
    return root / "target" / "release" / library_name()


def _module_path() -> Path | None:
    """Return the file of the pyo3 module (found, not imported), or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or not spec.origin or not Path(spec.origin).is_file():
        return None
    return Path(spec.origin)


def _find() -> Path:
    if os.environ.get(ENV):
        path = Path(os.environ[ENV])
        if path.is_file():
            return path
        msg = (
            f"no C library at {path} (from {ENV}); unset {ENV} to use "
            f"{_wheel_path()} (installed wheel), {_default_path()} (cargo build) "
            f"or the pyo3 module file ({_module_path()})"
        )
        raise LibraryNotFoundError(msg)
    for path in (_wheel_path(), _default_path()):
        if path.is_file():
            return path
    module = _module_path()
    if module is not None:
        return module
    msg = (
        f"no C library: set {ENV} to a file, install the pyrmathextreme wheel "
        f"({_wheel_path()}), build {_default_path()}, or install a build "
        f"whose pyo3 module file ({_package_dir() / '_native_pyo3.*'}) holds the C functions"
    )
    raise LibraryNotFoundError(msg)


def load() -> ctypes.CDLL:
    """Load the C library and declare every function.

    Order: the file named by RICEMATH_EXTREME_LIB, then _lib/ next to this module
    (installed wheel), then target/release/ of the checkout, then the file of the pyo3 module.
    """
    path = _find()
    lib = ctypes.CDLL(str(path))
    for name, (kinds, out) in PROTOTYPES.items():
        for suffix in ("", "_f32"):
            function = getattr(lib, f"{PREFIX}{name}{suffix}")
            function.argtypes = argtypes(kinds, out, suffix)
            function.restype = ctypes.c_int32
    for name, (args, result) in FIXED.items():
        function = getattr(lib, PREFIX + name)
        function.argtypes = list(args)
        function.restype = result
    return lib


LIB = load()
