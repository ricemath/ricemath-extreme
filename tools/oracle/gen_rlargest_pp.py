"""Generate r-largest and point process log-likelihood references; no crate code is called."""

import argparse
import platform
from dataclasses import dataclass
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy.stats import genextreme

ROOT = Path(__file__).resolve().parents[2]
mp.mp.dps = 60
SHAPES = (-0.5, -1e-12, 0.0, 0.1, 0.5)
NAN = float("nan")


@dataclass
class Case:
    """One function call: a1 is r or the threshold, a2 is the block count or nothing."""

    function: str
    data: list
    a1: float
    a2: float
    params: list
    error: str = "-"


def draw(rng: np.random.Generator, n: int, loc: float, scale: float, xi: float) -> np.ndarray:
    """Sample a GEV by inversion from numpy uniforms (the oracle never sees the crate)."""
    g = -np.log(rng.uniform(0.01, 0.99, n))
    return loc + scale * (np.expm1(-xi * np.log(g)) / xi if xi else -np.log(g))


def cases(dtype: type) -> list[Case]:
    """Build the valid grid and the error rows, with every value rounded to dtype first."""
    rng = np.random.Generator(np.random.PCG64(20261201))
    out, f = [], (lambda v: float(dtype(v)))
    for xi in SHAPES:
        for r in (1, 2, 5):
            for scale in (0.8, 2.5):
                loc = f(0.3)
                xs = []
                for _ in range(4):
                    xs += sorted((f(v) for v in draw(rng, r, loc, scale, xi)), reverse=True)
                out.append(Case("gev_r_largest_log_likelihood", xs, r, NAN, [loc, f(scale), f(xi)]))
    for xi in SHAPES:
        for blocks in (1.0, 7.5):
            for scale in (0.8, 2.5):
                loc, thr = f(0.3), f(0.3 + 0.5 * scale)
                pool = [f(v) for v in draw(rng, 60, loc, scale, xi)]
                xs = [v for v in pool if v > thr][:12]
                out.append(Case("point_process_log_likelihood", xs, thr, blocks,
                                [loc, f(scale), f(xi)]))
    rl, pp = "gev_r_largest_log_likelihood", "point_process_log_likelihood"
    ok, one = [0.0, 1.0, 0.0], [2.0, 1.0]
    for xs, r, p, err in [
        ([1.0, 0.0], 0, ok, "InvalidInput:r"),
        ([1.0, 0.0, 2.0], 2, ok, "InvalidInput:r"),
        ([], 1, ok, "InvalidInput:r"),
        ([0.0, 1.0], 2, ok, "InvalidInput:data"),
        ([1.0, NAN], 2, ok, "InvalidInput:data"),
        ([1.0], 1, [0.0, 0.0, 0.0], "InvalidInput:scale"),
        ([1.0], 1, [0.0, 1.0, NAN], "InvalidInput:shape"),
        ([1.0], 1, [float("inf"), 1.0, 0.0], "InvalidInput:loc"),
        ([1.0], 1, [0.0, 1.0, -1.0], "NoValue"),
    ]:
        out.append(Case(rl, xs, r, NAN, p, err))
    for xs, thr, b, p, err in [
        ([1.0, 0.0], 0.5, 1.0, ok, "InvalidInput:data"),
        ([0.5], 0.5, 1.0, ok, "InvalidInput:data"),
        ([NAN], 0.5, 1.0, ok, "InvalidInput:data"),
        ([1.0], NAN, 1.0, ok, "InvalidInput:threshold"),
        ([1.0], 0.5, 0.0, ok, "InvalidInput:blocks"),
        ([1.0], 0.5, float("inf"), ok, "InvalidInput:blocks"),
        ([1.0], 0.5, 1.0, [0.0, 0.0, 0.0], "InvalidInput:scale"),
        ([1.0], 0.5, 1.0, [0.0, 1.0, NAN], "InvalidInput:shape"),
        ([3.0], 0.5, 1.0, [0.0, 1.0, -1.0], "NoValue"),
        ([3.0], one[0], 1.0, [0.0, 1.0, -1.0], "NoValue"),
    ]:
        out.append(Case(pp, xs, thr, b, p, err))
    return out


def terms(case: Case) -> tuple[list, mp.mpf]:
    """Route O: the exact terms of the log-likelihood at 60 digits, with their sum of magnitudes."""
    loc, scale, xi = (mp.mpf(float(v)) for v in case.params)

    def big_l(x: float) -> mp.mpf:
        z = (mp.mpf(float(x)) - loc) / scale
        assert 1 + xi * z > 0, "support"
        return mp.log1p(xi * z) / xi if xi else z

    def base(x: float) -> mp.mpf:
        return -mp.log(scale) - (1 + xi) * big_l(x)

    out = []
    if case.function.startswith("gev"):
        r = int(case.a1)
        for i in range(0, len(case.data), r):
            block = case.data[i : i + r]
            out += [base(x) for x in block] + [-mp.exp(-big_l(block[-1]))]
    else:
        out = [-mp.mpf(case.a2) * mp.exp(-big_l(case.a1))] + [base(x) for x in case.data]
    return out, mp.fsum(abs(t) for t in out)


def mirror(case: Case, dtype: type) -> float:
    """Float mirror in dtype, used only to select k, never as the validation oracle."""
    loc, scale, xi = map(dtype, case.params)

    def big_l(x: float) -> object:
        z = (dtype(x) - loc) / scale
        u = xi * z
        return z * (np.log1p(u) / u if u else dtype(1))

    def base(x: float) -> object:
        return -np.log(scale) - (dtype(1) + xi) * big_l(x)

    total = dtype(0)
    if case.function.startswith("gev"):
        r = int(case.a1)
        for i in range(0, len(case.data), r):
            block = case.data[i : i + r]
            t = dtype(0)
            for x in block:
                t = t + base(x)
            total = total + (t - np.exp(-big_l(block[-1])))
    else:
        total = -dtype(case.a2) * np.exp(-big_l(case.a1))
        for x in case.data:
            total = total + base(x)
    return float(total)


def external(case: Case) -> float:
    """Route X: scipy genextreme logpdf and logcdf in float64 (c = -xi)."""
    loc, scale, xi = case.params
    d = np.array(case.data, dtype=np.float64)
    pdf = genextreme.logpdf(d, -xi, loc=loc, scale=scale)
    cdf = genextreme.logcdf(d, -xi, loc=loc, scale=scale)
    if case.function.startswith("gev"):
        r = int(case.a1)
        return float(sum(
            np.sum(pdf[i : i + r] - cdf[i : i + r]) + cdf[i + r - 1]
            for i in range(0, len(d), r)
        ))
    cu = genextreme.logcdf(case.a1, -xi, loc=loc, scale=scale)
    return float(case.a2 * cu + np.sum(pdf - cdf))


def generate(date: str, dtype: type) -> None:
    """Write one fixture file for dtype."""
    suffix = "_f32" if dtype == np.float32 else ""
    path = ROOT / f"tests/data/rlargest_pp{suffix}.tsv"
    eps = float(np.finfo(dtype).eps)
    header = (
        "# generator: tools/oracle/gen_rlargest_pp.py 1.0; "
        f"python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {date}\n"
        "# route O: mpmath 60 digits; a1 is r (r-largest) or the threshold (point process); "
        "a2 is the block count; data is comma separated.\n"
        "# |y-o| <= k eps scale; scale=sum of the magnitudes of the terms; "
        "k=power of two >= max(256, 4*float-mirror error/(eps*scale)).\n"
        "# X: scipy genextreme logpdf and logcdf (c=-xi) in float64; "
        "|y-x| <= k eps scale + 1e-9 scale.\n"
    )
    cols = "function\tdata\ta1\ta2\tloc\tscale\tshape\terror\to\tbound_scale\tk\tx\n"
    with path.open("w", encoding="utf-8") as stream:
        stream.write(header + cols)
        for case in cases(dtype):
            fields = [case.function, ",".join(repr(v) for v in case.data),
                      repr(case.a1), repr(case.a2), *map(repr, case.params), case.error]
            if case.error == "-":
                parts, scale = terms(case)
                o = mp.fsum(parts)
                err = 4 * abs(mp.mpf(mirror(case, dtype)) - o) / (eps * scale)
                k = 2 ** max(8, int(mp.ceil(mp.log(max(1, err), 2))))
                fields += [str(float(o)), str(float(scale)), str(k), str(external(case))]
            else:
                fields += ["-"] * 4
            stream.write("\t".join(fields) + "\n")


def main() -> None:
    """Generate reproducible fixtures at the supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for dtype in (np.float64, np.float32):
        generate(args.date, dtype)


if __name__ == "__main__":
    main()
