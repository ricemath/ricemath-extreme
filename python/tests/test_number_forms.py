"""Type-directed number forms preserve plain calls and reject lossy integer inputs."""

import ast
import csv
import inspect
import operator
import re
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathextreme as rx
import pytest
from pyrmathextreme._functions import PUBLIC
from pyrmathextreme._number_forms import FORMS


def test_exact_ratio() -> None:
    """Given exact inputs, when the exact mean runs, then its result is a Fraction."""
    result = rx.gpd_mean(0, 1, Fraction(1, 4))
    assert isinstance(result, Fraction)
    assert result == Fraction(4, 3)


def test_large_integer() -> None:
    """Given 2^53+1, when a rounded form runs, then it refuses lost bits."""
    with pytest.raises(ValueError, match=r"represent|exact|convert"):
        rx.gev_cdf(2**53 + 1, 0, 1, 0)


def test_boolean() -> None:
    """Given bool, when a real argument is checked, then it is refused."""
    with pytest.raises(TypeError):
        rx.gev_cdf(x=False, loc=0.0, scale=1.0, shape=0.0)


ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as stream:
    ROWS = {row["function"]: row for row in csv.DictReader(stream, delimiter="\t")}
CASES = [name for name in ROWS if name in FORMS]
OPS = {
    ast.Add: operator.add,
    ast.Sub: operator.sub,
    ast.Mult: operator.mul,
    ast.Div: operator.truediv,
    ast.Pow: operator.pow,
}


def _expression(node: ast.expr, variables: dict[str, Fraction]) -> Fraction:
    if isinstance(node, ast.Constant):
        return Fraction(str(node.value))
    if isinstance(node, ast.Name):
        return variables[node.id]
    if isinstance(node, ast.UnaryOp):
        return -_expression(node.operand, variables)
    if isinstance(node, ast.BinOp):
        return OPS[type(node.op)](
            _expression(node.left, variables), _expression(node.right, variables)
        )
    message = f"unsupported example {ast.dump(node)}"
    raise AssertionError(message)


def _example(name: str) -> tuple:
    text = ROWS[name]["example"].replace("_f64", "").replace("&mut ", "").replace("&", "")
    text = re.sub(
        r"\[([^\[\];]+); (\d+)\]", lambda m: "[" + ", ".join([m[1]] * int(m[2])) + "]", text
    )
    expression = ast.parse("(" + text + ",)", mode="eval").body

    def convert(node: ast.expr) -> object:
        if isinstance(node, (ast.List, ast.Tuple)):
            return tuple(convert(item) for item in node.elts)
        return _expression(node, {})

    result = convert(expression)
    assert isinstance(result, tuple)
    return result


def _map(value: object, kind: type) -> object:
    if isinstance(value, tuple):
        return tuple(_map(v, kind) for v in value)
    return kind(value)


def _args(name: str, kind: type) -> tuple:
    params = inspect.signature(getattr(rx, name)).parameters
    return tuple(
        int(value) if param in ("r", "run", "k") else _map(value, kind)
        for param, value in zip(params, _example(name), strict=True)
    )


@pytest.mark.parametrize("name", CASES)
def test_catalogue_f32(name: str) -> None:
    """Given each catalogue example, when all reals are float32, then f32 does the work."""
    np = pytest.importorskip("numpy")
    assert FORMS[name][0] == (ROWS[name]["f32"] != "-")
    if FORMS[name][0]:
        args = _args(name, np.float32)
        assert getattr(rx, name)(*args) == PUBLIC[name + "_f32"](*args)


@pytest.mark.parametrize("name", [n for n in CASES if FORMS[n][1] != "-"])
def test_catalogue_ratio(name: str) -> None:
    """Given each scalar ratio example, when called, then exact or plain results agree."""
    args = _args(name, Fraction)
    result = getattr(rx, name)(*args)
    if ROWS[name]["ratio"] == "exact":
        assert isinstance(result, Fraction)
        variables = dict(zip(inspect.signature(getattr(rx, name)).parameters, args, strict=True))
        assert result == _expression(ast.parse(ROWS[name]["formula"], mode="eval").body, variables)
    else:
        assert result == PUBLIC[name](*_args(name, float))


@pytest.mark.parametrize("name", [n for n in CASES if FORMS[n][1] == "rounded"])
def test_catalogue_large_integer(name: str) -> None:
    """Given a rounded form, when it receives 2^53+1, then no rounding is allowed."""
    args = list(_args(name, Fraction))
    args[0] = 2**53 + 1
    with pytest.raises(ValueError, match=r"represent|exact|convert"):
        getattr(rx, name)(*args)


def test_mixed_and_boundaries() -> None:
    """Given mixed inputs and bounds, when dispatched, then rounding is checked."""
    assert rx.gpd_mean(0.0, 1, Fraction(1, 4)) == PUBLIC["gpd_mean"](0.0, 1.0, 0.25)
    assert rx.gpd_mean(2**53 + 1, 1, 0) == Fraction(2**53 + 2)
    with pytest.raises(ValueError, match="represented"):
        rx.gpd_mean(2**53 + 1, 1.0, 0.0)
    with pytest.raises(ZeroDivisionError):
        rx.gpd_mean(0, 1, Fraction(1, 0))
    with pytest.raises(ValueError, match="64-bit"):
        rx.gpd_mean(2**63, 1, 0)
    with pytest.raises(rx.ExtremeError):
        rx.gpd_mean(0, -1, 0)
    with pytest.raises(rx.ExtremeError):
        rx.gpd_mean_f32(0.0, 2.0**128, 0.0)


def test_no_numpy_import() -> None:
    """Given no imported numpy, when a plain call runs, then numpy stays unloaded."""
    run = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; import pyrmathextreme as p; "
                "p.gev_cdf(0.0, 0.0, 1.0, 0.0); assert 'numpy' not in sys.modules"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert run.returncode == 0, run.stderr


def test_catalogue_coverage() -> None:
    """Given the catalogue, when coverage runs, then every form exists or has a reason."""
    page = (ROOT / "python/README.md").read_text(encoding="utf-8")
    for name, row in ROWS.items():
        for form in ("f32", "ratio", "integer"):
            if row[form] == "-":
                continue
            available = name in FORMS and (form == "f32" or FORMS[name][1] != "-")
            assert available or f"`{name}`" in page.split("### Forms not carried", 1)[1], (
                name,
                form,
            )
    assert set(FORMS) == set(PUBLIC) - {n for n in PUBLIC if n.endswith("_f32")}


def test_plain_bits() -> None:
    """Given plain catalogue examples, when called, then original backend bits remain."""
    for name in CASES:
        actual = getattr(rx, name)(*_args(name, float))
        expected = PUBLIC[name](*_args(name, float))
        if isinstance(actual, float):
            assert struct.pack("d", actual) == struct.pack("d", expected), name
        else:
            assert actual == expected, name


@pytest.mark.parametrize("name", [n for n in CASES if FORMS[n][1] != "-"])
def test_catalogue_integer(name: str) -> None:
    """Given integer versions of catalogue inputs, when called, then exact/plain agree."""
    args = _args(name, int)
    # Fractional examples may encode a positive probability or rate; keep those as ratios.
    if any(Fraction(v).denominator != 1 for v in _example(name)):
        args = _args(name, Fraction)
    actual = getattr(rx, name)(*args)
    if ROWS[name]["ratio"] == "exact":
        variables = dict(zip(inspect.signature(getattr(rx, name)).parameters, args, strict=True))
        assert actual == _expression(ast.parse(ROWS[name]["formula"], mode="eval").body, variables)
    else:
        assert actual == PUBLIC[name](*(float(v) for v in args))


def test_float32_arrays_and_overflow() -> None:
    """Given numpy arrays and overflowing f32 results, when called, then f32 rules apply."""
    np = pytest.importorskip("numpy")
    data = np.array([0, 1, 2, 3, 4], dtype=np.float32)
    assert rx.sample_l_moments(data) == PUBLIC["sample_l_moments_f32"](data)
    with pytest.raises(rx.ExtremeError):
        rx.gpd_mean(np.float32(0), np.float32(2.0**127), np.float32(0.75))
    with pytest.raises(rx.ExtremeError):
        rx.gpd_mean(np.float32(0), np.float32(float("inf")), np.float32(0))


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("gpd_mean", (0, 1, 0)),
        ("gpd_variance", (0, 1, 0)),
        ("gpd_l_kurtosis", (0,)),
        ("gpd_mean_excess", (1, 0, 1, 0)),
    ],
)
def test_exact_and_plain_result_types(name: str, args: tuple[int, ...]) -> None:
    """Given exact or float inputs, when dispatched, then result types match the form."""
    function = getattr(rx, name)
    exact = function(*args)
    plain = function(*(float(arg) for arg in args))
    assert isinstance(exact, Fraction)
    assert isinstance(plain, float)
    assert float(exact) == plain
    assert inspect.signature(function) == inspect.signature(PUBLIC[name])
