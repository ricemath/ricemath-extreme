"""Generate independent return-period and normal-interval references at 60 digits."""

import argparse
import platform
import runpy
from pathlib import Path

import mpmath
import numpy as np
import scipy
from mpmath import mp
from scipy.stats import genextreme, genpareto

ROOT = Path(__file__).resolve().parents[2]
DELTA = runpy.run_path(str(Path(__file__).with_name("gen_rl_delta.py")))
mp.dps = 60
COV = [[0.01, 0.002, 0.0], [0.002, 0.02, 0.0], [0.0, 0.0, 0.001]]


def level(fun: str, a: list) -> mpmath.mpf:
    """High precision level from the distribution quantile definition."""
    if fun == "gev":
        p, loc, scale, shape = a
        ll = -mp.log(-mp.log1p(-1 / p))
    else:
        p, rate, loc, scale, shape = a
        ll = mp.log(p * rate)
    return loc + scale * (ll if shape == 0 else mp.expm1(shape * ll) / shape)


def oracle(fun: str, a: list, c: list, z: object, comp: int) -> mpmath.mpf:
    """Route O; interval variance uses the analytic high-precision gradient."""
    if z is None:
        if fun == "gev":
            x, loc, scale, shape = a
            ll = (x - loc) / scale
            ll = ll if shape == 0 else mp.log1p(shape * ll) / shape
            return -1 / mp.expm1(-mp.exp(-ll))
        x, rate, loc, scale, shape = a
        ll = (x - loc) / scale
        ll = ll if shape == 0 else mp.log1p(shape * ll) / shape
        return mp.exp(ll) / rate
    g = DELTA["grad_mp"](fun, a)
    var = mp.fsum(g[i] * c[i][j] * g[j] for i in range(3) for j in range(3))
    return level(fun, a) + (2 * comp - 1) * z * mp.sqrt(var)


def mirror(fun: str, a: list, c: list, interval: tuple, typ: type) -> float:
    """Numpy mirror in the file float type, used only to choose the bound."""
    z, comp = interval
    b = [typ(v) for v in a]
    one = typ(1)
    if z is None:
        loc, scale, shape = b[-3:]
        v = (b[0] - loc) / scale
        u = shape * v
        ll = v if u == 0 else v * (np.log1p(u) / u)
        return float(-one / np.expm1(-np.exp(-ll)) if fun == "gev" else np.exp(ll) / b[1])
    ll = -np.log(-np.log1p(-one / b[0])) if fun == "gev" else np.log(b[0] * b[1])
    u = b[-1] * ll
    mid = b[-3] + b[-2] * ll * (one if u == 0 else np.expm1(u) / u)
    var = DELTA["mirror"](fun, 0, a, c, typ)
    return float(mid + typ(2 * comp - 1) * typ(z) * np.sqrt(typ(var)))


def cross(fun: str, a: list, c: list, z: float | None, comp: int) -> float:
    """Route X: scipy survival functions or finite differences of scipy quantiles."""
    dist = genextreme if fun == "gev" else genpareto
    if z is None:
        sf = dist.sf(a[0], -a[-1] if fun == "gev" else a[-1], loc=a[-3], scale=a[-2])
        return float(1 / sf / (1 if fun == "gev" else a[1]))

    def quant(b: list) -> float:
        return float(
            dist.isf(
                1 / b[0] / (1 if fun == "gev" else b[1]),
                -b[-1] if fun == "gev" else b[-1],
                loc=b[-3],
                scale=b[-2],
            )
        )

    g = []
    for pos in (1, 2, 3) if fun == "gev" else (1, 3, 4):
        h = 1e-5 * max(1.0, abs(a[pos]))
        up, dn = list(a), list(a)
        up[pos] += h
        dn[pos] -= h
        g.append((quant(up) - quant(dn)) / (2 * h))
    return quant(a) + (2 * comp - 1) * z * float(np.sqrt(np.array(g) @ c @ g))


def errors(fun: str, base: list) -> list:
    """Invalid domains, covariance errors, and normal critical values."""
    rows = []
    for z in (None, 1.96):
        names = [
            "level" if z is None else "period",
            *(["rate"] if fun == "gpd" else []),
            "loc" if fun == "gev" else "threshold",
            "scale",
            "shape",
        ]
        for i, name in enumerate(names):
            a = [*base]
            a[i] = float("nan")
            rows.append((fun, a, None if z is None else COV, z, 0, "InvalidInput:" + name))
        if z is not None:
            rows.extend(
                (fun, base, COV, bad, 0, "InvalidInput:z")
                for bad in [0.0, -1.0, float("nan"), float("inf")]
            )
    for z in (None, 1.96):
        for pos, bad, name in [(-2, 0.0, "scale"), (0, 0.0, "level" if z is None else "period")]:
            if z is None and pos == 0:
                continue
            a = [*base]
            a[pos] = bad
            rows.append((fun, a, None if z is None else COV, z, 0, "InvalidInput:" + name))
        if fun == "gpd":
            for rate in (0.0, 1.5):
                a = [*base]
                a[1] = rate
                rows.append((fun, a, None if z is None else COV, z, 0, "InvalidInput:rate"))
    for bad, error in [
        ([[1.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], "InvalidInput:cov"),
        ([[float("nan")] * 3] * 3, "InvalidInput:cov"),
        ([[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]], "NoValue"),
    ]:
        rows.append((fun, base, bad, 1.96, 0, error))
    return rows


def grid() -> list:
    """Thirty value components per function, plus support and input errors."""
    rows = []
    for fun in ("gev", "gpd"):
        base = [10.0, 1.0, 2.0, 0.0] if fun == "gev" else [10.0, 1.0, 1.0, 2.0, 0.0]
        for shape in [-0.5, -1e-12, 0.0, 0.1, 1.0]:
            for p in [1.5, 2.0, 10.0, 100.0, 1e4, 1e8]:
                a = [*base]
                a[0], a[-1] = p, shape
                if fun == "gpd" and p >= 10:
                    a[1] = 0.25
                b = [*a]
                b[0] = float(level(fun, list(map(mp.mpf, a))))
                rows.append((fun, b, None, None, 0, "-"))
            for p in [1.5, 100.0, 1e8]:
                a = [*base]
                a[0], a[-1] = p, shape
                if fun == "gpd" and p >= 10:
                    a[1] = 0.25
                rows.extend((fun, a, COV, [1.96, 2.576][comp], comp, "-") for comp in (0, 1))
        rows.extend(errors(fun, base))
        a = [*base]
        a[0], a[-1] = 5.0, -0.5
        rows.append((fun, a, None, None, 0, "NoValue"))
    rows.append(("gpd", [-1.0, 1.0, 0.0, 1.0, 0.0], None, None, 0, "InvalidInput:level"))
    return rows


def make(typ: type, date: str) -> str:
    """Round inputs first, derive C9 scales and mirror bounds, then serialize."""
    lines = [
        f"# generator: tools/oracle/gen_return_period.py 1.0; date {date}; precision 60d",
        (
            f"# Python {platform.python_version()}; mpmath {mpmath.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}; type {typ.__name__}"
        ),
        "# O: mpmath; X: scipy sf/isf, GEV c=-shape, GPD c=shape; fixed GPD threshold",
        "# bound: |y-o| <= k eps scale; scale = |o| + sum |a do/da| + sum |cov do/dcov|",
        "# k: power of two >= 16 and >= 4 mirror error / (eps scale); eps is type epsilon",
        "# X: |y-x| <= k eps scale + 1e-6 scale; f32 inputs rounded before oracle",
        "function\tcomp\ta1\ta2\ta3\ta4\ta5\tz\tcov\terror\to\to_dec\tscale\tk\tx",
    ]
    for fun, a0, c0, z0, comp, error in grid():
        a = [float(typ(v)) for v in a0]
        c = None if c0 is None else [[float(typ(v)) for v in r] for r in c0]
        z = None if z0 is None else float(typ(z0))
        tail = ["-", "-", "-", "16", "-"]
        if error == "-":
            am = list(map(mp.mpf, a))
            o = oracle(fun, am, c, z, comp)
            s = abs(o)
            for i, v in enumerate(am):
                derivative = mp.diff(
                    lambda *b, fun=fun, c=c, z=z, comp=comp: oracle(fun, list(b), c, z, comp),
                    tuple(am),
                    tuple(int(j == i) for j in range(len(am))),
                )
                s += abs(v * derivative)
            if z is not None:
                width = abs(o - level(fun, am))
                g = DELTA["grad_mp"](fun, am)
                terms = [g[i] * c[i][j] * g[j] for i in range(3) for j in range(3)]
                s += width * (1 + mp.fsum(map(abs, terms)) / (2 * mp.fsum(terms)))
            s = float(s) or 1.0
            err = abs(mirror(fun, a, c, (z, comp), typ) - float(o)) / (float(np.finfo(typ).eps) * s)
            k = 16
            while k < 4 * err:
                k *= 2
            tail = [
                repr(float(o)),
                mp.nstr(o, 30),
                repr(s),
                str(k),
                repr(cross(fun, a, c, z, comp)),
            ]
        name = fun + ("_return_period" if z is None else "_return_level_interval")
        fields = [
            name,
            str(comp),
            *map(repr, a),
            *(["-"] * (5 - len(a))),
            "-" if z is None else repr(z),
            "-" if c is None else ",".join(repr(v) for r in c for v in r),
            error,
            *tail,
        ]
        lines.append("\t".join(fields))
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for dtype, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        (ROOT / "tests" / "data" / f"return_period{suffix}.tsv").write_text(
            make(dtype, args.date), encoding="utf-8"
        )
