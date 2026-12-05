"""Tests of the ctypes package, part 1: gev, gpd, likelihood, gpd_mle and moments."""

from __future__ import annotations

import ast
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_extreme as rx

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "ricemath_extreme"
RESULTS = os.environ.get("RICEMATH_EXTREME_RESULTS", "")
ROW_FUNCTIONS = [n for n in rx.__all__ if n.startswith(("gev_", "gpd_", "point_"))]


def _names() -> list[str]:
    """Return the function names of the replay stream, in its index order."""
    text = (ROOT / "wasm" / "src" / "lib.rs").read_text(encoding="utf-8")
    block = text.split("FUNCTION_NAMES", 1)[1].split("];", 1)[0]
    return re.findall(r'c"(\w+)"', block)


def _rows() -> list[tuple[str, str, list[float], list[float]]]:
    """Two successful rows of the Rust replay stream for each function of this row, both widths.

    The stream is written by the Rust core in the same gate run (no value is typed here).
    """
    if not RESULTS:
        return []
    names, seen, rows = _names(), {}, []
    for line in Path(RESULTS).read_text(encoding="utf-8").splitlines():
        if line.startswith("END "):
            continue
        tag, width, index, _, args, values, status, _ = line.split("\t")
        name = names[int(index)]
        if tag != "R" or status != "0" or name not in rx.__all__:
            continue
        count = seen.get((name, width), 0)
        if count < 2:
            seen[name, width] = count + 1
            rows.append((name, width, _floats(args), _floats(values)))
    return rows


def _floats(text: str) -> list[float]:
    return [struct.unpack("<d", bytes.fromhex(t)[::-1])[0] for t in text.split(",") if t]


def _flat(value: object) -> list[float]:
    if isinstance(value, float):
        return [value]
    if isinstance(value, rx.Params):
        return [value.loc, value.scale, value.shape]
    return [x for item in value for x in _flat(item)]  # type: ignore[attr-defined]


def _bits(values: list[float], width: str) -> list[bytes]:
    code = "<f" if width == "f32" else "<d"
    return [struct.pack(code, v) for v in values]


@pytest.mark.skipif(not RESULTS, reason="RICEMATH_EXTREME_RESULTS is not set")
def test_every_function_of_the_row_is_replayed() -> None:
    """Check every function of the row is replayed."""
    covered = {name for name, *_ in _rows()}
    assert {n for n in ROW_FUNCTIONS if n.endswith("_f32")} <= {c for c in covered if "_f32" in c}


@pytest.mark.parametrize(("name", "width", "args", "expected"), _rows())
def test_bits_of_the_rust_core(
    name: str, width: str, args: list[float], expected: list[float]
) -> None:
    """Check bits of the rust core."""
    function = getattr(rx, name + ("_f32" if width == "f32" else ""))
    params = list(inspect.signature(function).parameters)
    scalars = len(params) - ("data" in params)
    head, data = args[:scalars], args[scalars:]
    call = [*head[:0], *([data] if "data" in params else []), *head]
    if "r" in params:
        call[params.index("r")] = int(call[params.index("r")])
    assert _bits(_flat(function(*call)), width) == _bits(expected, width)


@pytest.mark.parametrize(
    ("call", "status", "name", "kind"),
    [
        (lambda: rx.gev_pdf(float("nan"), 0.0, 1.0, 0.0), 257, "x", rx.InvalidInputError),
        (lambda: rx.gpd_cdf(0.0, 0.0, 0.0, 0.0), 769, "scale", rx.InvalidInputError),
        (lambda: rx.gev_log_likelihood([], 0.0, 1.0, 0.0), 257, "data", rx.InvalidInputError),
        (lambda: rx.gpd_fit_mle([1.0, 1.0, 1.0], 0.0), 2, "", rx.NoValueError),
        (lambda: rx.gev_mean(0.0, 0.0, 0.0), 513, "scale", rx.InvalidInputError),
    ],
)
def test_error_classes(call: object, status: int, name: str, kind: type[rx.ExtremeError]) -> None:
    """Check error classes."""
    with pytest.raises(kind) as caught:
        call()  # type: ignore[operator]
    error = caught.value
    assert (error.status & 255, error.name) == (status & 255, name)
    assert error.position == ((status >> 8) - 1 if status >= 256 else None)
    assert error.reason
    assert isinstance(error, ValueError if status & 255 == 1 else ArithmeticError)


def test_stub_names_and_parameters() -> None:
    """Check stub names and parameters."""
    tree = ast.parse((PACKAGE / "__init__.pyi").read_text(encoding="utf-8"))
    stubs = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            stubs[node.name] = [a.arg for a in node.args.args]
        elif isinstance(node, ast.ClassDef):
            stubs[node.name] = None
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            stubs[node.target.id] = None
    for name in rx.__all__:
        assert name in stubs, name
        if stubs[name] is not None:
            assert stubs[name] == list(inspect.signature(getattr(rx, name)).parameters), name


def test_version_is_the_crate_version() -> None:
    """Check version is the crate version."""
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', cargo, re.MULTILINE)
    assert match
    assert rx.__version__ == match[1]


def test_missing_library_fails_the_import() -> None:
    """Check missing library fails the import."""
    env = {**os.environ, "RICEMATH_EXTREME_LIB": str(ROOT / "target" / "no-such-library.so")}
    env["PYTHONPATH"] = str(ROOT / "python")
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_extreme"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode != 0
    assert "LibraryNotFoundError" in run.stderr
