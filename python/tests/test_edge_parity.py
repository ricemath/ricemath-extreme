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


# The Rust error kind of each edit, as capi/tests/replay_extended.rs checks for C: per
# float argument the kinds for inf, -inf, -1 and 0, then for the data the kinds of an
# infinite first value and of an empty list. I is InvalidInputError, V NoValueError,
# C NoConvergenceError, and - is no error. Go and wasm check the same table.
KINDS = {
    "gev_l_kurtosis": ("II--", ""),
    "gpd_l_kurtosis": ("II--", ""),
    "gev_score": ("II-- IIII IIV-", "II"),
    "gev_observed_information": ("II-- IIII IIV-", "II"),
    "gpd_score": ("II-- IIII IIV-", "II"),
    "gpd_observed_information": ("II-- IIII IIV-", "II"),
    "gev_return_period": ("II-- II-- IIII IIV-", ""),
    "gpd_return_period": ("IIII IIII II-- IIII IIV-", ""),
    "gev_return_level_interval": ("IIII II-- IIII II-- IIII", ""),
    "gpd_return_level_interval": ("IIII IIII II-- IIII II-- IIII", ""),
    "gpd_profile_log_likelihood": ("II-- IIV-", "II"),
    "gpd_shape_profile_interval": ("IICV IIII", "II"),
    "gev_r_largest_log_likelihood": ("II-- IIII IIV-", "II"),
    "point_process_log_likelihood": ("II-- IIII II-- IIII IIV-", "I-"),
    "runs_cluster_count": ("II--", "II"),
    "runs_extremal_index": ("II--", "II"),
    "intervals_extremal_index": ("II--", "II"),
    "hill_estimator": ("", "II"),
    "moment_estimator": ("", "II"),
    "pickands_estimator": ("", "II"),
}


def kind(function: Callable[..., object], *args: object) -> str:
    """Return the letter of the error kind that the call raises, or - for no error."""
    try:
        function(*args)
    except rx.InvalidInputError:
        return "I"
    except rx.NoValueError:
        return "V"
    except rx.NoConvergenceError:
        return "C"
    return "-"


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(("name", "data", "args", "build"), CALLS, ids=[r[0] for r in CALLS])
def test_infinity_and_range_match_rust_kind(
    name: str,
    data: list[float] | None,
    args: list[float],
    build: Callable[[list[float] | None, list[float]], tuple],
    suffix: str,
) -> None:
    """Given inf, -inf, -1, 0 or empty data, when the binding calls, then the kind is Rust's."""
    start = time.monotonic()
    function = getattr(rx, name + suffix)
    columns = []
    for i in range(len(args)):
        column = ""
        for value in (math.inf, -math.inf, -1.0, 0.0):
            edited = args.copy()
            edited[i] = value
            column += kind(function, *build(data, edited))
        columns.append(column)
    assert " ".join(columns) == KINDS[name][0]
    kinds = ""
    if data is not None:
        kinds = kind(function, *build([math.inf, *data[1:]], args))
        kinds += kind(function, *build([], args))
    assert kinds == KINDS[name][1]
    assert time.monotonic() - start < 5


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_mle_iteration_limit_is_no_convergence(suffix: str) -> None:
    """Given the Rust iteration-limit witness inputs, when fit, then NoConvergenceError."""
    start = time.monotonic()
    with pytest.raises(rx.NoConvergenceError):
        getattr(rx, "gev_fit_mle" + suffix)([0.5, 0.5, 0.5, 100.0, 100.0])
    with pytest.raises(rx.NoConvergenceError):
        getattr(rx, "gpd_fit_mle" + suffix)([1.0, 2.0, 3.0, 4.0, 1000.0, 1e6], 0.0)
    assert time.monotonic() - start < 5
