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

XI = ["-0.7", "-0.3", "-0.01", "0.001", "0.1", "0.3"]
DIST = [("1.2", "0.5", "1.5"), ("0.4", "-1.0", "2.0"), ("2.5", "0.3", "0.8")]
QP = ["0.2", "0.9", "0.99"]
MOM_XI = ["-0.7", "-0.3", "-0.01", "0.001", "0.1", "0.3", "0.45"]


def grad(f: Callable[..., mpf], args: tuple) -> list[Num]:
    """Return the partial derivatives of f at args."""
    out = []
    for i in range(len(args)):
        def g(t: Num, i: int = i) -> Num:
            a = list(args)
            a[i] = t
            return f(*a)
        out.append(diff(g, args[i], h=mpf("1e-20")))
    return out


def main() -> None:
    """Print the reference table."""
    print(f"# fn\tinputs...\tgradient... (mpmath, {mp.dps} digits, see uncertain_reference.py)")
    for name, f in F.items():
        rows = []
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
        for r in rows:
            g = grad(f, r)
            print(name + "\t" + "\t".join(str(mp.nstr(v, 20)) for v in list(r) + g))


main()
