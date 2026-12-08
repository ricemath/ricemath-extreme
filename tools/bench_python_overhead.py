"""Measure the call time of the ctypes layer and the pyo3 module of an installed pyrmathextreme.

Run with the Python of the wheel venv that tools/gate.sh makes:
    target/wheel-venv/bin/python -I tools/bench_python_overhead.py
"""

from __future__ import annotations

import importlib
import timeit

DATA = [0.8, 1.1, 1.2, 1.9, 2.3, 2.7, 3.1, 3.6, 4.2, 5.0]
CASES = (
    ("gev_cdf", (1.0, 0.0, 1.0, 0.1)),
    ("gev_cdf_f32", (1.0, 0.0, 1.0, 0.1)),
    ("gev_fit_pwm", (DATA,)),
)


def main() -> None:
    """Print the mean time per call in microseconds for each layer."""
    public = importlib.import_module("pyrmathextreme._functions").PUBLIC
    native = importlib.import_module("pyrmathextreme._native_pyo3")
    print("| function | ctypes (us/call) | pyo3 (us/call) | ratio |")
    print("| --- | ---: | ---: | ---: |")
    number = 20_000
    for name, args in CASES:
        times = []
        for function in (public[name], getattr(native, name)):
            best = min(timeit.repeat(lambda f=function, a=args: f(*a), number=number, repeat=5))
            times.append(best / number * 1e6)
        print(f"| `{name}` | {times[0]:.2f} | {times[1]:.2f} | {times[0] / times[1]:.1f}x |")


if __name__ == "__main__":
    main()
