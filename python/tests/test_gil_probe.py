"""The compiled module declares gil_used = false: importing it must not turn the GIL on."""

import multiprocessing
import sys
import sysconfig
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import gil_probe

FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is unchanged."""
    with multiprocessing.get_context("spawn").Pool(1) as pool:
        before, after = pool.apply(gil_probe.probe)
    assert gil_probe.compare(before=before, after=after, free_threaded=FREE)
    if FREE:
        assert before is False
        assert after is False


def test_compare_refuses_a_wrong_pair() -> None:
    """Given a changed GIL state, when compared, then it fails."""
    assert not gil_probe.compare(before=False, after=True, free_threaded=False)
    assert not gil_probe.compare(before=True, after=False, free_threaded=False)
    assert not gil_probe.compare(before=False, after=True, free_threaded=True)
    assert not gil_probe.compare(before=True, after=True, free_threaded=True)
