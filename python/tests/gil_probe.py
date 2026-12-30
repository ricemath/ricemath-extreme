"""Read the GIL state before and after the import of the package. Run it in a fresh process."""

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return the GIL state; a Python without the function always has the lock."""
    return bool(getattr(sys, "_is_gil_enabled", lambda: True)())


def compare(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import kept the GIL state (both False for a free-threaded Python)."""
    if free_threaded:
        return before is False and after is False
    return before == after


def probe(name: str = "pyrmathextreme") -> list[bool]:
    """Import the package and return the two states."""
    before = gil_enabled()
    importlib.import_module(name)
    return [before, gil_enabled()]


if __name__ == "__main__":
    print(json.dumps(probe(*sys.argv[1:2])))
