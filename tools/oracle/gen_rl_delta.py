"""Make tests/data/rl_delta.tsv and rl_delta_f32.tsv: return-level gradients and variances.

Route O is mpmath at 60 digits. Route X is numpy central differences of the return level in
float64. The factor k of a row comes from a float mirror of the Rust method in the type of the
file. Run from the repository root:
    nice -n 10 python3 -I tools/oracle/gen_rl_delta.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import platform
from pathlib import Path

import mpmath
import numpy as np
import scipy
from mpmath import mp

mp.dps = 60
ROOT = Path(__file__).resolve().parents[2]
SHAPES = [-0.5, -0.3, -0.1, 0.0, 1e-12, 0.1, 0.3, 0.5]
PERIODS = [2.0, 10.0, 100.0, 1000.0, 1e4]
RATES = [1.0, 0.5, 0.2, 0.05]
LOWER = [[1.0, 0.0, 0.0], [0.3, 0.8, 0.0], [-0.2, 0.1, 0.6]]
GEN = "tools/oracle/gen_rl_delta.py 1.0"
COLUMNS = "function\tcomp\ta1\ta2\ta3\ta4\ta5\tcov\terror\to\to_dec\tscale\tk\tx"
NAN = float("nan")


def h_mp(u: mpmath.mpf) -> mpmath.mpf:
    """(1 - e^u + u e^u) / u^2 at high precision."""
    if u == 0:
        return mp.mpf(1) / 2
    with mp.workdps(150):
        return (1 - mp.exp(u) + u * mp.exp(u)) / (u * u)


def exprel_mp(v: mpmath.mpf) -> mpmath.mpf:
    """expm1(v) / v at high precision."""
    if v == 0:
        return mp.mpf(1)
    with mp.workdps(150):
        return mp.expm1(v) / v


def grad_mp(fun: str, a: list) -> list:
    """Route O: the gradient (3 values) at the arguments a."""
    if fun == "gev":
        period, _loc, scale, shape = a
        ly = mp.log(-mp.log1p(-1 / period))
        u = -shape * ly
        return [mp.mpf(1), -ly * exprel_mp(u), scale * ly * ly * h_mp(u)]
    period, rate, _thr, scale, shape = a
    ll = mp.log(period * rate)
    u = shape * ll
    return [scale * mp.exp(u) / rate, ll * exprel_mp(u), scale * ll * ll * h_mp(u)]


def quad_terms(g: list, c: list[list[float]]) -> list:
    """Return the terms g_i c_ij g_j."""
    return [g[i] * mp.mpf(c[i][j]) * g[j] for i in range(3) for j in range(3)]


def value_mp(fun: str, comp: int, a: list, c: list[list[float]] | None) -> mpmath.mpf:
    """Route O value of one row."""
    g = grad_mp(fun, a)
    return g[comp] if c is None else mp.fsum(quad_terms(g, c))


def condition(fun: str, comp: int, a: list, c: list[list[float]] | None) -> mpmath.mpf:
    """Sum over the arguments x of |x d o / d x| (numeric arguments except loc and threshold)."""
    skip = {1} if fun == "gev" else {2}
    total = mp.mpf(0)
    for i, v in enumerate(a):
        if i in skip or v == 0:
            continue

        def f(t: mpmath.mpf, i: int = i) -> mpmath.mpf:
            b = list(a)
            b[i] = t
            return value_mp(fun, comp, b, c)

        total += abs(mp.mpf(v) * mp.diff(f, mp.mpf(v)))
    return total


def scale_of(fun: str, comp: int, a: list, c: list[list[float]] | None, o: mpmath.mpf) -> float:
    """|o| + the sum of the |terms| (variance) + the condition sum over the arguments."""
    s = abs(o) + condition(fun, comp, a, c)
    if c is not None:
        s += mp.fsum(abs(t) for t in quad_terms(grad_mp(fun, a), c))
    return float(s)


def mirror(fun: str, comp: int, a: list[float], c: list[list[float]] | None, t: type) -> float:
    """Return the Rust method run in the float type t (numpy), to choose k."""
    one, half, two = t(1), t(0.5), t(2)

    def exprel(v: object) -> object:
        return one if v == 0 else np.expm1(v) / v

    def h(u: object) -> object:
        if abs(u) < half:
            term = half
            total = half
            for k in range(1, 18):
                kf = t(k)
                term = term * u * (kf + one) / (kf * (kf + two))
                total = total + term
            return total
        return (u * np.exp(u) - np.expm1(u)) / (u * u)

    with np.errstate(all="ignore"):
        x = [t(v) for v in a]
        if fun == "gev":
            ly = np.log(-np.log1p(-one / x[0]))
            u = -x[3] * ly
            g = [one, -ly * exprel(u), x[2] * ly * ly * h(u)]
        else:
            ll = np.log(x[0] * x[1])
            u = x[4] * ll
            g = [x[3] * np.exp(u) / x[1], ll * exprel(u), x[3] * ll * ll * h(u)]
        if c is None:
            return float(g[comp])
        total = t(0)
        for i in range(3):
            for j in range(3):
                total = total + g[i] * t(c[i][j]) * g[j]
        return float(total)


def level_x(fun: str, a: np.ndarray) -> float:
    """Return the return level in float64 numpy (for route X)."""

    def exprel(v: float) -> float:
        return 1.0 if v == 0 else float(np.expm1(v) / v)

    if fun == "gev":
        period, loc, scale, shape = a
        ly = np.log(-np.log1p(-1.0 / period))
        return float(loc + scale * (-ly * exprel(-shape * ly)))
    period, rate, thr, scale, shape = a
    ll = np.log(period * rate)
    return float(thr + scale * ll * exprel(shape * ll))


def x_value(fun: str, comp: int, a: list[float], c: list[list[float]] | None) -> float:
    """Route X: the gradient by central differences, then g' c g."""
    # the gradient order is (loc, scale, shape) for GEV and (rate, scale, shape) for GPD
    v = np.array(a, dtype=np.float64)
    g = []
    for pos in (1, 2, 3) if fun == "gev" else (1, 3, 4):
        step = 1e-5 * max(abs(v[pos]), 1.0)
        up, dn = v.copy(), v.copy()
        up[pos] += step
        dn[pos] -= step
        g.append((level_x(fun, up) - level_x(fun, dn)) / (2 * step))
    if c is None:
        return float(g[comp])
    return float(sum(g[i] * c[i][j] * g[j] for i in range(3) for j in range(3)))


def cov_for(i: int) -> list[list[float]]:
    """Return a symmetric positive definite matrix L L' with a factor that depends on i."""
    f = [0.04, 0.01, 0.25, 1.0][i % 4]
    return [
        [f * sum(LOWER[r][k] * LOWER[s][k] for k in range(3)) for s in range(3)] for r in range(3)
    ]


def grid() -> list[tuple[str, int, list[float], list[list[float]] | None]]:
    """Return the value rows: 40 per function and kind."""
    rows = []
    for fun in ("gev", "gpd"):
        for kind in ("grad", "var"):
            n = 0
            for si, shape in enumerate(SHAPES):
                for pi, period in enumerate(PERIODS):
                    comp = n % 3
                    scale = [1.0, 2.5, 0.5][n % 3]
                    if fun == "gev":
                        a = [period, [0.0, 1.5, -2.0][n % 3], scale, shape]
                    else:
                        rate = RATES[(si + pi) % 4]
                        rate = rate if period * rate >= 1 else 1.0
                        a = [period, rate, [0.0, 1.5, -2.0][n % 3], scale, shape]
                    rows.append(
                        (
                            f"{fun}_return_level_{'gradient' if kind == 'grad' else 'variance'}",
                            comp if kind == "grad" else -1,
                            a,
                            None if kind == "grad" else cov_for(n),
                        )
                    )
                    n += 1
    return rows


def error_rows() -> list[tuple[str, int, list[float], list[list[float]] | None, str]]:
    """Return the error rows."""
    inf = float("inf")
    eye = cov_for(3)
    asym = [r[:] for r in eye]
    asym[0][1] += 0.5
    nan_cov = [r[:] for r in eye]
    nan_cov[2][2] = NAN
    neg = [[-1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]]
    out = []
    gev_ok = [10.0, 0.0, 1.0, 0.1]
    gpd_ok = [100.0, 0.05, 0.0, 1.0, 0.1]
    bad_gev = [
        (0, 1.0, "period"),
        (0, 0.5, "period"),
        (0, NAN, "period"),
        (0, inf, "period"),
        (1, NAN, "loc"),
        (2, 0.0, "scale"),
        (2, -1.0, "scale"),
        (3, NAN, "shape"),
        (3, inf, "shape"),
    ]
    bad_gpd = [
        (0, 0.0, "period"),
        (0, NAN, "period"),
        (1, 0.0, "rate"),
        (1, 1.5, "rate"),
        (1, NAN, "rate"),
        (2, NAN, "threshold"),
        (3, 0.0, "scale"),
        (3, NAN, "scale"),
        (4, NAN, "shape"),
        (4, inf, "shape"),
    ]
    for suffix in ("gradient", "variance"):
        c = None if suffix == "gradient" else eye
        for pos, v, name in bad_gev:
            a = list(gev_ok)
            a[pos] = v
            out.append(
                (f"gev_return_level_{suffix}", 0 if c is None else -1, a, c, f"InvalidInput:{name}")
            )
        for pos, v, name in bad_gpd:
            a = list(gpd_ok)
            a[pos] = v
            out.append(
                (f"gpd_return_level_{suffix}", 0 if c is None else -1, a, c, f"InvalidInput:{name}")
            )
        out.append(
            (
                f"gpd_return_level_{suffix}",
                0 if c is None else -1,
                [10.0, 0.05, 0.0, 1.0, 0.1],
                c,
                "NoValue",
            )
        )
    for fun, a in (("gev", gev_ok), ("gpd", gpd_ok)):
        out.extend(
            (f"{fun}_return_level_variance", -1, list(a), bad, "InvalidInput:cov")
            for bad in (asym, nan_cov)
        )
        out.append((f"{fun}_return_level_variance", -1, list(a), neg, "NoValue"))
    return out


def fmt(v: float) -> str:
    """Shortest round-trip text; '-' for an unused argument."""
    return repr(v)


def row_text(
    key: tuple[str, int, list[float], list[list[float]] | None],
    err: str,
    vals: tuple[object, float, int, float | None],
) -> str:
    """Return one line of the file; vals is (o, scale, k, x)."""
    name, comp, a, c = key
    o, scale, k, x = vals
    args = [fmt(v) for v in a] + ["-"] * (5 - len(a))
    cov = "-" if c is None else ",".join(fmt(c[i][j]) for i in range(3) for j in range(3))
    tail = ["-", "-", "-"] if err != "-" else [fmt(float(o)), mp.nstr(o, 30), fmt(scale)]
    return "\t".join(
        [
            name,
            str(comp) if comp >= 0 else "-",
            *args,
            cov,
            err,
            *tail,
            str(k),
            "-" if x is None else fmt(x),
        ]
    )


def make(typ: type, date: str) -> str:
    """Return the text of one file."""
    rnd = (lambda v: float(np.float32(v))) if typ is np.float32 else float
    eps = float(np.finfo(typ).eps)
    lines = []
    worst = 0.0
    for name, comp, a0, c0 in grid():
        fun = name[:3]
        a = [rnd(v) for v in a0]
        c = None if c0 is None else [[rnd(v) for v in r] for r in c0]
        am = [mp.mpf(v) for v in a]
        o = value_mp(fun, max(comp, 0), am, c)
        s = scale_of(fun, max(comp, 0), am, c, o)
        err = abs(mirror(fun, max(comp, 0), a, c, typ) - float(o)) / (eps * s)
        worst = max(worst, err)
        k = 16
        while k < 4 * err:
            k *= 2
        x = x_value(fun, max(comp, 0), a, c)
        lines.append(row_text((name, comp, a, c), "-", (o, s, k, x)))
    for name, comp, a0, c0, err in error_rows():
        a = [rnd(v) for v in a0]
        c = None if c0 is None else [[rnd(v) for v in r] for r in c0]
        lines.append(row_text((name, comp, a, c), err, (None, 0.0, 16, None)))
    kind = "f32" if typ is np.float32 else "f64"
    versions = f"python {platform.python_version()}; mpmath {mpmath.__version__}; "
    versions += f"numpy {np.__version__}; scipy {scipy.__version__}"
    head = [
        f"# generator: {GEN}; {versions}; date {date}",
        f"# file: {kind} values of the return-level gradients and variances; {len(lines)} rows",
        "# the inputs of an f32 file are rounded to f32; the oracle is computed at them",
        "# route O: mpmath at 60 digits; check |y - o| <= k * eps * scale",
        "# eps = 2^-52 (f64 file) or 2^-23 (f32 file)",
        "# scale = |o| + sum over the numeric arguments a (not loc, threshold) of |a d o / d a|",
        "# plus, for a variance, the sum of |g_i cov_ij g_j|",
        "# k: a float mirror of the method in the type of the file; k is the power of two",
        "# at least 4 times its error in units of eps * scale, and at least 16",
        f"# largest mirror error {worst:.3g} units",
        "# route X: numpy float64 central differences of the return level, step 1e-5 max(|a|, 1)",
        "# check |y - x| <= k * eps * scale + 1e-6 * scale; '-': none",
        "# comp: gradient component 0 .. 2 (loc or rate, scale, shape), '-' for a variance",
        "# a1 .. a5: GEV period loc scale shape; GPD period rate threshold scale shape",
        "# cov: the 9 entries of the matrix, row by row",
        "# error: '-' (a value), NoValue or InvalidInput:<name>",
        COLUMNS,
    ]
    return "\n".join([*head, *lines]) + "\n"


def main() -> None:
    """Write both files."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    date = p.parse_args().date
    out = ROOT / "tests" / "data"
    out.mkdir(parents=True, exist_ok=True)
    (out / "rl_delta.tsv").write_text(make(np.float64, date), encoding="utf-8")
    (out / "rl_delta_f32.tsv").write_text(make(np.float32, date), encoding="utf-8")


if __name__ == "__main__":
    main()
