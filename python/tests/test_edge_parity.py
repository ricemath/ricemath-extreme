"""Edge arguments of the 20 extended functions: the ctypes error kind equals Rust.

capi/tests/replay_extended.rs proves for the C library that NaN in any numeric
argument or data value is a Rust InvalidInput error. These tests check that the
ctypes binding raises InvalidInputError for the same calls.
"""

import math
import time
from collections.abc import Callable

import pytest
import ricemath_extreme as rx

DATA = [1 + 0.37 * (i + 1) + 0.05 * ((i * 7) % 5) for i in range(20)]
# Descending blocks for the r-largest likelihood; exponential quantiles over 1 for the profile.
DOWN = sorted(DATA, reverse=True)
EXP = [1 - math.log(1 - (i + 0.5) / 20) for i in range(20)]
COV = [[0.1, 0.0, 0.0], [0.0, 0.2, 0.0], [0.0, 0.0, 0.01]]
NAN = math.nan

# Each row: name, data or None, floats, a function that builds the call arguments.
CALLS = [
    ("gev_l_kurtosis", None, [0.1], lambda _d, a: (*a,)),
    ("gpd_l_kurtosis", None, [0.1], lambda _d, a: (*a,)),
    ("gev_score", DATA, [0.0, 1.0, 0.1], lambda d, a: (d, *a)),
    ("gev_observed_information", DATA, [0.0, 1.0, 0.1], lambda d, a: (d, *a)),
    ("gpd_score", DATA, [1.0, 1.0, 0.1], lambda d, a: (d, *a)),
    ("gpd_observed_information", DATA, [1.0, 1.0, 0.1], lambda d, a: (d, *a)),
    ("gev_return_period", None, [3.0, 0.0, 1.0, 0.1], lambda _d, a: (*a,)),
    ("gpd_return_period", None, [3.0, 0.1, 1.0, 1.0, 0.1], lambda _d, a: (*a,)),
    (
        "gev_return_level_interval",
        None,
        [10.0, 0.0, 1.0, 0.1, 1.96],
        lambda _d, a: (*a[:4], COV, a[4]),
    ),
    (
        "gpd_return_level_interval",
        None,
        [10.0, 0.1, 1.0, 1.0, 0.1, 1.96],
        lambda _d, a: (*a[:5], COV, a[5]),
    ),
    ("gpd_profile_log_likelihood", DATA, [1.0, 0.1], lambda d, a: (d, *a)),
    ("gpd_shape_profile_interval", EXP, [1.0, 3.84], lambda d, a: (d, *a)),
    ("gev_r_largest_log_likelihood", DOWN, [0.0, 1.0, 0.1], lambda d, a: (d, 2, *a)),
    (
        "point_process_log_likelihood",
        DATA,
        [1.0, 2.0, 3.0, 1.0, 0.1],
        lambda d, a: (d, *a),
    ),
    ("runs_cluster_count", DATA, [5.0], lambda d, a: (d, a[0], 2)),
    ("runs_extremal_index", DATA, [5.0], lambda d, a: (d, a[0], 2)),
    ("intervals_extremal_index", DATA, [5.0], lambda d, a: (d, *a)),
    ("hill_estimator", DATA, [], lambda d, _a: (d, 5)),
    ("moment_estimator", DATA, [], lambda d, _a: (d, 5)),
    ("pickands_estimator", DATA, [], lambda d, _a: (d, 4)),
]


def test_twenty_functions() -> None:
    """Given the edge table, when counted, then it names the 20 extended functions."""
    assert len({row[0] for row in CALLS}) == 20


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(("name", "data", "args", "build"), CALLS, ids=[r[0] for r in CALLS])
def test_nan_is_invalid_input(
    name: str,
    data: list[float] | None,
    args: list[float],
    build: Callable[[list[float] | None, list[float]], tuple],
    suffix: str,
) -> None:
    """Given a NaN argument, when the binding calls, then it raises InvalidInputError."""
    start = time.monotonic()
    function = getattr(rx, name + suffix)
    function(*build(data, args))
    for i in range(len(args)):
        edited = args.copy()
        edited[i] = NAN
        with pytest.raises(rx.InvalidInputError):
            function(*build(data, edited))
    if data is not None:
        with pytest.raises(rx.InvalidInputError):
            function(*build([NAN, *data[1:]], args))
    assert time.monotonic() - start < 5
