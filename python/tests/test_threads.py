"""Check concurrent calls against serial results over the complete native stream."""

from __future__ import annotations

import os
import struct
import subprocess
import time
from concurrent.futures import ThreadPoolExecutor
from typing import TYPE_CHECKING

import ricemath_extreme as rx
from test_replay import FUNCTIONS, ROOT, Row, call_arguments, flatten, read_rows

if TYPE_CHECKING:
    from pathlib import Path

    import pytest


def outcome(row: Row) -> tuple[object, ...]:
    """Capture result bits or the exception class, status and input name."""
    function, layout, integers = FUNCTIONS[row.name]
    if row.width == "f32":
        function = getattr(rx, row.name + "_f32")
    try:
        result = function(*call_arguments(row, layout, integers))
    except rx.ExtremeError as error:
        return type(error), error.status, error.name
    return tuple(struct.pack(">d", value) for value in flatten(result))


def test_threads_equal_serial(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given eight threads, when every R call runs four times, then serial bits/errors match."""
    if not os.environ.get("RICEMATH_EXTREME_RESULTS"):
        # The gate's first Python pass precedes stream emission; use the same emitter.
        emitted = subprocess.run(
            [
                "/usr/bin/nice",
                "-n",
                "10",
                "cargo",
                "run",
                "--offline",
                "--locked",
                "-j",
                "2",
                "--quiet",
                "-p",
                "ricemath-extreme-wasm",
                "--example",
                "fixture_results",
            ],
            cwd=ROOT,
            check=True,
            capture_output=True,
            timeout=45,
        )
        path = tmp_path / "fixture_results.tsv"
        path.write_bytes(emitted.stdout)
        monkeypatch.setenv("RICEMATH_EXTREME_RESULTS", str(path))
    rows = read_rows()
    assert {(row.width, row.name) for row in rows} == {
        (width, name) for width in ("f32", "f64") for name in FUNCTIONS
    }
    started = time.monotonic()
    serial = [outcome(row) for row in rows]
    # The C library has no state; each call makes its own detail struct.
    # ctypes releases the Python lock during CDLL calls, so native calls overlap.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for index, actual in enumerate(pool.map(outcome, rows * 4)):
            row = rows[index % len(rows)]
            assert actual == serial[index % len(rows)], (row.width, row.name, row.case)
    assert time.monotonic() - started < 20, "serial and concurrent replay exceeded 20 s"
