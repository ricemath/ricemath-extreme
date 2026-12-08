"""Parity of the pyo3 module pyrmathextreme._native_pyo3 with the ctypes layer of pyrmathextreme."""

from __future__ import annotations

import array
import ast
import importlib
import inspect
import os
import re
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from pyrmathextreme._functions import PUBLIC

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

MODULE = "pyrmathextreme._native_pyo3"
# The pyo3 gate step sets this: there the module must import. Other runs skip without it.
REQUIRED = os.environ.get("RICEMATH_EXTREME_PYO3") == "1"
ROOT = Path(__file__).resolve().parents[2]
STUB = ROOT / "python" / "pyrmathextreme" / "_native_pyo3.pyi"
NAMES = sorted(PUBLIC)
DATA = [0.8, 1.1, 1.2, 1.9, 2.3, 2.7, 3.1, 3.6, 4.2, 5.0]
# A valid value of each parameter name of the ctypes layer.
GOOD: dict[str, object] = {
    "x": 1.0,
    "p": 0.5,
    "loc": 0.0,
    "scale": 1.0,
    "shape": 0.1,
    "data": DATA,
    "threshold": 1.0,
    "blocks": 2.0,
    "r": 2,
    "run": 1,
    "k": 3,
    "period": 10.0,
    "rate": 0.1,
    "level": 2.0,
    "cov": [[0.01, 0.0, 0.0], [0.0, 0.01, 0.0], [0.0, 0.0, 0.01]],
    "z": 1.96,
    "critical": 1.92,
}
# Input sets that make the ctypes layer raise: (name of the case, the replaced parameters).
BAD: list[tuple[str, dict[str, object]]] = [
    ("negative scale", {"scale": -1.0}),
    ("nan everywhere", {n: float("nan") for n, v in GOOD.items() if isinstance(v, float)}),
    ("empty data", {"data": []}),
    ("zero counts", {"r": 0, "run": 0, "k": 0}),
    ("negative count", {"r": -1, "run": -1, "k": -1}),
    ("bad cov shape", {"cov": [[1.0, 0.0], [0.0, 1.0]]}),
    ("out of range", {"p": 2.0, "period": 0.5, "rate": -1.0, "z": -1.0, "critical": -1.0}),
]


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Return the pyo3 module; skip when it is not built, unless the gate requires it."""
    if REQUIRED:
        return importlib.import_module(MODULE)
    return pytest.importorskip(MODULE)


def _shape(function: Callable[..., object]) -> list[tuple[str, object, object]]:
    """Return name, kind and default of each parameter."""
    return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]


def _outcome(function: Callable[..., object], kwargs: dict[str, object]) -> tuple[str, str]:
    """Return the class name of the raised error, or the repr of the result."""
    try:
        return ("value", repr(function(**kwargs)))
    except (ArithmeticError, BufferError, RuntimeError, TypeError, ValueError) as error:
        return ("error", type(error).__name__)


def _arguments(name: str, changes: dict[str, object]) -> dict[str, object]:
    """Return the keyword arguments of a function: GOOD values with the changes applied."""
    names = inspect.signature(PUBLIC[name]).parameters
    return {n: changes.get(n, GOOD[n]) for n in names}


def test_given_ctypes_names_when_compared_then_each_exists_in_pyo3(native: ModuleType) -> None:
    """Given the public names of the ctypes layer, when compared, then each exists in pyo3."""
    missing = [name for name in NAMES if not callable(getattr(native, name, None))]
    assert missing == []


@pytest.mark.parametrize("name", NAMES)
def test_given_a_function_when_signatures_compared_then_equal(
    native: ModuleType, name: str
) -> None:
    """Given a function, when inspect.signature is compared, then names, kinds, defaults equal."""
    assert _shape(getattr(native, name)) == _shape(PUBLIC[name])


def test_given_f64_and_f32_forms_when_pyo3_inspected_then_both_exist(native: ModuleType) -> None:
    """Given f64 and f32 forms in the ctypes layer, when pyo3 is inspected, then both exist."""
    pairs = [n for n in NAMES if not n.endswith("_f32") and f"{n}_f32" in PUBLIC]
    assert len(pairs) * 2 == len(NAMES)
    for name in pairs:
        assert hasattr(native, name)
        assert hasattr(native, f"{name}_f32")


@pytest.mark.parametrize(("case", "changes"), BAD, ids=[case for case, _ in BAD])
@pytest.mark.parametrize("name", NAMES)
def test_given_a_failing_input_when_pyo3_called_then_same_error_class(
    native: ModuleType, name: str, case: str, changes: dict[str, object]
) -> None:
    """Given an input that makes ctypes raise, when pyo3 gets it, then pyo3 raises that class."""
    kwargs = _arguments(name, changes)
    theirs = _outcome(PUBLIC[name], kwargs)
    assert _outcome(getattr(native, name), kwargs) == theirs, case


@pytest.mark.parametrize("name", NAMES)
def test_given_valid_inputs_when_pyo3_called_then_same_value(native: ModuleType, name: str) -> None:
    """Given valid inputs, when the pyo3 function is called, then it returns the ctypes value."""
    kwargs = _arguments(name, {})
    assert _outcome(getattr(native, name), kwargs) == _outcome(PUBLIC[name], kwargs)


def _buffers(name: str) -> list[object]:
    """Return buffer inputs of DATA: the array type of the precision, the other one, bytes."""
    single = name.endswith("_f32")
    same = array.array("f" if single else "d", DATA)
    other = array.array("d" if single else "f", DATA)
    return [same, memoryview(same), other, bytes(round(v * 10) for v in DATA)]


@pytest.mark.parametrize("name", [n for n in NAMES if "data" in _arguments(n, {})])
def test_given_a_buffer_input_when_pyo3_called_then_same_value_as_ctypes(
    native: ModuleType, name: str
) -> None:
    """Given a bytes-like or array.array input, when pyo3 reads it, then the ctypes value."""
    for data in _buffers(name):
        kwargs = _arguments(name, {"data": data})
        assert _outcome(getattr(native, name), kwargs) == _outcome(PUBLIC[name], kwargs)


def test_given_the_pyo3_sources_when_searched_then_no_numpy_and_no_unsafe() -> None:
    """Given python/pyo3/Cargo.toml and src, when searched, then no numpy and no unsafe."""
    pyo3 = ROOT / "python" / "pyo3"
    assert "numpy" not in (pyo3 / "Cargo.toml").read_text(encoding="utf-8")
    sources = sorted((pyo3 / "src").glob("*.rs"))
    assert sources
    for source in sources:
        assert not re.search(r"\bunsafe\b", source.read_text(encoding="utf-8")), source


def _stub_functions() -> dict[str, list[str]]:
    """Return the parameter names of each function in the stub."""
    tree = ast.parse(STUB.read_text(encoding="utf-8"))
    return {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }


def test_given_the_stubs_when_compared_with_pyo3_then_names_and_signatures_match(
    native: ModuleType,
) -> None:
    """Given the .pyi stubs, when compared with the pyo3 module, then names and signatures match."""
    stub = _stub_functions()
    module = {
        name: list(inspect.signature(value).parameters)
        for name, value in vars(native).items()
        if inspect.isbuiltin(value) and not name.startswith("_")
    }
    assert stub == module
    classes = {
        n.name
        for n in ast.parse(STUB.read_text(encoding="utf-8")).body
        if isinstance(n, ast.ClassDef)
    }
    assert classes == {n for n, v in vars(native).items() if isinstance(v, type)}
