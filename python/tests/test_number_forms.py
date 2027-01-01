"""Type-directed number forms preserve plain calls and reject lossy integer inputs."""

from fractions import Fraction

import pyrmathextreme as rx
import pytest


def test_exact_ratio() -> None:
    """Given exact inputs, when the exact mean runs, then its result is a Fraction."""
    result = rx.gpd_mean(0, 1, Fraction(1, 4))
    assert isinstance(result, Fraction)
    assert result == Fraction(4, 3)


def test_large_integer() -> None:
    """Given 2^53+1, when a rounded form runs, then it refuses lost bits."""
    with pytest.raises(ValueError, match="represent|exact|convert"):
        rx.gev_cdf(2**53 + 1, 0, 1, 0)


def test_boolean() -> None:
    """Given bool, when a real argument is checked, then it is refused."""
    with pytest.raises(TypeError):
        rx.gev_cdf(x=False, loc=0.0, scale=1.0, shape=0.0)
