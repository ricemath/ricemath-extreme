"""Uncertain scalar inputs of the ctypes layer, with a small offline measurement class."""

from __future__ import annotations

import inspect
import math
import warnings
from pathlib import Path

import pyrmathextreme as rx
import pytest

ROOT = Path(__file__).resolve().parents[2]


class M:
    """Offline test class: nominal, std_dev, linear terms and a covariance facility."""

    def __init__(self, nominal: float, std_dev: float, terms: dict | None = None) -> None:
        """Store the nominal value, deviation and linear terms."""
        self.nominal = nominal
        self.std_dev = std_dev
        self.terms = terms if terms is not None else {id(self): (self, std_dev)}

    def _combine(self, other: object, scale: float = 1.0, shift: float = 1.0) -> M:
        terms: dict = {k: (s, c * scale) for k, (s, c) in self.terms.items()}
        value = self.nominal * scale
        if isinstance(other, M):
            for k, (s, c) in other.terms.items():
                old = terms.get(k, (s, 0.0))[1]
                terms[k] = (s, old + shift * c)
            value += shift * other.nominal
        else:
            value += shift * float(other)  # pyright: ignore[reportArgumentType]
        return M(value, math.sqrt(sum(c * c for _, c in terms.values())), terms)

    def __add__(self, other: object) -> M:
        """Add."""
        return self._combine(other)

    __radd__ = __add__

    def __sub__(self, other: object) -> M:
        """Subtract."""
        return self._combine(other, 1.0, -1.0)

    def __rsub__(self, other: object) -> M:
        """Subtract from."""
        return self._combine(other, -1.0, 1.0)

    def __mul__(self, k: float) -> M:
        """Scale."""
        terms = {key: (s, c * k) for key, (s, c) in self.terms.items()}
        return M(self.nominal * k, abs(self.std_dev * k), terms)

    __rmul__ = __mul__

    def covariance(self, other: M) -> float:
        """Covariance of the shared linear terms."""
        return sum(c * other.terms[k][1] for k, (_, c) in self.terms.items() if k in other.terms)


class Plain:
    """Fails if the plain path inspects it."""

    def __float__(self) -> float:
        """Act as a number."""
        return 1.0

    def __getattr__(self, name: str) -> object:
        """Fail on any attribute read."""
        raise AssertionError(name)


def test_plain_path_unchanged() -> None:
    """Given plain numbers, when called, then no uncertainty attribute is read."""
    assert rx.gev_quantile(0.99, 10.0, 2.0, 0.1) == pytest.approx(21.681952475926458, rel=1e-15)
    assert rx.gev_mean(Plain(), 2.0, 0.1) == rx.gev_mean(1.0, 2.0, 0.1)
    assert list(inspect.signature(rx.gev_quantile).parameters) == ["p", "loc", "scale", "shape"]
    with pytest.raises(ValueError, match="could not convert"):
        rx.gev_quantile("a", 10.0, 2.0, 0.1)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        rx.gev_quantile(None, 10.0, 2.0, 0.1)  # type: ignore[arg-type]


def test_mixed_measurements() -> None:
    """Given a measured loc, when called, then nominal bits equal the plain result."""
    out = rx.gev_quantile(0.99, M(10.0, 0.5), 2.0, 0.1)
    assert out.nominal == rx.gev_quantile(0.99, 10.0, 2.0, 0.1)
    assert out.std_dev == pytest.approx(0.5 * 1.0)
    exact = rx.gev_quantile(0.99, M(10.0, 0.0), 2.0, 0.1)
    assert exact.std_dev == 0.0
    single = rx.gev_quantile_f32(0.99, M(10.0, 0.5), 2.0, 0.1)
    assert single.nominal == rx.gev_quantile_f32(0.99, 10.0, 2.0, 0.1)


def test_correlation_across_calls() -> None:
    """Given shared inputs, when two calls are subtracted, then identical calls give zero."""
    loc = M(10.0, 0.5)
    first = rx.gev_quantile(0.99, loc, 2.0, 0.1)
    second = rx.gev_quantile(0.9, loc, 2.0, 0.1)
    assert (first - first).std_dev == 0.0
    diff = first - second
    unlinked = rx.gev_quantile(0.99, M(10.0, 0.5), 2.0, 0.1)
    assert diff.std_dev == pytest.approx(0.0, abs=1e-12)
    assert (unlinked - second).std_dev > 0.0


def test_errors_and_warnings() -> None:
    """Given bad inputs, when called, then errors name the input; limits warn."""
    with pytest.raises(rx.InvalidInputError) as caught:
        rx.gev_quantile(0.99, M(10.0, -1.0), 2.0, 0.1)
    assert caught.value.name == "std_dev"
    with pytest.raises(rx.InvalidInputError) as caught:
        rx.gev_quantile(1.5, M(10.0, 0.5), 2.0, 0.1)
    assert caught.value.name == "p"
    with warnings.catch_warnings(record=True) as seen:
        warnings.simplefilter("always")
        rx.gev_mean(10.0, 2.0, M(0.999, 0.0005))
    assert all(issubclass(w.category, rx.NearLimitWarning) for w in seen)
    assert issubclass(rx.NearLimitWarning, UserWarning)


def test_multi_field_results() -> None:
    """Given a measured loc, when L-moments are called, then fields are measured or None."""
    out = rx.gev_l_moments(M(10.0, 0.5), 2.0, 0.1)
    assert out.l1 is not None
    assert out.l1.nominal == rx.gev_l_moments(10.0, 2.0, 0.1).l1
    assert out.t3 is None
    assert "t3" in out.unavailable
    assert "unavailable" in repr(out)
    grad = rx.gev_return_level_gradient(100.0, M(10.0, 0.5), 2.0, 0.1)
    assert grad.loc.nominal == rx.gev_return_level_gradient(100.0, 10.0, 2.0, 0.1)[0]  # pyright: ignore[reportAttributeAccessIssue]


def test_stub_and_arrays() -> None:
    """Given the stub and arrays, then plain overload is first."""
    text = (ROOT / "python/pyrmathextreme/__init__.pyi").read_text(encoding="utf-8")
    start = text.index("def gev_quantile(")
    assert text.rindex("@overload", 0, start) < start
    assert "float | _U" in text[start : start + 400]
    with pytest.raises(TypeError, match="sample array"):
        rx.gev_log_likelihood([M(1.0, 0.1)], 1.0, 1.0, 0.1)  # type: ignore[list-item]
