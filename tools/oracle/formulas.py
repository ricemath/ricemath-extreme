"""The oracle of ricemath-extreme: routes O and S in mpmath, route X from scipy.

Route O is the closed form (or the stated estimator) evaluated in mpmath at `O_DPS` digits.
Route S is a second, independent mpmath calculation (quadrature of the density, a Newton
step on the distribution function, the quantile integral of a moment, exact rational sums,
a second solve from another start). Route X is scipy.stats in float64 (a coarse check).
No function here calls the code under test.

Shape convention: `shape` is xi of Coles. The GEV distribution function is
`exp(-(1 + xi z)^(-1/xi))` with `z = (x - loc) / scale`; scipy's `genextreme` uses
`c = -xi`. The GPD distribution function is `1 - (1 + xi z)^(-1/xi)`; scipy's `genpareto`
uses `c = xi`.
"""

from __future__ import annotations

import math
from fractions import Fraction
from typing import TYPE_CHECKING, Any

import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Callable

Mpf = Any  # mpmath exposes mpf and matrix as variables, which type checkers reject as types
Matrix = Any

O_DPS = 60
S_DPS = 45
NO_VALUE = "NoValue"


class NoValueError(Exception):
    """The inputs are valid, but the quantity has no finite value."""


def f(v: float) -> mp.mpf:
    """Return the exact value of a binary64 number as an mpmath number."""
    return mp.mpf(v)


# ---------------------------------------------------------------- GEV and GPD (route O)


def gev_log_term(x: mp.mpf, loc: mp.mpf, scale: mp.mpf, shape: mp.mpf) -> mp.mpf | None:
    """`L = ln(1 + xi z) / xi` (`z` at xi = 0); None outside the open support."""
    z = (x - loc) / scale
    if shape == 0:
        return z
    s = 1 + shape * z
    if s <= 0:
        return None
    return mp.log1p(shape * z) / shape


def gev(name: str, x: float, loc: float, scale: float, shape: float) -> mp.mpf:
    """GEV pdf, ln_pdf, cdf, sf at x (route O)."""
    xm, lm, sm, km = f(x), f(loc), f(scale), f(shape)
    big_l = gev_log_term(xm, lm, sm, km)
    if big_l is None:
        if name == "ln_pdf":
            raise NoValueError
        below = km > 0
        return {
            "pdf": mp.mpf(0),
            "cdf": mp.mpf(0) if below else mp.mpf(1),
            "sf": mp.mpf(1) if below else mp.mpf(0),
        }[name]
    t = mp.exp(-big_l)
    if name == "pdf":
        return mp.exp(-(1 + km) * big_l - t) / sm
    if name == "ln_pdf":
        return -mp.log(sm) - (1 + km) * big_l - t
    if name == "cdf":
        return mp.exp(-t)
    return -mp.expm1(-t)


def gev_quantile(p: float, loc: float, scale: float, shape: float) -> mp.mpf:
    """GEV quantile (route O)."""
    pm, lm, sm, km = f(p), f(loc), f(scale), f(shape)
    if pm == 0:
        if km > 0:
            return lm - sm / km
        raise NoValueError
    if pm == 1:
        if km < 0:
            return lm - sm / km
        raise NoValueError
    y = -mp.log(pm)
    w = -mp.log(y) if km == 0 else (y ** (-km) - 1) / km
    return lm + sm * w


def gpd_log_term(x: mp.mpf, loc: mp.mpf, scale: mp.mpf, shape: mp.mpf) -> mp.mpf | str:
    """`L = ln(1 + xi z) / xi` (`z` at xi = 0); 'below' or 'above' outside the support."""
    z = (x - loc) / scale
    if z < 0:
        return "below"
    if shape == 0:
        return z
    s = 1 + shape * z
    if s <= 0:
        return "above"
    return mp.log1p(shape * z) / shape


def gpd(name: str, x: float, loc: float, scale: float, shape: float) -> mp.mpf:
    """GPD pdf, ln_pdf, cdf, sf at x (route O)."""
    xm, lm, sm, km = f(x), f(loc), f(scale), f(shape)
    big_l = gpd_log_term(xm, lm, sm, km)
    if isinstance(big_l, str):
        if name == "ln_pdf":
            raise NoValueError
        below = big_l == "below"
        return {
            "pdf": mp.mpf(0),
            "cdf": mp.mpf(0) if below else mp.mpf(1),
            "sf": mp.mpf(1) if below else mp.mpf(0),
        }[name]
    if name == "pdf":
        return mp.exp(-(1 + km) * big_l) / sm
    if name == "ln_pdf":
        return -mp.log(sm) - (1 + km) * big_l
    if name == "cdf":
        return -mp.expm1(-big_l)
    return mp.exp(-big_l)


def gpd_quantile(p: float, loc: float, scale: float, shape: float) -> mp.mpf:
    """GPD quantile (route O)."""
    pm, lm, sm, km = f(p), f(loc), f(scale), f(shape)
    if pm == 1:
        if km < 0:
            return lm - sm / km
        raise NoValueError
    y = -mp.log1p(-pm)
    w = y if km == 0 else mp.expm1(km * y) / km
    return lm + sm * w


def upper_quantile(fam: str, q: mp.mpf, loc: float, scale: float, shape: float) -> mp.mpf:
    """Return the x with sf(x) = q (route S of the survival functions), from the upper tail."""
    lm, sm, km = f(loc), f(scale), f(shape)
    if fam == "gev":
        y = -mp.log1p(-q)
        w = -mp.log(y) if km == 0 else (y ** (-km) - 1) / km
        return lm + sm * w
    y = -mp.log(q)
    w = y if km == 0 else mp.expm1(km * y) / km
    return lm + sm * w


def gev_return_level(period: float, loc: float, scale: float, shape: float) -> mp.mpf:
    """Return the level that a block maximum passes with the probability 1 / period."""
    tm, lm, sm, km = f(period), f(loc), f(scale), f(shape)
    y = -mp.log1p(-1 / tm)
    w = -mp.log(y) if km == 0 else (y ** (-km) - 1) / km
    return lm + sm * w


def gpd_return_level(
    period: float, rate: float, threshold: float, scale: float, shape: float
) -> mp.mpf:
    """Return the level that one of `period` observations passes on average.

    `rate` is the rate of exceedance of the threshold.
    """
    m = f(period) * f(rate)
    lm, sm, km = f(threshold), f(scale), f(shape)
    if m < 1:
        raise NoValueError
    w = mp.log(m) if km == 0 else (m**km - 1) / km
    return lm + sm * w


# ---------------------------------------------------------------- moments and L-moments


def gev_moment(name: str, loc: float, scale: float, shape: float) -> mp.mpf:
    """GEV mean (shape < 1) and variance (shape < 1/2)."""
    lm, sm, km = f(loc), f(scale), f(shape)
    if name == "mean":
        if km >= 1:
            raise NoValueError
        g1 = mp.euler if km == 0 else (mp.gamma(1 - km) - 1) / km
        return lm + sm * g1
    if km >= mp.mpf(1) / 2:
        raise NoValueError
    if km == 0:
        return sm**2 * mp.pi**2 / 6
    return sm**2 * (mp.gamma(1 - 2 * km) - mp.gamma(1 - km) ** 2) / km**2


def gpd_moment(name: str, loc: float, scale: float, shape: float) -> mp.mpf:
    """GPD mean (shape < 1) and variance (shape < 1/2)."""
    lm, sm, km = f(loc), f(scale), f(shape)
    if name == "mean":
        if km >= 1:
            raise NoValueError
        return lm + sm / (1 - km)
    if km >= mp.mpf(1) / 2:
        raise NoValueError
    return sm**2 / ((1 - km) ** 2 * (1 - 2 * km))


def gev_l_moments(loc: float, scale: float, shape: float) -> dict[str, mp.mpf]:
    """GEV L-moments l1, l2, l3 and t3 (shape < 1)."""
    lm, sm, km = f(loc), f(scale), f(shape)
    if km >= 1:
        raise NoValueError
    if km == 0:
        l1 = lm + sm * mp.euler
        l2 = sm * mp.log(2)
        t3 = 2 * mp.log(3) / mp.log(2) - 3
    else:
        g = mp.gamma(1 - km)
        l1 = lm + sm * (g - 1) / km
        l2 = sm * g * (2**km - 1) / km
        t3 = 2 * (3**km - 1) / (2**km - 1) - 3
    return {"l1": l1, "l2": l2, "l3": t3 * l2, "t3": t3}


def gpd_l_moments(loc: float, scale: float, shape: float) -> dict[str, mp.mpf]:
    """GPD L-moments l1, l2, l3 and t3 (shape < 1)."""
    lm, sm, km = f(loc), f(scale), f(shape)
    if km >= 1:
        raise NoValueError
    l2 = sm / ((1 - km) * (2 - km))
    t3 = (1 + km) / (3 - km)
    return {"l1": lm + sm / (1 - km), "l2": l2, "l3": t3 * l2, "t3": t3}


def gev_tau3(shape: mp.mpf) -> mp.mpf:
    """Return the L-skewness of the GEV distribution as a function of the shape."""
    if shape == 0:
        return 2 * mp.log(3) / mp.log(2) - 3
    return 2 * (3**shape - 1) / (2**shape - 1) - 3


# ---------------------------------------------------------------- samples


def pwm_fraction(data: list[float]) -> tuple[Fraction, Fraction, Fraction]:
    """Exact probability-weighted moments b0, b1, b2 of sorted data (rational)."""
    n = len(data)
    xs = [Fraction(v) for v in data]
    b0 = sum(xs, Fraction(0)) / n
    b1 = sum((Fraction(i, n - 1) * x for i, x in enumerate(xs)), Fraction(0)) / n
    b2 = sum(
        (Fraction(i * (i - 1), (n - 1) * (n - 2)) * x for i, x in enumerate(xs)), Fraction(0)
    ) / n
    return b0, b1, b2


def sample_l_moments(data: list[float]) -> dict[str, mp.mpf]:
    """Sample L-moments of sorted data from the exact PWM (route O)."""
    b0, b1, b2 = pwm_fraction(data)
    l2 = 2 * b1 - b0
    if l2 == 0:
        raise NoValueError
    l3 = 6 * b2 - 6 * b1 + b0
    return {k: mp.mpf(v.numerator) / v.denominator for k, v in
            {"l1": b0, "l2": l2, "l3": l3, "t3": l3 / l2}.items()}


def sample_l_moments_u(data: list[float]) -> dict[str, mp.mpf]:
    """Sample L-moments by their U-statistic forms (route S): pairs and triples, exact."""
    n = len(data)
    xs = [Fraction(v) for v in data]
    l1 = sum(xs, Fraction(0)) / n
    pair = Fraction(0)
    for i in range(n):
        for j in range(i):
            pair += xs[i] - xs[j]
    l2 = pair / (n * (n - 1))
    out = {"l1": l1, "l2": l2}
    if n <= 70:
        tri = Fraction(0)
        for i in range(n):
            for j in range(i):
                for k in range(j):
                    tri += xs[i] - 2 * xs[j] + xs[k]
        l3 = 2 * tri / (n * (n - 1) * (n - 2))
        out["l3"] = l3
        out["t3"] = l3 / l2
    return {k: mp.mpf(v.numerator) / v.denominator for k, v in out.items()}


def mean_excess(data: list[float], threshold: float) -> mp.mpf:
    """Mean of x - threshold over the values above the threshold (exact, rational)."""
    u = Fraction(threshold)
    ex = [Fraction(v) - u for v in data if Fraction(v) > u]
    if not ex:
        raise NoValueError
    v = sum(ex, Fraction(0)) / len(ex)
    return mp.mpf(v.numerator) / v.denominator


def gpd_mean_excess(level: float, threshold: float, scale: float, shape: float) -> mp.mpf:
    """GPD mean excess over a level v >= threshold: (scale + shape (v - u)) / (1 - shape)."""
    vm, um, sm, km = f(level), f(threshold), f(scale), f(shape)
    if km >= 1:
        raise NoValueError
    s = sm + km * (vm - um)
    if s <= 0:
        raise NoValueError
    return s / (1 - km)


# ---------------------------------------------------------------- PWM fits


def gev_fit_pwm(data: list[float]) -> dict[str, mp.mpf]:
    """GEV by probability-weighted moments (Hosking, Wallis and Wood form), route O."""
    lmom = sample_l_moments(data)
    return gev_from_l(lmom, solver="bisect")


def gev_from_l(lmom: dict[str, mp.mpf], solver: str) -> dict[str, mp.mpf]:
    """Return the GEV parameters with the L-moments `lmom`.

    `solver` is "bisect" (route O) or another word for the Anderson root finder (route S).
    """
    t3 = lmom["t3"]
    lo, hi = mp.mpf(-20), 1 - mp.mpf(2) ** -40
    if not gev_tau3(lo) < t3 < gev_tau3(hi):
        raise NoValueError
    if solver == "bisect":
        for _ in range(400):
            mid = (lo + hi) / 2
            if gev_tau3(mid) < t3:
                lo = mid
            else:
                hi = mid
        k = (lo + hi) / 2
    else:
        k = mp.findroot(lambda s: gev_tau3(s) - t3, (lo, hi), solver="anderson")
    if abs(k) < mp.mpf(10) ** -50:
        g, r2, g1 = mp.mpf(1), mp.log(2), mp.euler
    else:
        g = mp.gamma(1 - k)
        r2 = (2**k - 1) / k
        g1 = (g - 1) / k
    scale = lmom["l2"] / (g * r2)
    return {"loc": lmom["l1"] - scale * g1, "scale": scale, "shape": k}


def gpd_fit_pwm(data: list[float], threshold: float) -> dict[str, mp.mpf]:
    """GPD by probability-weighted moments of the exceedances x - threshold, route O."""
    y = [Fraction(v) - Fraction(threshold) for v in data]
    n = len(y)
    b0 = sum(y, Fraction(0)) / n
    b1 = sum((Fraction(i, n - 1) * v for i, v in enumerate(y)), Fraction(0)) / n
    l1, l2 = b0, 2 * b1 - b0
    if l2 <= 0:
        raise NoValueError
    shape = 2 - l1 / l2
    if shape >= 1:
        raise NoValueError
    scale = l1 * (1 - shape)

    def m(v: Fraction) -> mp.mpf:
        return mp.mpf(v.numerator) / v.denominator

    return {"loc": f(threshold), "scale": m(scale), "shape": m(shape)}


# ---------------------------------------------------------------- log-likelihoods


def gev_ll_terms(data: list, loc: mp.mpf, scale: mp.mpf, shape: mp.mpf) -> list[mp.mpf]:
    """Per-observation GEV log densities (mpmath arguments); NoValueError outside."""
    out = []
    for x in data:
        big_l = gev_log_term(mp.mpf(x), loc, scale, shape)
        if big_l is None:
            raise NoValueError
        out.append(-mp.log(scale) - (1 + shape) * big_l - mp.exp(-big_l))
    return out


def gpd_ll_terms(data: list, threshold: mp.mpf, scale: mp.mpf, shape: mp.mpf) -> list[mp.mpf]:
    """Per-observation GPD log densities (mpmath arguments); NoValueError outside."""
    out = []
    for x in data:
        big_l = gpd_log_term(mp.mpf(x), threshold, scale, shape)
        if isinstance(big_l, str):
            raise NoValueError
        out.append(-mp.log(scale) - (1 + shape) * big_l)
    return out


# ---------------------------------------------------------------- maximum likelihood


def _numeric_hessian(ll: Callable[..., Any], th: list[Mpf]) -> Matrix:
    """Symmetric matrix of second partial derivatives of ll at th."""
    dim = len(th)
    h = mp.matrix(dim, dim)
    for i in range(dim):
        for j in range(i, dim):
            order = [0] * dim
            order[i] += 1
            order[j] += 1
            h[i, j] = h[j, i] = mp.diff(ll, th, tuple(order))
    return h


def _newton_max(ll: Callable[..., Any], start: list[Mpf], tol: Mpf) -> list[Mpf]:
    """Damped Newton on the score with numeric derivatives in mpmath (oracle only)."""
    th = [mp.mpf(v) for v in start]
    dim = len(th)

    def safe(p: list[mp.mpf]) -> mp.mpf:
        try:
            return ll(*p)
        except (NoValueError, ValueError, ZeroDivisionError):
            return -mp.inf

    for _ in range(200):
        g = mp.matrix([mp.diff(ll, th, tuple(int(i == j) for j in range(dim))) for i in range(dim)])
        h = _numeric_hessian(ll, th)
        try:
            step = -(h**-1) * g
        except ZeroDivisionError:
            step = g
        if mp.fdot(list(step), list(g)) <= 0:
            step = g * (mp.mpf(1) / (1 + mp.norm(g)))
        base = safe(th)
        lam = mp.mpf(1)
        while lam > mp.mpf(2) ** -80:
            trial = [th[i] + lam * step[i] for i in range(dim)]
            if safe(trial) >= base or mp.norm(step) * lam < tol:
                break
            lam /= 2
        th = [th[i] + lam * step[i] for i in range(dim)]
        if mp.norm(step) * lam < tol:
            return th
    msg = "mpmath Newton did not converge"
    raise ArithmeticError(msg)


def gev_fit_mle(data: list[float], start: list[float]) -> dict[str, mp.mpf]:
    """GEV maximum likelihood estimate (score = 0), route O and S from two starts."""
    xs = [mp.mpf(v) for v in data]

    def ll(a: mp.mpf, b: mp.mpf, c: mp.mpf) -> mp.mpf:
        return mp.fsum(gev_ll_terms(xs, a, b, c))

    th = _newton_max(ll, start, mp.mpf(10) ** -(mp.mp.dps - 12))
    return {"loc": th[0], "scale": th[1], "shape": th[2]}


def gpd_fit_mle(data: list[float], threshold: float, start: list[float]) -> dict[str, mp.mpf]:
    """GPD maximum likelihood estimate of (scale, shape) at a known threshold."""
    xs = [mp.mpf(v) for v in data]
    u = f(threshold)

    def ll(b: mp.mpf, c: mp.mpf) -> mp.mpf:
        return mp.fsum(gpd_ll_terms(xs, u, b, c))

    th = _newton_max(ll, start, mp.mpf(10) ** -(mp.mp.dps - 12))
    return {"loc": u, "scale": th[0], "shape": th[1]}


def _summed_hessian(term: Callable[..., Any], theta: list[Mpf], data: list[float]) -> Matrix:
    """Second derivatives in theta of the log-likelihood terms, summed over the data."""
    dim = len(theta)
    h = mp.matrix(dim, dim)
    for v in data:
        point = [*theta, mp.mpf(v)]
        for i in range(dim):
            for j in range(i, dim):
                order = [0] * (dim + 1)
                order[i] += 1
                order[j] += 1
                d = mp.diff(term, point, tuple(order))
                h[i, j] += d
                if i != j:
                    h[j, i] += d
    return h


def mle_condition(
    family: str, data: list[float], theta: list[Mpf], threshold: float | None
) -> list[Mpf]:
    """Sum over the data of |x_i d theta_j / d x_i| (implicit function theorem), per theta_j."""
    dim = len(theta)

    def term(*args: Mpf) -> Mpf:
        *p, x = args
        if family == "gev":
            return gev_ll_terms([x], p[0], p[1], p[2])[0]
        return gpd_ll_terms([x], f(threshold), p[0], p[1])[0]

    hinv = _summed_hessian(term, theta, data) ** -1

    def cross_gradient(v: float) -> Matrix:
        point = [*theta, mp.mpf(v)]
        return mp.matrix([mp.diff(term, point, tuple([int(i == j) for j in range(dim)] + [1]))
                          for i in range(dim)])

    out = [mp.mpf(0)] * dim
    for v in data:
        dth = -(hinv * cross_gradient(v))
        for j in range(dim):
            out[j] += abs(mp.mpf(v) * dth[j])
    if family == "gpd" and threshold:
        # The threshold moves every exceedance: d theta / d u = -sum_i d theta / d x_i.
        tot = mp.matrix(dim, 1)
        for v in data:
            tot += -(hinv * cross_gradient(v))
        for j in range(dim):
            out[j] += abs(f(threshold) * tot[j])
    return out


def is_float(v: object) -> bool:
    """Return True for a Python float that is finite."""
    return isinstance(v, float) and math.isfinite(v)
