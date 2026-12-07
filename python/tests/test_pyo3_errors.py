"""Tests of the pyo3 module pyrmextreme._native_pyo3: the exception classes of _errors.py."""

from __future__ import annotations

import importlib
import os

import pytest
from pyrmextreme import _errors
from pyrmextreme._native import Detail

MODULE = "pyrmextreme._native_pyo3"
# The pyo3 gate step sets this: there the module must import. Other runs skip without it.
REQUIRED = os.environ.get("RICEMATH_EXTREME_PYO3") == "1"
NAMES = [
    name
    for name, value in vars(_errors).items()
    if isinstance(value, type) and issubclass(value, _errors.ExtremeError)
]
# Each kind, a code with an argument position, and kinds the ctypes layer maps to UnknownError.
STATUSES = [int(kind) for kind in _errors.Kind if kind] + [1 + 256 * 2, 2 + 256, 7, 255]


@pytest.fixture(scope="module")
def native():
    """Return the pyo3 module; skip when it is not built, unless the gate requires it."""
    if REQUIRED:
        return importlib.import_module(MODULE)
    return pytest.importorskip(MODULE)


def _bases(cls: type) -> list[object]:
    """Return the bases: builtin classes as objects, classes of the package by name."""
    return [b if b.__module__ == "builtins" else b.__name__ for b in cls.__bases__]


def _ctypes_error(status: int, field: bytes = b"", reason: bytes = b"") -> Exception:
    """Return the error that the ctypes layer raises for a status and a detail."""
    detail = Detail(code=status, field=field, reason=reason)
    with pytest.raises(_errors.ExtremeError) as info:
        _errors.check(status, detail)
    return info.value


def _pyo3_error(call, *args) -> Exception:
    """Return the error that a pyo3 function raises."""
    with pytest.raises(Exception) as info:
        call(*args)
    return info.value


def test_given_the_built_module_when_imported_then_import_succeeds(native) -> None:
    """Given the module built from python/pyo3, when it is imported, then the import succeeds."""
    assert native.__name__ == MODULE
    assert set(NAMES) <= set(dir(native))


@pytest.mark.parametrize("name", NAMES)
def test_given_an_errors_class_when_pyo3_class_inspected_then_bases_equal(native, name) -> None:
    """Given a class of _errors.py, when the pyo3 class of that name is inspected, then the bases
    and the doc are the same."""
    ours, theirs = getattr(native, name), getattr(_errors, name)
    assert _bases(ours) == _bases(theirs)
    assert ours.__doc__ == theirs.__doc__
    assert ours.__module__ == MODULE


def test_given_the_classes_table_when_compared_then_status_numbers_equal(native) -> None:
    """Given CLASSES of _errors.py, when CLASSES of the pyo3 module is read, then each status
    number names the class of the same name."""
    theirs = {int(kind): cls.__name__ for kind, cls in _errors.CLASSES.items()}
    assert {kind: cls.__name__ for kind, cls in native.CLASSES.items()} == theirs
    for cls in native.CLASSES.values():
        assert issubclass(cls, native.ExtremeError)


@pytest.mark.parametrize("status", STATUSES)
def test_given_a_c_status_when_pyo3_raises_it_then_class_and_fields_equal(native, status) -> None:
    """Given a C status, when the pyo3 module raises it, then the class, the fields and the
    message are those of the ctypes layer."""
    theirs = _ctypes_error(status, b"scale", b"must be positive")
    ours = _pyo3_error(native._raise_status, status, "scale", "must be positive")
    assert type(ours).__name__ == type(theirs).__name__
    assert isinstance(ours, native.ExtremeError)
    assert vars(ours) == vars(theirs)
    assert str(ours) == str(theirs)


@pytest.mark.parametrize(
    ("kind", "field", "reason"),
    [
        (1, b"scale", b"must be positive"),
        (2, b"", b"no finite value"),
        (3, b"", b"no convergence"),
    ],
)
def test_given_a_core_error_when_pyo3_raises_it_then_ctypes_class_of_its_status(
    native, kind, field, reason
) -> None:
    """Given a Rust core error, when the pyo3 module raises it, then the class and the fields are
    those that the ctypes layer gives for the same C status."""
    ours = _pyo3_error(native._raise_core, kind)
    theirs = _ctypes_error(ours.status, field, reason)
    assert _errors.Kind(ours.kind) == kind
    assert type(ours).__name__ == type(theirs).__name__
    assert vars(ours) == vars(theirs)


def test_given_an_unknown_core_kind_when_raised_then_type_error(native) -> None:
    """Given a kind that is not a core error kind, when _raise_core runs, then TypeError."""
    with pytest.raises(TypeError):
        native._raise_core(4)
