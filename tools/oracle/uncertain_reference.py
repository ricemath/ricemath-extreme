"""Reference partial derivatives of the GEV and GPD functions at 60 digits (mpmath).

Writes tests/data/uncertain_reference.tsv. The formulas are the textbook ones of spec/gev.yaml,
spec/gpd.yaml and spec/moments.yaml; the derivatives are taken by mpmath numerical
differentiation at 60 digits (step 1e-20), independent of the Rust code.
Usage: python3 -I tools/oracle/uncertain_reference.py > tests/data/uncertain_reference.tsv
"""
from collections.abc import Callable
from typing import Any

from mpmath import diff, exp, gamma, log, mp, mpf

Num = Any
mp.dps = 60


def gev_t(x: Num, loc: Num, sc: Num, xi: Num) -> Num:
    """Return the GEV survival exponent."""
    return (1 + xi * (x - loc) / sc) ** (-1 / xi)


def gev_lnf(x: Num, loc: Num, sc: Num, xi: Num) -> Num:
    """Return the GEV log density."""
    z = (x - loc) / sc
    return -log(sc) - (1 + xi) * log(1 + xi * z) / xi - gev_t(x, loc, sc, xi)


def gpd_lnf(x: Num, loc: Num, sc: Num, xi: Num) -> Num:
    """Return the GPD log density."""
    z = (x - loc) / sc
    return -log(sc) - (1 + xi) * log(1 + xi * z) / xi


F = {
    "gev_pdf": lambda x, m, s, k: exp(gev_lnf(x, m, s, k)),
    "gev_ln_pdf": gev_lnf,
    "gev_cdf": lambda x, m, s, k: exp(-gev_t(x, m, s, k)),
    "gev_sf": lambda x, m, s, k: 1 - exp(-gev_t(x, m, s, k)),
    "gev_quantile": lambda p, m, s, k: m + s * ((-log(p)) ** (-k) - 1) / k,
    "gpd_pdf": lambda x, m, s, k: exp(gpd_lnf(x, m, s, k)),
    "gpd_ln_pdf": gpd_lnf,
    "gpd_cdf": lambda x, m, s, k: 1 - (1 + k * (x - m) / s) ** (-1 / k),
    "gpd_sf": lambda x, m, s, k: (1 + k * (x - m) / s) ** (-1 / k),
    "gpd_quantile": lambda p, m, s, k: m + s * ((1 - p) ** (-k) - 1) / k,
    "gev_mean": lambda m, s, k: m + s * (gamma(1 - k) - 1) / k,
    "gev_variance": lambda _m, s, k: s * s * (gamma(1 - 2 * k) - gamma(1 - k) ** 2) / (k * k),
    "gpd_mean": lambda m, s, k: m + s / (1 - k),
}

def a_n(k: Num, n: int) -> Num:
    """Return (n^k - 1) / k."""
    return (mpf(n) ** k - 1) / k


P2 = {
    "gpd_variance": lambda _m, s, k: s * s / ((1 - k) ** 2 * (1 - 2 * k)),
    "gev_l_kurtosis": lambda k: (5 * a_n(k, 4) - 10 * a_n(k, 3) + 6 * a_n(k, 2)) / a_n(k, 2),
    "gpd_l_kurtosis": lambda k: (1 + k) * (2 + k) / ((3 - k) * (4 - k)),
    "gev_l1": lambda m, s, k: m + s * (gamma(1 - k) - 1) / k,
    "gev_l2": lambda _m, s, k: s * gamma(1 - k) * a_n(k, 2),
    "gev_l3": lambda _m, _s, k: 2 * a_n(k, 3) / a_n(k, 2) - 3,
    "gpd_l1": lambda m, s, k: m + s / (1 - k),
    "gpd_l2": lambda _m, s, k: s / ((1 - k) * (2 - k)),
    "gpd_l3": lambda _m, _s, k: (1 + k) / (3 - k),
    "gev_return_level": lambda p, m, s, k: m + s * ((-log(1 - 1 / p)) ** (-k) - 1) / k,
    "gpd_return_level": lambda p, r, u, s, k: u + s * ((p * r) ** k - 1) / k,
    "gev_return_level_gradient_0": lambda _p, _m, _s, _k: mpf(1),
    "gev_return_level_gradient_1": lambda p, _m, _s, k: ((-log(1 - 1 / p)) ** (-k) - 1) / k,
    "gev_return_level_gradient_2": lambda p, _m, s, k: s * diff(
        lambda kk: ((-log(1 - 1 / p)) ** (-kk) - 1) / kk, k, h=mpf("1e-25")),
    "gpd_return_level_gradient_0": lambda p, r, _u, s, k: s * (p * r) ** k / r,
    "gpd_return_level_gradient_1": lambda p, r, _u, _s, k: ((p * r) ** k - 1) / k,
    "gpd_return_level_gradient_2": lambda p, r, _u, s, k: s * diff(
        lambda kk: ((p * r) ** kk - 1) / kk, k, h=mpf("1e-25")),
    "gev_return_period": lambda x, m, s, k: 1 / (1 - exp(-gev_t(x, m, s, k))),
    "gpd_return_period": lambda x, r, u, s, k: (1 + k * (x - u) / s) ** (1 / k) / r,
    "gpd_mean_excess": lambda x, u, s, k: (s + k * (x - u)) / (1 - k),
}


def inside(x: str, k: str) -> bool:
    """Return whether the point x is inside the support for the shape k."""
    return 1 + mpf(k) * (mpf(x) - mpf("0.5")) / mpf("1.5") > mpf("0.2")


def p2_rows(name: str) -> list[tuple]:
    """Return the input points of a part 2 function."""
    ks = [mpf(k) for k in MOM_XI]
    xs = ("0.9", "2.5", "4.0")
    if name.endswith("_l_kurtosis"):
        return [(k,) for k in ks]
    if name == "gpd_variance" or name.startswith(("gev_l", "gpd_l")):
        return [(mpf("0.5"), mpf("1.5"), k) for k in ks if name.startswith("gev") or k < 1]
    if name.startswith("gev_return_level"):
        return [(mpf(p), mpf("0.5"), mpf("1.5"), mpf(k)) for p in ("2.5", "50", "1000") for k in XI]
    if name.startswith("gpd_return_level"):
        return [(mpf(p), mpf(r), mpf("0.5"), mpf("1.5"), mpf(k))
                for p in ("20", "300") for r in ("0.3", "0.9") for k in XI]
    if name == "gpd_return_period":
        return [(mpf(x), mpf(r), mpf("0.5"), mpf("1.5"), mpf(k))
                for x in xs for r in ("0.3", "0.9") for k in XI if inside(x, k)]
    return [(mpf(x), mpf("0.5"), mpf("1.5"), mpf(k)) for x in xs for k in XI if inside(x, k)]


XI = ["-0.7", "-0.3", "-0.01", "0.001", "0.1", "0.3"]
DIST = [("1.2", "0.5", "1.5"), ("0.4", "-1.0", "2.0"), ("2.5", "0.3", "0.8")]
QP = ["0.2", "0.9", "0.99"]
MOM_XI = ["-0.7", "-0.3", "-0.01", "0.001", "0.1", "0.3", "0.45"]


def grad(f: Callable[..., Num], args: tuple) -> list[Num]:
    """Return the partial derivatives of f at args."""
    out = []
    for i in range(len(args)):
        def g(t: Num, i: int = i) -> Num:
            a = list(args)
            a[i] = t
            return f(*a)
        out.append(diff(g, args[i], h=mpf("1e-20")))
    return out


def p1_rows(name: str) -> list[tuple]:
    """Return the input points of a part 1 function."""
    rows: list[tuple] = []
    if name.endswith("quantile"):
        rows = [(mpf(p), mpf("0.5"), mpf("1.5"), mpf(k)) for p in QP for k in XI]
    elif name.endswith(("mean", "variance")):
        ks = [k for k in MOM_XI if name != "gpd_mean" or mpf(k) < 1]
        rows = [(mpf("0.5"), mpf("1.5"), mpf(k)) for k in ks]
    else:
        for k in XI:
            for xs, ms, ss in DIST:
                x, m, s, kk = mpf(xs), mpf(ms), mpf(ss), mpf(k)
                if name.startswith("gpd") and x < m:
                    x = m + mpf("0.7")
                w = 1 + kk * (x - m) / s
                if w <= mpf("0.05"):
                    continue
                rows.append((x, m, s, kk))
    return rows


def main() -> None:
    """Print the reference table."""
    print(f"# fn\tinputs...\tgradient... (mpmath, {mp.dps} digits, see uncertain_reference.py)")
    for name, f in F.items():
        rows = p1_rows(name)
        for r in rows:
            g = grad(f, r)
            print(name + "\t" + "\t".join(str(mp.nstr(v, 20)) for v in list(r) + g))
    for name, f in P2.items():
        for r in p2_rows(name):
            g = grad(f, r)
            print(name + "\t" + "\t".join(str(mp.nstr(v, 20)) for v in list(r) + g))


main()
