"""Replay the native fixture stream through every Python binding, with equal bits."""

from __future__ import annotations

import importlib
import os
import re
import struct
from dataclasses import dataclass
from pathlib import Path

import pyrmathextreme as rx
import pytest

ROOT = Path(__file__).resolve().parents[2]
# Native scalar order, then D for the remaining sample; c consumes nine covariance
# entries. Integer positions refer to the native argument list, before rearrangement.
FUNCTIONS = {
    name: (getattr(rx, name), layout, integers)
    for name, layout, integers in (
        ("sample_l_moments", "D", ()),
        ("gev_fit_pwm", "D", ()),
        ("gpd_fit_pwm", "dD", ()),
        ("gev_fit_mle", "D", ()),
        ("gpd_fit_mle", "dD", ()),
        ("gev_log_likelihood", "dddD", ()),
        ("gpd_log_likelihood", "dddD", ()),
        ("mean_excess", "dD", ()),
        ("gev_return_level", "dddd", ()),
        ("gpd_return_level", "ddddd", ()),
        ("gpd_mean_excess", "dddd", ()),
        ("gev_return_level_gradient", "dddd", ()),
        ("gev_return_level_variance", "ddddc", ()),
        ("gpd_return_level_gradient", "ddddd", ()),
        ("gpd_return_level_variance", "dddddc", ()),
        ("gev_pdf", "dddd", ()),
        ("gev_ln_pdf", "dddd", ()),
        ("gev_cdf", "dddd", ()),
        ("gev_sf", "dddd", ()),
        ("gev_quantile", "dddd", ()),
        ("gpd_pdf", "dddd", ()),
        ("gpd_ln_pdf", "dddd", ()),
        ("gpd_cdf", "dddd", ()),
        ("gpd_sf", "dddd", ()),
        ("gpd_quantile", "dddd", ()),
        ("gev_mean", "ddd", ()),
        ("gev_variance", "ddd", ()),
        ("gpd_mean", "ddd", ()),
        ("gpd_variance", "ddd", ()),
        ("gev_l_moments", "ddd", ()),
        ("gpd_l_moments", "ddd", ()),
        ("gpd_profile_log_likelihood", "ddD", ()),
        ("gpd_shape_profile_interval", "ddD", ()),
        ("gev_r_largest_log_likelihood", "ddddD", (0,)),
        ("point_process_log_likelihood", "dddddD", ()),
        ("gev_score", "dddD", ()),
        ("gev_observed_information", "dddD", ()),
        ("gpd_score", "dddD", ()),
        ("gpd_observed_information", "dddD", ()),
        ("gev_l_kurtosis", "d", ()),
        ("gpd_l_kurtosis", "d", ()),
        ("gev_return_period", "dddd", ()),
        ("gpd_return_period", "ddddd", ()),
        ("gev_return_level_interval", "ddddcd", ()),
        ("gpd_return_level_interval", "dddddcd", ()),
        ("runs_cluster_count", "ddD", (1,)),
        ("runs_extremal_index", "ddD", (1,)),
        ("intervals_extremal_index", "dD", ()),
        ("hill_estimator", "dD", (0,)),
        ("moment_estimator", "dD", (0,)),
        ("pickands_estimator", "dD", (0,)),
    )
}


@dataclass(frozen=True)
class Row:
    """One native call, including its expected status, field and widened result bits."""

    width: str
    name: str
    case: str
    arguments: tuple[float, ...]
    results: str
    status: int
    field: str


def function_names() -> list[str]:
    """Read the native ABI order independently of the Python replay table."""
    source = (ROOT / "wasm" / "src" / "lib.rs").read_text(encoding="utf-8")
    block = source.split("pub const FUNCTION_NAMES:", 1)[1].split("];", 1)[0]
    names = re.findall(r'c"(\w+)"', block)
    assert names, "native function catalog is empty"
    return names


def decode_bits(text: str) -> tuple[float, ...]:
    """Decode the stream's f64 bit patterns, including widened f32 values."""
    if not text:
        return ()
    words = text.split(",")
    assert all(re.fullmatch(r"[0-9a-f]{16}", word) for word in words), text
    return tuple(struct.unpack(">d", bytes.fromhex(word))[0] for word in words)


def decode_line(line: str, names: list[str]) -> Row:
    """Decode and validate one R line for reuse by other binding tests."""
    fields = line.split("\t")
    assert len(fields) == 8, f"expected eight columns: {line}"
    tag, width, number, case, arguments, results, status, field = fields
    assert tag == "R", line
    assert width in {"f32", "f64"}, line
    assert number.isdecimal(), number
    assert 0 <= int(number) < len(names), number
    assert status.isdecimal(), status
    decode_bits(results)
    return Row(width, names[int(number)], case, decode_bits(arguments), results, int(status), field)


def read_rows() -> list[Row]:
    """Require a complete stream and validate its terminal row count."""
    path = os.environ.get("RICEMATH_EXTREME_RESULTS")
    assert path, "RICEMATH_EXTREME_RESULTS must name the native fixture_results.tsv"
    names, rows, end = function_names(), [], None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        assert end is None, "row after END"
        if line.startswith("END "):
            count = line.removeprefix("END ")
            assert count.isdecimal(), "invalid END count"
            end = int(count)
        else:
            rows.append(decode_line(line, names))
    assert end is not None, "missing END count"
    assert len(rows) == end, f"END {end} differs from {len(rows)} R lines"
    return rows


def call_arguments(row: Row, layout: str, integers: tuple[int, ...]) -> list[object]:
    """Move trailing sample data first and reshape covariance for the public API."""
    values: list[float | int] = list(row.arguments)
    for position in integers:
        assert values[position] == int(values[position]), "nonintegral count"
        values[position] = int(values[position])
    args: list[object] = []
    offset = 0
    for kind in layout:
        if kind == "D":
            args.insert(0, values[offset:])
            offset = len(values)
        elif kind == "c":
            args.append([values[i : i + 3] for i in range(offset, offset + 9, 3)])
            offset += 9
        else:
            args.append(values[offset])
            offset += 1
    assert offset == len(values), f"wrong argument count for {row.name}"
    return args


def flatten(value: object) -> tuple[float, ...]:
    """Flatten scalar, parameter, L-moment, vector and matrix return values in ABI order."""
    if isinstance(value, (float, int)):
        return (float(value),)
    if isinstance(value, rx.Params):
        return (value.loc, value.scale, value.shape)
    if isinstance(value, rx.LMoments):
        return (value.l1, value.l2, value.l3, value.t3)
    assert isinstance(value, tuple), f"unexpected result {value!r}"
    return tuple(number for item in value for number in flatten(item))


def compare_call(row: Row) -> str | None:
    """Return a diagnostic on any status, detail field or result bit mismatch."""
    function, layout, integers = FUNCTIONS[row.name]
    if row.width == "f32":
        function = getattr(rx, row.name + "_f32")
    actual, status, field = "", 0, "-"
    try:
        value = function(*call_arguments(row, layout, integers))
        actual = ",".join(struct.pack(">d", v).hex() for v in flatten(value))
    except rx.ExtremeError as error:
        status, field = error.status, error.name or "-"
    expected = (row.status, row.field, row.results)
    found = (status, field, actual)
    if expected != found:
        return f"{row.case} {row.width} {row.name}: expected {expected}, got {found}"
    return None


def test_fixture_rows_replay() -> None:
    """Given the native stream, when Python replays every R line, then bits and errors match."""
    differences = []
    count = 0
    for row in read_rows():
        difference = compare_call(row)
        if difference is not None:
            count += 1
            if len(differences) < 10:
                differences.append(difference)
    assert not count, f"{count} replay differences (first ten):\n" + "\n".join(differences)


def test_every_function_covered() -> None:
    """Given a complete stream, when counted, then END and both widths cover the whole catalog."""
    names = function_names()
    assert set(names) == set(FUNCTIONS), "replay table differs from native catalog"
    for name in names:
        assert callable(FUNCTIONS[name][0])
        assert callable(getattr(rx, name + "_f32"))
    rows = read_rows()
    seen = {(row.width, row.name) for row in rows}
    assert seen == {(width, name) for width in ("f64", "f32") for name in names}


def test_backend_in_use() -> None:
    """Given RICEMATH_EXTREME_BACKEND, when the replay runs, then that layer is the one in use.

    The gate sets "pyo3" for the installed wheel, so the replay above runs through the compiled
    module pyrmathextreme._native_pyo3 with equal bits for f64 and f32.
    """
    expected = os.environ.get("RICEMATH_EXTREME_BACKEND")
    if not expected:
        pytest.skip("RICEMATH_EXTREME_BACKEND is not set")
    backend = rx.BACKEND
    assert backend == expected
    if expected == "pyo3":
        native = importlib.import_module("pyrmathextreme._native_pyo3")
        for name in FUNCTIONS:
            assert getattr(getattr(rx, name), "__wrapped__", getattr(rx, name)) is getattr(
                native, name
            ), name
            assert getattr(rx, name + "_f32") is getattr(native, name + "_f32"), name
        assert rx.ExtremeError is native.ExtremeError


def test_results_environment_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given an unset variable, when either replay test runs, then it fails naming the variable."""
    monkeypatch.delenv("RICEMATH_EXTREME_RESULTS", raising=False)
    for test in (test_fixture_rows_replay, test_every_function_covered):
        with pytest.raises(AssertionError, match="RICEMATH_EXTREME_RESULTS"):
            test()
