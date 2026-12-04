"""Write the fixtures of ricemath-extreme. Run from the repository root.

    nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv (f64), values_f32.tsv (f32), samples.tsv, the method
constants src/generated/consts.rs and tests/fixtures/MANIFEST. Stops when routes O and S
differ, or when a row cannot be computed. The rules of each column are in the file header.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import math
import multiprocessing
import platform
import sys
import warnings
from importlib import import_module
from pathlib import Path
from typing import TYPE_CHECKING, Any, Protocol, TypeAlias

# Oracle dependencies are optional for the repository gate and have no bundled stubs.
mp = import_module("mpmath")
np = import_module("numpy")
scipy = import_module("scipy")
stats = import_module("scipy.stats")
MPFloat: TypeAlias = Any

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType


class ContinuousDistribution(Protocol):
    """The continuous distribution operations used by route X."""

    pdf: Callable
    logpdf: Callable
    cdf: Callable
    sf: Callable
    ppf: Callable
    isf: Callable
    mean: Callable
    var: Callable


def _load_formulas() -> ModuleType:
    """Load tools/oracle/formulas.py (python -I does not put this folder on sys.path)."""
    spec = importlib.util.spec_from_file_location(
        "formulas", Path(__file__).resolve().parent / "formulas.py"
    )
    if spec is None or spec.loader is None:
        msg = "cannot load oracle formulas"
        raise ImportError(msg)
    module = importlib.util.module_from_spec(spec)
    sys.modules["formulas"] = module
    spec.loader.exec_module(module)
    return module


fm = _load_formulas()

VERSION = "1.0"
ROOT = Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
S_TOL = mp.mpf(10) ** -20
X_DROP = 1e-6
F32_MAX = float(np.finfo(np.float32).max)
F32_TINY = float(np.finfo(np.float32).tiny)
F64_TINY = sys.float_info.min

SHAPES = [-2.0, -1.0, -0.5, -0.1, -1e-6, -1e-12, 0.0, 1e-12, 1e-6, 0.1, 0.5, 1.0, 3.0]
LOCSCALE = [(0.0, 1.0), (10.0, 2.5), (1e6, 1.0)]
Z_GEV = [-3.0, -1.0, -0.2, 0.0, 0.5, 1.0, 2.0, 5.0, 20.0, 100.0]
Z_GPD = [-0.5, 0.0, 1e-8, 0.01, 0.5, 1.0, 2.0, 5.0, 20.0, 100.0, 1e4]
P_GRID = [0.0, 1e-300, 1e-10, 0.01, 0.1, 0.36787944117144233, 0.5, 0.9, 0.99,
          1.0 - 1e-10, 1.0 - 2.0**-53, 1.0]
M_SHAPES = [-2.0, -1.0, -0.999, -0.5, -0.3, -0.25, -0.2499, -0.1, -1e-4, -1e-8, -1e-15, 0.0,
            1e-15, 1e-8, 1e-4, 0.1, 0.2499, 0.25, 0.3, 0.45, 0.4999, 0.5, 0.9, 0.99, 1.0, 2.0]
M_LOCSCALE = [(0.0, 1.0), (10.0, 2.5), (-1000.0, 0.003)]
PERIODS = [1.0 + 2.0**-20, 1.5, 2.0, 10.0, 100.0, 1e4, 1e8]
GPD_PERIODS = [1.0, 10.0, 100.0, 1e4, 1e6]
RATES = [1.0, 0.05, 1e-3]
GPD_LOCSCALE = [(0.0, 1.0), (20.0, 4.0), (1e6, 1.0)]

# k per function (PLAN.md design point C9).
K = {
    "gev_pdf": 16, "gev_ln_pdf": 16, "gev_cdf": 16, "gev_sf": 16, "gev_quantile": 16,
    "gpd_pdf": 16, "gpd_ln_pdf": 16, "gpd_cdf": 16, "gpd_sf": 16, "gpd_quantile": 16,
    "gev_return_level": 16, "gpd_return_level": 16,
    "gev_mean": 64, "gev_variance": 64, "gpd_mean": 16, "gpd_variance": 16,
    "gev_l_moments": 128, "gpd_l_moments": 16, "sample_l_moments": 64,
    "mean_excess": 64, "gpd_mean_excess": 16,
    "gev_log_likelihood": 256, "gpd_log_likelihood": 256,
    "gev_fit_pwm": 256, "gpd_fit_pwm": 256, "gev_fit_mle": 1024, "gpd_fit_mle": 1024,
}

# Samples: name -> (family, n, loc, scale, shape, seed, adjust). Data are f32 values.
SAMPLES = {
    "gev_a": ("gev", 60, 10.0, 2.0, 0.2, 101, False),
    "gev_b": ("gev", 200, 100.0, 15.0, -0.25, 102, False),
    "gev_c": ("gev", 40, 5.0, 1.0, 0.0, 103, True),
    "gev_d": ("gev", 25, 0.0, 1.0, 0.45, 104, False),
    "gev_far": ("gev", 50, 1e4, 0.5, 0.1, 105, False),
    "gpd_a": ("gpd", 80, 5.0, 1.5, 0.25, 201, False),
    "gpd_b": ("gpd", 150, 0.0, 3.0, -0.3, 202, False),
    "gpd_c": ("gpd", 50, 2.0, 1.0, 0.0, 203, True),
    "gpd_d": ("gpd", 30, 20.0, 4.0, 0.6, 204, False),
}
# Explicit density-sweep regressions for GEV Newton convergence, including affine inputs.
GEV_MLE_SAMPLES = {
    "gev_b_dense2": ("gev", 200, 100.0, 15.0, -0.25, 20102, False),
    "gev_b_dense5": ("gev", 200, 100.0, 15.0, -0.25, 50102, False),
    "gev_b_dense9": ("gev", 200, 100.0, 15.0, -0.25, 90102, False),
}
# Explicit GPD moment starts outside support in the density-ten sweep.
GPD_MLE_SAMPLES = {
    "gpd_b_dense1": ("gpd", 150, 0.0, 3.0, -0.3, 10202, False),
    "gpd_b_dense4": ("gpd", 150, 0.0, 3.0, -0.3, 40202, False),
    "gpd_b_dense9": ("gpd", 150, 0.0, 3.0, -0.3, 90202, False),
}
BAD_SAMPLES = {
    "short": [1.0, 2.0],
    "unsorted": [1.0, 3.0, 2.0, 4.0, 5.0],
    "nan": [1.0, float("nan"), 3.0],
    "flat": [2.0, 2.0, 2.0],
}


def f32(v: float) -> float:
    """Return the nearest f32 value, as a Python float."""
    return float(np.float32(v))


def make_sample(name: str) -> list[float]:
    """Return the data of a sample: f32 values, sorted ascending.

    A sample with `adjust` takes the first seed (counting up from its seed) whose PWM shape
    changes sign when its largest value moves between the second largest value and three
    times its value plus 10; then the largest value is set so that the PWM shape is near 0
    (a hard case of the fits: the limit branch at shape 0).
    """
    fam, n, loc, scale, shape, seed, adjust = (SAMPLES | GEV_MLE_SAMPLES | GPD_MLE_SAMPLES)[name]
    for s in range(seed, seed + 1000, 7):
        data = _draw(fam, n, (loc, scale, shape), s)
        if not adjust:
            return data
        moved = _adjust(fam, data, loc)
        if moved is not None:
            return moved
    msg = f"no seed for the sample {name}"
    raise ArithmeticError(msg)


def _draw(fam: str, n: int, params: tuple[float, float, float], seed: int) -> list[float]:
    loc, scale, shape = params
    u = np.random.Generator(np.random.PCG64(seed)).uniform(size=n)
    y = -np.log(u)
    if fam == "gev":
        w = -np.log(y) if shape == 0 else np.expm1(-shape * np.log(y)) / shape
    else:
        w = y if shape == 0 else np.expm1(shape * y) / shape
    data = sorted(f32(loc + scale * v) for v in w)
    if fam == "gpd":
        up = np.float32(np.inf)
        data = [v if v > loc else float(np.nextafter(np.float32(loc), up)) for v in data]
    return data


def _adjust(fam: str, data: list[float], loc: float) -> list[float] | None:
    """Move the largest value so that the PWM shape is near 0; None when no move can."""
    mp.mp.dps = 40

    def shape_of(top: float) -> MPFloat:
        d = [*data[:-1], top]
        if fam == "gev":
            return fm.gev_fit_pwm(d)["shape"]
        return fm.gpd_fit_pwm(d, loc)["shape"]

    lo, hi = data[-2], data[-1] * 3 + 10
    if not shape_of(lo) < 0 < shape_of(hi):
        return None
    for _ in range(60):
        mid = (lo + hi) / 2
        if shape_of(mid) < 0:
            lo = mid
        else:
            hi = mid
    cands = (f32(lo), f32(hi), float(np.nextafter(np.float32(lo), np.float32(np.inf))))
    best = min(cands, key=lambda t: abs(shape_of(t)))
    return sorted([*data[:-1], best])


# ---------------------------------------------------------------- one row


def fmt(v: float) -> str:
    """Shortest round-trip text of a binary64 value."""
    return repr(v)


class RouteError(ArithmeticError):
    """A route other than O (or the condition) found no value: a fault of the generator."""


def _not_o(fun: Callable) -> Callable:
    """Turn a NoValueError of a check route into a RouteError.

    Only route O may make an error row.
    """

    def wrapped(*args: object, **kw: object) -> object:
        try:
            return fun(*args, **kw)
        except fm.NoValueError as e:
            msg = f"{fun.__name__}{args!r}: no value"
            raise RouteError(msg) from e

    wrapped.__name__ = fun.__name__
    return wrapped


@_not_o
def cond(fun: Callable, args: list[float], skip: tuple[int, ...] = ()) -> MPFloat:
    """Sum over the arguments a of |a d fun / d a| (the condition of the problem)."""
    total = mp.mpf(0)
    for i, a in enumerate(args):
        if a == 0 or i in skip:
            continue

        def g(t: MPFloat, i: int = i) -> MPFloat:
            b = [mp.mpf(v) for v in args]
            b[i] = t
            return fun(*b)

        total += abs(mp.mpf(a) * _diff(g, mp.mpf(a)))
    return total


def _diff(g: Callable, a: MPFloat) -> MPFloat:
    """Return g'(a): central, or one-sided at an end of the support (x = loc of the GPD)."""
    for side in (0, 1, -1):
        try:
            return mp.diff(g, a, direction=side)
        except fm.NoValueError:
            continue
    raise fm.NoValueError


class Row:
    """One fixture row before the type rules."""

    def __init__(self, function: str, variant: str, args: list[float]) -> None:
        """Make a row of `function` at `args` (variant: '-', a sample, a field)."""
        self.function, self.variant, self.args = function, variant, args
        self.error = "-"
        self.o: MPFloat | None = None
        self.scale: MPFloat | None = None
        self.s: MPFloat | None = None
        self.x: float | None = None


def dist_row(row: Row) -> Row:
    """Rows of the scalar functions: O, S, X and the scale."""
    fun, a = row.function, row.args
    try:
        o, s, x, c = scalar(fun, a, row.variant)
    except fm.NoValueError:
        row.error = fm.NO_VALUE
        return row
    row.o, row.s, row.x, row.scale = o, s, x, abs(o) + c
    return row


def _scipy(call: Callable) -> float | None:
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            v = float(call())
        except (ValueError, OverflowError, ZeroDivisionError, FloatingPointError):
            return None
    return v if math.isfinite(v) else None


def scalar(fun: str, a: list[float], variant: str) -> tuple:
    """Route O, route S, route X and the condition of one scalar row."""
    mp.mp.dps = fm.O_DPS
    fam, _, name = fun.partition("_")
    if name in {"pdf", "ln_pdf", "cdf", "sf"}:
        base = fm.gev if fam == "gev" else fm.gpd
        o = base(name, *a)
        if o in (0, 1) and name != "ln_pdf":
            return o, None, _x_dist(fam, name, a), mp.mpf(0)
        c = cond(lambda *b: base(name, *b), a)
        if name == "ln_pdf":
            c += abs(mp.log(mp.mpf(a[2])))
        return o, _s_dist(fam, name, a, o), _x_dist(fam, name, a), c
    if name == "quantile":
        q = fm.gev_quantile if fam == "gev" else fm.gpd_quantile
        o = q(*a)
        c = cond(lambda *b: q(a[0], *b), a[1:]) if a[0] in (0.0, 1.0) else cond(q, a)
        return o, _s_quantile(fam, a, o), _x_dist(fam, name, a), c
    if name == "return_level":
        rl = fm.gev_return_level if fam == "gev" else fm.gpd_return_level
        o = rl(*a)
        return o, _s_return(fam, a, o), _x_return(fam, a), cond(rl, a)
    return _scalar_rest(fun, a, variant)


def _scalar_rest(fun: str, a: list[float], variant: str) -> tuple:
    """Route O, S, X and the condition of the moment, L-moment and mean-excess rows."""
    fam, _, name = fun.partition("_")
    if name in {"mean", "variance"}:
        mo = fm.gev_moment if fam == "gev" else fm.gpd_moment
        o = mo(name, *a)
        c = cond(lambda *b: mo(name, *b), a)
        return o, _s_moment(fam, name, a), _x_moment(fam, name, a), c
    if name == "l_moments":
        lf = fm.gev_l_moments if fam == "gev" else fm.gpd_l_moments
        o = lf(*a)[variant]
        c = cond(lambda *b: lf(*b)[variant], a)
        return o, _s_lmom(fam, a, variant), None, c
    if fun == "gpd_mean_excess":
        o = fm.gpd_mean_excess(*a)
        return o, _s_mean_excess(a), None, cond(fm.gpd_mean_excess, a)
    msg = f"no scalar rule for {fun}"
    raise KeyError(msg)


@_not_o
def _s_dist(fam: str, name: str, a: list[float], o: MPFloat) -> MPFloat | None:
    """Compute route S of the distribution functions.

    pdf and ln_pdf: the derivative of cdf (or of sf in the upper tail); cdf and sf: one Newton
    step of the closed-form quantile (an inverse route: cdf(x) = p when quantile(p) = x).
    """
    mp.mp.dps = fm.S_DPS + 20
    x, loc, scale, shape = (mp.mpf(v) for v in a)
    base = fm.gev if fam == "gev" else fm.gpd
    if name in {"pdf", "ln_pdf"}:
        # At the lower end of the GPD support the derivative is one-sided.
        side = 1 if fam == "gpd" and x == loc else 0
        # In the upper tail the derivative of the survival function keeps the digits.
        upper = base("cdf", x, loc, scale, shape) > mp.mpf(1) / 2
        which, sign = ("sf", -1) if upper else ("cdf", 1)
        d = sign * mp.diff(lambda t: base(which, t, loc, scale, shape), x, direction=side)
        return d if name == "pdf" else mp.log(d)
    q = fm.gev_quantile if fam == "gev" else fm.gpd_quantile
    d = base("pdf", x, loc, scale, shape)
    if d == 0:
        return None
    if name == "cdf":
        if o < mp.mpf(10) ** -250:
            return None
        return o + (x - q(o, loc, scale, shape)) * d
    if o < mp.mpf(10) ** -250:
        return None
    return o - (x - fm.upper_quantile(fam, o, loc, scale, shape)) * d


@_not_o
def _s_quantile(fam: str, a: list[float], o: MPFloat) -> MPFloat | None:
    if a[0] in (0.0, 1.0):
        return None
    mp.mp.dps = fm.S_DPS + 20
    base = fm.gev if fam == "gev" else fm.gpd
    p = mp.mpf(a[0])
    d = base("pdf", o, *a[1:])
    if d == 0:
        return None
    if p > mp.mpf(1) / 2:
        return o - ((1 - p) - base("sf", o, *a[1:])) / d
    return o + (p - base("cdf", o, *a[1:])) / d


@_not_o
def _s_return(fam: str, a: list[float], o: MPFloat) -> MPFloat | None:
    mp.mp.dps = fm.S_DPS + 20
    if fam == "gev":
        target = 1 / mp.mpf(a[0])
        rest = a[1:]
        d = fm.gev("pdf", o, *rest)
        return o - (target - fm.gev("sf", o, *rest)) / d
    target = 1 / (mp.mpf(a[0]) * mp.mpf(a[1]))
    rest = a[2:]
    d = fm.gpd("pdf", o, *rest)
    if d == 0:
        return None
    return o - (target - fm.gpd("sf", o, *rest)) / d


def _points(lo: MPFloat) -> list[MPFloat]:
    """Split points of a quantile integral on [lo, 1]: dense toward the singular end 1."""
    pts = [lo]
    pts += [1 - mp.mpf(10) ** -j for j in range(1, 13) if 1 - mp.mpf(10) ** -j > lo]
    return [*pts, mp.mpf(1)]


def _inner(fam: str) -> Callable:
    """Return the quantile function for a quadrature.

    It is 0 at a node that rounds to an end of [0, 1]: the weight of such a node is below
    1e-40, and the integrand grows at most like (1 - p)^(-1/2).
    """
    q = fm.gev_quantile if fam == "gev" else fm.gpd_quantile

    def inner(p: MPFloat, *rest: float) -> MPFloat:
        if p <= 0 or p >= 1:
            return mp.mpf(0)
        return q(p, *rest)

    return inner


@_not_o
def _s_moment(fam: str, name: str, a: list[float]) -> MPFloat | None:
    """Route S: the quantile integrals of the mean and of the variance."""
    mp.mp.dps = fm.S_DPS
    q = _inner(fam)
    # The quadrature is the slow part of the generator: route S checks the standard
    # location and scale only (loc and scale enter the closed forms affinely).
    if a[2] > (0.5 if name == "mean" else 0.25) or a[2] < -3 or a[:2] != [0.0, 1.0]:
        return None
    pts = [mp.mpf(0), *_points(mp.mpf(1) / 2)]
    mean = mp.quad(lambda p: q(p, *a), pts)
    if name == "mean":
        return mean
    return mp.quad(lambda p: (q(p, *a) - mean) ** 2, pts)


@_not_o
def _s_lmom(fam: str, a: list[float], field: str) -> MPFloat | None:
    mp.mp.dps = fm.S_DPS
    if a[2] > 0.5 or a[2] < -3 or a[:2] != [0.0, 1.0]:
        return None
    q = _inner(fam)
    pts = [mp.mpf(0), *_points(mp.mpf(1) / 2)]

    def lm(w: Callable) -> MPFloat:
        return mp.quad(lambda p: q(p, *a) * w(p), pts)

    v = {"l1": lambda: lm(lambda _p: 1),
         "l2": lambda: lm(lambda p: 2 * p - 1),
         "l3": lambda: lm(lambda p: 6 * p * p - 6 * p + 1),
         "t3": lambda: lm(lambda p: 6 * p * p - 6 * p + 1) / lm(lambda p: 2 * p - 1)}
    return v[field]()


@_not_o
def _s_mean_excess(a: list[float]) -> MPFloat | None:
    """Route S: the mean of Q(p) - v over p in [F(v), 1] (the quantile integral)."""
    mp.mp.dps = fm.S_DPS
    v, u, s, k = (mp.mpf(t) for t in a)
    if k > mp.mpf(0.5):
        return None
    sv = fm.gpd("sf", v, u, s, k)
    if sv < mp.mpf(10) ** -30:
        return None
    q = _inner("gpd")
    return mp.quad(lambda p: q(p, u, s, k) - v, _points(1 - sv)) / sv


def _frozen(fam: str, loc: float, scale: float, shape: float) -> ContinuousDistribution:
    if fam == "gev":
        return stats.genextreme(-shape, loc=loc, scale=scale)
    return stats.genpareto(shape, loc=loc, scale=scale)


@_not_o
def _x_dist(fam: str, name: str, a: list[float]) -> float | None:
    d = _frozen(fam, *a[1:])
    meth = {"pdf": d.pdf, "ln_pdf": d.logpdf, "cdf": d.cdf, "sf": d.sf, "quantile": d.ppf}[name]
    return _scipy(lambda: meth(a[0]))


@_not_o
def _x_return(fam: str, a: list[float]) -> float | None:
    if fam == "gev":
        return _scipy(lambda: _frozen(fam, *a[1:]).isf(1.0 / a[0]))
    return _scipy(lambda: _frozen(fam, *a[2:]).isf(1.0 / (a[0] * a[1])))


@_not_o
def _x_moment(fam: str, name: str, a: list[float]) -> float | None:
    d = _frozen(fam, *a)
    return _scipy(d.mean if name == "mean" else d.var)


# ---------------------------------------------------------------- data rows


def data_row(row: Row) -> Row:
    """Rows of the functions of a sample: O, S, X and the scale."""
    mp.mp.dps = fm.O_DPS
    sample, _, field = row.variant.partition("/")
    data = SAMPLE_DATA[sample]
    fun, a = row.function, row.args
    try:
        o, s, x, c = sample_value(fun, data, a, field)
    except fm.NoValueError:
        row.error = fm.NO_VALUE
        return row
    row.o, row.s, row.x, row.scale = o, s, x, abs(o) + c
    return row


def _weights(n: int) -> dict[str, list[MPFloat]]:
    w0 = [mp.mpf(1) / n] * n
    w1 = [mp.mpf(i) / ((n - 1) * n) for i in range(n)]
    w2 = [mp.mpf(i * (i - 1)) / ((n - 1) * (n - 2) * n) for i in range(n)]
    l2 = [2 * b - c for b, c in zip(w1, w0, strict=True)]
    l3 = [6 * c - 6 * b + d for c, b, d in zip(w2, w1, w0, strict=True)]
    return {"l1": w0, "l2": l2, "l3": l3}


def sample_value(fun: str, data: list[float], a: list[float], field: str) -> tuple:
    """Route O, S, X and the condition of a row of a sample function."""
    if fun == "sample_l_moments":
        o_all = fm.sample_l_moments(data)
        s = fm.sample_l_moments_u(data).get(field)
        w = _weights(len(data))
        if field == "t3":
            wt = [(c - o_all["t3"] * b) / o_all["l2"]
                  for b, c in zip(w["l2"], w["l3"], strict=True)]
        else:
            wt = w[field]
        c = mp.fsum(abs(mp.mpf(v) * t) for v, t in zip(data, wt, strict=True))
        x = None
        if field != "t3":
            r = {"l1": 1, "l2": 2, "l3": 3}[field]
            x = _scipy(lambda: stats.lmoment(np.array(data), order=r, standardize=False))
        return o_all[field], s, x, c
    if fun in {"gev_fit_pwm", "gpd_fit_pwm"}:
        return _pwm(fun, data, a, field)
    if fun in {"gev_log_likelihood", "gpd_log_likelihood"}:
        return _loglik(fun, data, a)
    if fun == "gpd_fit_mle":
        # The specified moment start must support every observation, even if another
        # oracle start would reach a maximum; no numeric tolerance applies otherwise.
        excesses = [mp.mpf(v) - mp.mpf(a[0]) for v in data]
        mean = mp.fsum(excesses) / len(excesses)
        variance = mp.fsum((v - mean) ** 2 for v in excesses) / len(excesses)
        shape = max(mp.mpf("-0.4"), min(mp.mpf("0.4"), (1 - mean ** 2 / variance) / 2))
        scale = mean * (1 - shape)
        if any(1 + shape * v / scale <= 0 for v in excesses):
            raise fm.NoValueError
    if fun in {"gev_fit_mle", "gpd_fit_mle"}:
        return _mle(fun, data, a, field)
    if fun == "mean_excess":
        o = fm.mean_excess(data, a[0])
        u = mp.mpf(a[0])
        ex = [mp.mpf(v) - u for v in data if mp.mpf(v) > u]
        s = mp.fsum(ex) / len(ex)
        c = mp.fsum(abs(mp.mpf(v)) for v in data if mp.mpf(v) > u) / len(ex) + abs(u)
        arr = np.array(data)
        x = _scipy(lambda: np.mean(arr[arr > a[0]] - a[0]))
        return o, s, x, c
    msg = f"no sample rule for {fun}"
    raise KeyError(msg)


def _pwm(fun: str, data: list[float], a: list[float], field: str) -> tuple:
    """Compute the PWM oracle, independent route, and condition."""
    if fun != "gev_fit_pwm":
        return _gpd_pwm(data, a, field)
    o_all = fm.gev_fit_pwm(data)
    lm = fm.sample_l_moments(data)
    su = fm.sample_l_moments_u(data)
    s = fm.gev_from_l(
        {"l1": su["l1"], "l2": su["l2"], "t3": su.get("t3", lm["t3"])}, "anderson")[field]
    keys = ["l1", "l2", "t3"]

    def g(l1: MPFloat, l2: MPFloat, t3: MPFloat) -> MPFloat:
        return fm.gev_from_l({"l1": l1, "l2": l2, "t3": t3}, "bisect")[field]

    point = [lm[k] for k in keys]
    w = _weights(len(data))
    wt3 = [(c - lm["t3"] * b) / lm["l2"] for b, c in zip(w["l2"], w["l3"], strict=True)]
    wts = [w["l1"], w["l2"], wt3]
    mp.mp.dps = 40
    grads = [mp.diff(g, point, tuple(int(i == j) for j in range(3))) for i in range(3)]
    c = mp.fsum(abs(mp.mpf(v) * mp.fsum(grads[r] * wts[r][i] for r in range(3)))
                for i, v in enumerate(data))
    mp.mp.dps = fm.O_DPS
    return o_all[field], s, None, c


def _gpd_pwm(data: list[float], a: list[float], field: str) -> tuple:
    """Compute the GPD PWM oracle, independent route, and condition."""
    u = a[0]
    o_all = fm.gpd_fit_pwm(data, u)
    if field == "loc":
        return o_all[field], o_all[field], None, mp.mpf(0)
    y = [mp.mpf(v) - mp.mpf(u) for v in data]
    n = len(y)
    pair = mp.fsum((y[i] - y[j]) for i in range(n) for j in range(i))
    l1s, l2s = mp.fsum(y) / n, pair / (n * (n - 1))
    shape_s = 2 - l1s / l2s
    s = {"scale": l1s * (1 - shape_s), "shape": shape_s}[field]
    w = _weights(n)

    def g(l1: MPFloat, l2: MPFloat) -> MPFloat:
        k = 2 - l1 / l2
        return {"scale": l1 * (1 - k), "shape": k}[field]

    l1o, l2o = mp.fsum(y) / n, mp.fsum(t * y[i] for i, t in enumerate(w["l2"]))
    g1 = mp.diff(g, [l1o, l2o], (1, 0))
    g2 = mp.diff(g, [l1o, l2o], (0, 1))
    c = mp.fsum(abs(mp.mpf(v) * (g1 * w["l1"][i] + g2 * w["l2"][i])) for i, v in enumerate(data))
    c += abs(mp.mpf(u) * g1)
    return o_all[field], s, None, c


def _loglik(fun: str, data: list[float], a: list[float]) -> tuple:
    p = [mp.mpf(v) for v in a]
    terms_of = fm.gev_ll_terms if fun == "gev_log_likelihood" else fm.gpd_ll_terms
    terms = terms_of(data, *p)
    o = mp.fsum(terms)
    c = mp.mpf(0)
    for v, t in zip(data, terms, strict=True):

        def one(x: MPFloat, b0: MPFloat, b1: MPFloat, b2: MPFloat) -> MPFloat:
            return terms_of([x], b0, b1, b2)[0]

        point = [mp.mpf(v), *p]
        c += abs(t)
        for i in range(4):
            if point[i] != 0:
                c += abs(point[i] * mp.diff(one, point, tuple(int(i == j) for j in range(4))))
    mp.mp.dps = fm.S_DPS
    base = fm.gev if fun == "gev_log_likelihood" else fm.gpd
    s = mp.fsum(mp.log(mp.diff(lambda t: base("cdf", t, *p), mp.mpf(v))) for v in data)
    mp.mp.dps = fm.O_DPS
    d = (_frozen("gev", *a) if fun == "gev_log_likelihood" else _frozen("gpd", *a))
    x = _scipy(lambda: np.sum(d.logpdf(np.array(data))))
    return o, s, x, c


MLE_CACHE: dict[tuple[str, str], tuple] = {}


def _mle(fun: str, data: list[float], a: list[float], field: str) -> tuple:
    fam = fun[:3]
    mp.mp.dps = 50
    if fam == "gev":
        pw = fm.gev_fit_pwm(data)
        start = [pw["loc"], pw["scale"], min(pw["shape"], mp.mpf(0.4))]
        o_all = fm.gev_fit_mle(data, start)
        c, xi, sp = stats.genextreme.fit(np.array(data))
        start2 = [mp.mpf(xi), mp.mpf(sp), mp.mpf(-c)]
        s_all = fm.gev_fit_mle(data, start2)
        theta = [o_all["loc"], o_all["scale"], o_all["shape"]]
        conds = fm.mle_condition("gev", data, theta, None)
        x_all = {"loc": xi, "scale": sp, "shape": -c}
        names = ["loc", "scale", "shape"]
    else:
        u = a[0]
        pw = fm.gpd_fit_pwm(data, u)
        start = [pw["scale"], pw["shape"]]
        o_all = fm.gpd_fit_mle(data, u, start)
        c, _, sp = stats.genpareto.fit(np.array(data), floc=u)
        s_all = fm.gpd_fit_mle(data, u, [mp.mpf(sp) * 1.1, mp.mpf(c) * 0.9 + 0.01])
        theta = [o_all["scale"], o_all["shape"]]
        conds = [mp.mpf(0), *fm.mle_condition("gpd", data, theta, u)]
        x_all = {"loc": u, "scale": sp, "shape": c}
        names = ["loc", "scale", "shape"]
    i = names.index(field)
    mp.mp.dps = fm.O_DPS
    return o_all[field], s_all[field], float(x_all[field]), conds[i]


# ---------------------------------------------------------------- the row list


def grid(points: list, phase: int, density: int) -> list:
    """Refine one grid in bounded, paired sweeps without a Cartesian explosion.

    Sweep zero is the original grid, including its ordering. Each other sweep moves
    each point toward its neighbour; the final point uses the remaining end of the last interval.
    Float rounding can exhaust a very narrow interval, so repeated points are kept.
    """
    if phase == 0 or len(points) < 2:
        return points
    out = []
    for i, point in enumerate(points):
        neighbour = points[i + 1] if i + 1 < len(points) else points[i - 1]
        fraction = phase / (density + 1)
        if i + 1 == len(points):
            fraction /= density
        if isinstance(point, tuple):
            value = tuple(a + (b - a) * fraction
                          for a, b in zip(point, neighbour, strict=True))
        else:
            value = point + (neighbour - point) * fraction
        out.append(value)
    return out


def scalar_rows(density: int = 1) -> list[Row]:
    """Return every value row of the scalar functions (f64 arguments)."""
    rows = []
    for phase in range(density):
        for fam, zs in (("gev", Z_GEV), ("gpd", Z_GPD)):
            rows += _dist_rows(fam, zs, phase, density) + _moment_rows(fam, phase, density)
        rows += _return_rows(phase, density) + _mean_excess_rows(phase, density)
    return rows


def _dist_rows(fam: str, zs: list[float], phase: int, density: int) -> list[Row]:
    pairs = grid(LOCSCALE if fam == "gev" else GPD_LOCSCALE, phase, density)
    rows = [Row(f"{fam}_{name}", "-", [loc + scale * z, loc, scale, shape])
            for name in ("pdf", "ln_pdf", "cdf", "sf")
            for shape in grid(SHAPES, phase, density)
            for loc, scale in pairs
            for z in grid(_z_points(fam, zs, shape), phase, density)]
    rows += [Row(f"{fam}_quantile", "-", [p, loc, scale, shape])
             for shape in grid(SHAPES, phase, density) for loc, scale in pairs
             for p in grid(P_GRID, phase, density)]
    return rows


def _moment_rows(fam: str, phase: int, density: int) -> list[Row]:
    rows = [Row(f"{fam}_{name}", "-", [loc, scale, shape])
            for name in ("mean", "variance")
            for shape in grid(M_SHAPES, phase, density)
            for loc, scale in grid(M_LOCSCALE, phase, density)]
    rows += [Row(f"{fam}_l_moments", fld, [loc, scale, shape])
             for shape in grid(M_SHAPES, phase, density)
             for loc, scale in grid(M_LOCSCALE, phase, density)
             for fld in ("l1", "l2", "l3", "t3")]
    return rows


def _return_rows(phase: int, density: int) -> list[Row]:
    rows = [Row("gev_return_level", "-", [t, loc, scale, shape])
            for shape in grid(SHAPES, phase, density)
            for loc, scale in grid(LOCSCALE, phase, density) for t in grid(PERIODS, phase, density)]
    rows += [Row("gpd_return_level", "-", [t, r, u, scale, shape])
             for shape in grid(SHAPES, phase, density)
             for u, scale in grid(GPD_LOCSCALE, phase, density)
             for t in grid(GPD_PERIODS, phase, density) for r in grid(RATES, phase, density)]
    return rows


def _mean_excess_rows(phase: int, density: int) -> list[Row]:
    return [Row("gpd_mean_excess", "-", [u + dv * scale, u, scale, shape])
            for shape in grid([-0.5, -1e-9, 0.0, 1e-9, 0.3, 0.9], phase, density)
            for u, scale in grid(GPD_LOCSCALE, phase, density)
            for dv in grid([0.0, 0.5, 3.0, 1e3], phase, density)]


def _z_points(fam: str, zs: list[float], shape: float) -> list[float]:
    out = zs.copy()
    if abs(shape) >= 0.1:
        end = -1.0 / shape
        if fam == "gev" or shape < 0:
            inside = end + 1e-6 * abs(end) * (1 if shape > 0 else -1)
            outside = end - 0.5 * abs(end) * (1 if shape > 0 else -1)
            out += [inside, outside]
    return out


def sample_specs(density: int) -> dict:
    """Keep the original samples and add deterministic draws for each paired sweep."""
    specs = SAMPLES.copy()
    for phase in range(1, density):
        for name, spec in SAMPLES.items():
            fam, n, loc, scale, shape, seed, adjust = spec
            specs[f"{name}_dense{phase}"] = (
                fam, n, loc, scale, shape, seed + 10000 * phase, adjust)
    return specs


def sample_rows(density: int = 1) -> list[Row]:
    """Every value row of the sample functions."""
    rows = []
    for name, spec in SAMPLES.items():
        phase = int(name.partition("_dense")[2] or 0)
        fam, _, loc, scale, shape = spec[:5]
        rows.extend(Row("sample_l_moments", f"{name}/{fld}", [])
                    for fld in ("l1", "l2", "l3", "t3"))
        data = SAMPLE_DATA[name]
        extra = [loc]
        parameters = [(loc, scale, shape), (loc, 2 * scale, 0.0),
                      (loc, scale, 1e-9), (loc, scale * 0.5, 0.3)]
        if fam == "gev":
            extra = []
            parameters[1:3] = [(loc + scale, 2 * scale, 0.0), (loc, scale, -1e-9)]
        rows += [Row(f"{fam}_fit_{method}", f"{name}/{field}", extra)
                 for method in ("pwm", "mle") for field in ("loc", "scale", "shape")]
        rows += [Row(f"{fam}_log_likelihood", name, [f32(v) for v in p])
                 for p in grid(parameters, phase, density)]
        rows += [Row("mean_excess", name, [data[int(q * (len(data) - 1))]])
                 for q in grid([0.0, 0.5, 0.9], phase, density)]
        rows.append(Row("mean_excess", name, [data[-1]]))
    rows += [Row("gev_fit_mle", f"{name}/{field}", [])
             for name in GEV_MLE_SAMPLES if name not in SAMPLES
             for field in ("loc", "scale", "shape")]
    rows += [Row("gpd_fit_mle", f"{name}/{field}", [spec[2]])
             for name, spec in GPD_MLE_SAMPLES.items() if name not in SAMPLES
             for field in ("loc", "scale", "shape")]
    return rows


NAN, INF = float("nan"), float("inf")


def error_rows() -> list[Row]:
    """Rows that must give InvalidInput (with the argument name) or NoValue."""
    out = []

    def bad(fun: str, variant: str, args: list[float], err: str) -> None:
        r = Row(fun, variant, args)
        r.error = err
        out.append(r)

    for fam in ("gev", "gpd"):
        _dist_errors(bad, fam)
        _moment_errors(bad, fam)
    _level_errors(bad)
    _data_errors(bad)
    return out


def _dist_errors(bad: Callable, fam: str) -> None:
    good4 = {"x": 1.0, "p": 0.5, "loc": 0.0, "scale": 1.0, "shape": 0.1}
    for name in ("pdf", "ln_pdf", "cdf", "sf", "quantile"):
        first = "p" if name == "quantile" else "x"
        names = [first, "loc", "scale", "shape"]
        for i, arg in enumerate(names):
            vals = [NAN, INF, -INF]
            if arg == "scale":
                vals += [0.0, -1.0]
            if arg == "p":
                vals += [-0.1, 1.5]
            for v in vals:
                args = [good4[n] for n in names]
                args[i] = v
                bad(f"{fam}_{name}", "-", args, f"InvalidInput:{arg}")


def _moment_errors(bad: Callable, fam: str) -> None:
    for name in ("mean", "variance", "l_moments"):
        fields = ("l1", "l2", "l3", "t3") if name == "l_moments" else ("-",)
        for i, arg in enumerate(["loc", "scale", "shape"]):
            vals = [NAN, INF] + ([0.0, -2.0] if arg == "scale" else [])
            for v in vals:
                args = [0.0, 1.0, 0.1]
                args[i] = v
                for fld in fields:
                    bad(f"{fam}_{name}", fld, args, f"InvalidInput:{arg}")


def _level_errors(bad: Callable) -> None:
    for v, err in ((1.0, "period"), (0.5, "period"), (NAN, "period"), (INF, "period")):
        bad("gev_return_level", "-", [v, 0.0, 1.0, 0.1], f"InvalidInput:{err}")
    for i, arg in enumerate(["loc", "scale", "shape"]):
        args = [10.0, 0.0, 1.0, 0.1]
        args[i + 1] = NAN
        bad("gev_return_level", "-", args, f"InvalidInput:{arg}")
    gpd_rl = [("period", 0, [0.0, -1.0, NAN, INF]), ("rate", 1, [0.0, 1.5, NAN]),
              ("threshold", 2, [NAN, INF]), ("scale", 3, [0.0, NAN]), ("shape", 4, [NAN, INF])]
    for arg, i, vals in gpd_rl:
        for v in vals:
            args = [10.0, 0.5, 0.0, 1.0, 0.1]
            args[i] = v
            bad("gpd_return_level", "-", args, f"InvalidInput:{arg}")
    me = [("level", 0, [NAN, INF, -1.0]), ("threshold", 1, [NAN, INF]), ("scale", 2, [0.0, NAN]),
          ("shape", 3, [NAN, INF])]
    for arg, i, vals in me:
        for v in vals:
            args = [1.0, 0.0, 1.0, 0.1]
            args[i] = v
            bad("gpd_mean_excess", "-", args, f"InvalidInput:{arg}")
    bad("gpd_mean_excess", "-", [10.0, 0.0, 1.0, -0.5], fm.NO_VALUE)


def _data_errors(bad: Callable) -> None:
    sorted_funs = [("sample_l_moments", ("l1", "l2", "l3", "t3"), []),
                   ("gev_fit_pwm", ("loc", "scale", "shape"), []),
                   ("gpd_fit_pwm", ("loc", "scale", "shape"), [0.0])]
    for fun, fields, extra in sorted_funs:
        for sample in ("short", "unsorted", "nan"):
            for fld in fields:
                bad(fun, f"{sample}/{fld}", extra, "InvalidInput:data")
        for fld in fields:
            bad(fun, f"flat/{fld}", extra, fm.NO_VALUE)
    for fun, fields, extra in (("gev_fit_mle", ("loc", "scale", "shape"), []),
                               ("gpd_fit_mle", ("loc", "scale", "shape"), [0.0])):
        for sample in ("short", "nan"):
            for fld in fields:
                bad(fun, f"{sample}/{fld}", extra, "InvalidInput:data")
        for fld in fields:
            bad(fun, f"flat/{fld}", extra, fm.NO_VALUE)
    for fld in ("loc", "scale", "shape"):
        bad("gpd_fit_pwm", f"gpd_a/{fld}", [6.0], "InvalidInput:data")
        bad("gpd_fit_mle", f"gpd_a/{fld}", [6.0], "InvalidInput:data")
        bad("gpd_fit_pwm", f"gpd_a/{fld}", [NAN], "InvalidInput:threshold")
        bad("gpd_fit_mle", f"gpd_a/{fld}", [NAN], "InvalidInput:threshold")
    bad("gev_log_likelihood", "nan", [0.0, 1.0, 0.1], "InvalidInput:data")
    bad("gev_log_likelihood", "gev_a", [10.0, 0.0, 0.1], "InvalidInput:scale")
    bad("gev_log_likelihood", "gev_a", [NAN, 1.0, 0.1], "InvalidInput:loc")
    bad("gev_log_likelihood", "gev_a", [10.0, 1.0, INF], "InvalidInput:shape")
    bad("gev_log_likelihood", "gev_a", [10.0, 1.0, -2.0], fm.NO_VALUE)
    bad("gpd_log_likelihood", "nan", [0.0, 1.0, 0.1], "InvalidInput:data")
    bad("gpd_log_likelihood", "gpd_a", [6.0, 1.0, 0.1], fm.NO_VALUE)
    bad("gpd_log_likelihood", "gpd_a", [NAN, 1.0, 0.1], "InvalidInput:threshold")
    bad("gpd_log_likelihood", "gpd_a", [5.0, -1.0, 0.1], "InvalidInput:scale")
    bad("gpd_log_likelihood", "gpd_a", [5.0, 1.0, NAN], "InvalidInput:shape")
    bad("mean_excess", "nan", [0.0], "InvalidInput:data")
    bad("mean_excess", "gev_a", [NAN], "InvalidInput:threshold")
    bad("mean_excess", "gev_a", [1e6], fm.NO_VALUE)


def is_scalar(row: Row) -> bool:
    """Return True for a row of a function without data."""
    return row.variant == "-" or (row.function.endswith("l_moments") and "/" not in row.variant)


def compute(row: Row) -> Row:
    """Route O, S and X of one row (worker process)."""
    if row.error != "-":
        return row
    return dist_row(row) if is_scalar(row) else data_row(row)


SAMPLE_DATA: dict[str, list[float]] = {}


def _init(data: dict[str, list[float]]) -> None:
    SAMPLE_DATA.update(data)


# ---------------------------------------------------------------- the files


def check_s(rows: list[Row]) -> tuple[float, int]:
    """Stop when route O and route S differ; return the largest difference and the count."""
    worst, count = 0.0, 0
    for r in rows:
        if r.error != "-" or r.s is None:
            continue
        count += 1
        assert r.o is not None
        assert r.scale is not None
        diff = abs(r.o - r.s) / max(r.scale, mp.mpf(10) ** -300)
        worst = max(worst, float(diff))
        if diff > S_TOL:
            msg = f"routes O and S differ: {r.function} {r.variant} {r.args}: {r.o} {r.s}"
            raise ArithmeticError(msg)
    return worst, count


def type_rows(rows: list[Row], typ: str) -> tuple[list[str], dict[str, int]]:
    """Return the text lines of one type, and the counts of rows not written."""
    tiny, big = (F64_TINY, sys.float_info.max) if typ == "f64" else (F32_TINY, F32_MAX)
    lines, dropped = [], {"below the smallest normal value": 0, "x dropped": 0}
    for r in rows:
        a = [fmt(v) for v in r.args] + ["-"] * (5 - len(r.args))
        k = K[r.function]
        if r.error != "-":
            lines.append("\t".join([r.function, r.variant, *a, r.error, "-", "-", "-", str(k),
                                    "-"]))
            continue
        assert r.o is not None
        assert r.scale is not None
        o = float(r.o)
        if abs(r.o) > big:
            lines.append("\t".join([r.function, r.variant, *a, fm.NO_VALUE, "-", "-", "-", str(k),
                                    "-"]))
            continue
        if r.o != 0 and abs(r.o) < tiny:
            dropped["below the smallest normal value"] += 1
            continue
        x = "-"
        if r.x is not None:
            if abs(r.x - o) <= X_DROP * float(r.scale):
                x = fmt(r.x)
            else:
                dropped["x dropped"] += 1
        bound_scale = float(r.scale)
        lines.append("\t".join([r.function, r.variant, *a, "-", fmt(o), mp.nstr(r.o, 30),
                                fmt(bound_scale), str(k), x]))
    return lines, dropped


def f32_args(row: Row) -> Row:
    """Return the row with its arguments rounded to f32 (the oracle is computed again)."""
    r = Row(row.function, row.variant, [f32(v) for v in row.args])
    r.error = row.error
    return r


HEADER_COLUMNS = "function\tvariant\ta1\ta2\ta3\ta4\ta5\terror\to\to_dec\tscale\tk\tx"


def header(typ: str, n: int, s_stats: tuple[float, int], dropped: dict, date: str) -> str:
    """Return the header lines of a value file (s_stats: worst route O-S difference, row count)."""
    s_worst, s_count = s_stats
    lines = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
         f"python {platform.python_version()}; mpmath {mp.__version__}; "
         f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}"),
        f"# file: {typ} values of every function of the plan; {n} rows",
        ("# eps = 2^-52 (f64 file) or 2^-23 (f32 file); the inputs of the f32 file are rounded to "
         "f32 and the oracle is computed at the rounded inputs; o is the nearest binary64 value of "
         f"route O (mpmath at {fm.O_DPS} digits); o_dec: 30 digits"),
        ("# shape convention: xi of Coles (GEV cdf exp(-(1 + xi z)^(-1/xi)), GPD cdf "
         "1 - (1 + xi z)^(-1/xi), z = (x - loc) / scale); scipy genextreme has c = -xi, "
         "genpareto c = xi"),
        ("# columns: function variant a1 .. a5: variant is '-', a field (l1 l2 l3 t3) of the "
         "L-moments of a distribution, or sample[/field] (samples.tsv; field loc scale shape or "
         "l1 l2 l3 t3); a1 .. a5 are the numeric arguments after the data in the order of the "
         "signature ('-': none)"),
        ("# error: '-' (a value), NoValue (Error::NoValue; also a value above the largest finite "
         "value of the type) or InvalidInput:<name> (Error::InvalidInput with that name)"),
        ("# route O check: |y - o| <= k * eps * scale. scale = |o| + sum over the numeric "
         "arguments a of |a * d o / d a| + (sample functions) sum over the data x_i of "
         "|x_i * d o / d x_i| (the error that a relative change of one eps in each input "
         "causes); ln_pdf adds |ln scale|; log_likelihood adds the sum of |term_i| and the "
         "condition of each term; a fit uses the implicit function theorem at the solution; "
         "scale 0: the result must be exact"),
        ("# k per function: 16 for the closed forms, 64 for the functions with the gamma "
         "function and for the sums of a sample, 256 for the log-likelihoods and the PWM fits, "
         "1024 for the maximum likelihood fits (PLAN.md design point C9)"),
        ("# x (route X): scipy.stats float64 (genextreme, genpareto, lmoment, fit; numpy mean for "
         "mean_excess); '-': none, or dropped (farther than 1e-6 * scale from o); "
         "check |y - x| <= k * eps * scale + |x - o|"),
        (f"# largest difference of routes O and S in units of scale: {s_worst:.2e} over "
         f"{s_count} rows with a route S value (the generator stops above 1e-20)"),
        "# rows not written: " + ", ".join(f"{k}: {v}" for k, v in dropped.items()),
    ]
    return "\n".join(lines) + "\n" + HEADER_COLUMNS + "\n"


def rust_lit(v: float) -> str:
    """Return a shortest round-trip f64 literal with `_` between groups of 3 digits.

    This is the form of clippy's unreadable_literal rule.
    """
    text = repr(v)
    mant, _, exp = text.partition("e")
    whole, _, frac = mant.partition(".")
    sign = "-" if whole.startswith("-") else ""
    whole = whole.lstrip("-")
    head = len(whole) % 3 or 3
    groups = [whole[:head]] + [whole[i:i + 3] for i in range(head, len(whole), 3)]
    out = sign + "_".join(groups)
    if frac:
        out += "." + "_".join(frac[i:i + 3] for i in range(0, len(frac), 3))
    return out + (f"e{exp}" if exp else "")


def consts_rs() -> str:
    """Return the method constants: zeta(n) for n = 2 .. 60 and the Euler constant."""
    mp.mp.dps = 40
    lines = [
        "// Generated by tools/oracle/gen_fixtures.py (mpmath). Do not edit: the MANIFEST",
        "// holds the sha256 of this file.",
        "",
        "/// The Euler constant gamma, the nearest `f64`.",
        f"pub(crate) const EULER: f64 = {rust_lit(float(mp.euler))};",
        "",
        "/// `ZETA[i]` is `zeta(i + 2)`, the nearest `f64` (i = 0 .. 58).",
        "pub(crate) const ZETA: [f64; 59] = [",
    ]
    lines += [f"    {rust_lit(float(mp.zeta(n)))}," for n in range(2, 61)]
    lines.append("];")
    return "\n".join(lines) + "\n"


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    """Validate density and output before any fixture is written."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--procs", type=int, default=8)
    ap.add_argument("--density", type=int, default=1)
    ap.add_argument("--out", type=Path)
    args = ap.parse_args(argv)
    if args.density < 1:
        ap.error("--density must be a positive integer")
    if args.procs < 1:
        ap.error("--procs must be a positive integer")
    if args.out is None:
        if args.density > 1:
            ap.error("--out is required when --density > 1")
        args.out = FIX
    else:
        args.out = args.out.resolve()
    if args.density == 1:
        return args
    if args.out.is_relative_to(FIX):
        ap.error("dense output must be outside tests/fixtures/")
    for name in ("values.tsv", "values_f32.tsv", "samples.tsv", "MANIFEST"):
        if (args.out / name).is_symlink():
            ap.error("dense output files must not be symbolic links")
    return args


def main() -> None:
    """Make every fixture file and the MANIFEST."""
    args = parse_args()
    fix = args.out
    fix.mkdir(parents=True, exist_ok=True)
    SAMPLES.update(sample_specs(args.density))
    data = {name: make_sample(name) for name in SAMPLES}
    data.update({name: make_sample(name) for name in GEV_MLE_SAMPLES if name not in data})
    data.update({name: make_sample(name) for name in GPD_MLE_SAMPLES if name not in data})
    data.update(BAD_SAMPLES)
    _init(data)
    with (fix / "samples.tsv").open("w", encoding="utf-8") as out:
        out.write(f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {args.date}\n")
        out.write("# the data of each sample, f32 values, in the order of the index (sorted "
                  "ascending except the sample 'unsorted'); family, n, loc, scale, shape and "
                  "seed of the numpy PCG64 draw are in tools/oracle/gen_fixtures.py\n")
        if args.density > 1:
            out.write(f"# density: {args.density}\n")
        out.write("sample\tindex\tvalue\n")
        n_samples = 0
        for name, vals in data.items():
            for i, v in enumerate(vals):
                out.write(f"{name}\t{i}\t{fmt(v)}\n")
                n_samples += 1
    base = scalar_rows(args.density) + sample_rows(args.density)
    errors = error_rows()
    with multiprocessing.Pool(args.procs, initializer=_init, initargs=(data,)) as pool:
        done64 = pool.map(compute, base, chunksize=2)
        scalar32 = [f32_args(r) for r in base if is_scalar(r)]
        done32 = iter(pool.map(compute, scalar32, chunksize=4))
    # The data of a sample are f32 values: its rows are the same in both files.
    by_type = {"f64": done64 + errors,
               "f32": [next(done32) if is_scalar(r) else r for r in done64]
                      + [f32_args(r) for r in errors]}
    manifest = []
    for typ, name in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
        rows = by_type[typ]
        s_worst, s_count = check_s(rows)
        lines, dropped = type_rows(rows, typ)
        text = header(typ, len(lines), (s_worst, s_count), dropped, args.date) + "\n".join(lines)
        if args.density > 1:
            text = f"# density: {args.density}\n" + text
        (fix / name).write_text(text + "\n", encoding="utf-8")
        manifest.append((fix / name, len(lines)))
    manifest.append((fix / "samples.tsv", n_samples))
    consts = ROOT / "src" / "generated" / "consts.rs"
    if fix == FIX:
        consts.write_text(consts_rs(), encoding="utf-8")
    manifest += [(consts, 0), (ROOT / "tools/oracle/formulas.py", 0),
                 (ROOT / "tools/oracle/gen_fixtures.py", 0)]
    out = [("# sha256 of each fixture file, of the method constants and of the generator "
            "sources; rows = data rows (0 for a source file). Written by "
            "tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py.")]
    if args.density > 1:
        out.append(f"# density: {args.density}")
    for path, n in manifest:
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        label = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
        out.append(f"{digest}  {n}  {label.as_posix()}")
    (fix / "MANIFEST").write_text("\n".join(out) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
