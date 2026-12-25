"""Four threads replay the fixture rows with the bits of one thread; the GIL state is kept."""

from __future__ import annotations

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_rows
from test_threads import outcome


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result equals one thread."""
    rows = read_rows()
    assert rows
    single = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        runs = [pool.map(outcome, rows) for _ in range(4)]
        for run in runs:
            assert list(run) == single


def test_import_keeps_gil_state() -> None:
    """Given the GIL is off before the import, when the module loads, then the GIL is still off."""
    run = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "check = getattr(sys, '_is_gil_enabled', None)\n"
                "before = check() if check else None\n"
                "import pyrmathextreme\n"
                "after = check() if check else None\n"
                "assert not (before is False and after is not False), (before, after)\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode == 0, run.stderr
