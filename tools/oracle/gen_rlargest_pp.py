"""Generate r-largest and point process log-likelihood references; no crate code is called."""

import argparse
import platform
from dataclasses import dataclass
from pathlib import Path

import mpmath as mp  # type: ignore[import-not-found]
import numpy as np
import scipy  # type: ignore[import-not-found]
from scipy.stats import genextreme  # type: ignore[import-not-found]

ROOT = Path(__file__).resolve().parents[2]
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
    out: list[Case] = []

    def rnd(values: list[float] | np.ndarray) -> list:
        return np.array(values, dtype=dtype).tolist()

    for xi in SHAPES:
        for r in (1, 2, 5):
            for scale in (0.8, 2.5):
                loc, sc, sh, _ = rnd([0.3, scale, xi, 0])
                xs: list = []
                for _ in range(4):
                    xs += sorted(rnd(draw(rng, r, loc, sc, sh)), reverse=True)
                out.append(Case("gev_r_largest_log_likelihood", xs, r, NAN, [loc, sc, sh]))
    for xi in SHAPES:
        for blocks in (1.0, 7.5):
            for scale in (0.8, 2.5):
                loc, sc, sh, thr = rnd([0.3, scale, xi, 0.3 + 0.5 * scale])
                xs = [v for v in rnd(draw(rng, 60, loc, sc, sh)) if v > thr][:12]
                out.append(Case("point_process_log_likelihood", xs, thr, blocks, [loc, sc, sh]))
    return out + error_cases()


def error_cases() -> list[Case]:
    """Build invalid-input and support-boundary cases without sampling."""
    out: list[Case] = []
    rl, pp = "gev_r_largest_log_likelihood", "point_process_log_likelihood"
    ok = [0.0, 1.0, 0.0]
    for xs, r, p, err in (
        ([1.0, 0.0], 0, ok, "InvalidInput:r"),
        ([1.0, 0.0, 2.0], 2, ok, "InvalidInput:r"),
        ([], 1, ok, "InvalidInput:r"),
        ([0.0, 1.0], 2, ok, "InvalidInput:data"),
        ([1.0, NAN], 2, ok, "InvalidInput:data"),
        ([1.0], 1, [0.0, 0.0, 0.0], "InvalidInput:scale"),
        ([1.0], 1, [0.0, 1.0, NAN], "InvalidInput:shape"),
        ([1.0], 1, [float("inf"), 1.0, 0.0], "InvalidInput:loc"),
        ([1.0], 1, [0.0, 1.0, -1.0], "NoValue"),
    ):
        out.append(Case(rl, xs, r, NAN, p, err))
    for xs, thr, b, p, err in (
        ([1.0, 0.0], 0.5, 1.0, ok, "InvalidInput:data"),
        ([0.5], 0.5, 1.0, ok, "InvalidInput:data"),
        ([NAN], 0.5, 1.0, ok, "InvalidInput:data"),
        ([1.0], NAN, 1.0, ok, "InvalidInput:threshold"),
        ([1.0], 0.5, 0.0, ok, "InvalidInput:blocks"),
        ([1.0], 0.5, float("inf"), ok, "InvalidInput:blocks"),
        ([1.0], 0.5, 1.0, [0.0, 0.0, 0.0], "InvalidInput:scale"),
        ([1.0], 0.5, 1.0, [0.0, 1.0, NAN], "InvalidInput:shape"),
        ([3.0], 0.5, 1.0, [0.0, 1.0, -1.0], "NoValue"),
        ([3.0], 2.0, 1.0, [0.0, 1.0, -1.0], "NoValue"),
    ):
        out.append(Case(pp, xs, thr, b, p, err))
    return out


def terms(case: Case, dtype: type | None = None) -> list:
    """Terms of the log-likelihood: mpmath (route O) when dtype is None, else a float mirror."""
    m, conv = (mp, mp.mpf) if dtype is None else (np, dtype)
    loc, scale, xi = (conv(v) for v in case.params)
    xs = [case.a1 if case.function.startswith("point") else case.data[0], *case.data]
    zs = [(conv(x) - loc) / scale for x in xs]
    assert all(1 + xi * z > 0 for z in zs), "support"
    ls = [z if xi == 0 else m.log1p(xi * z) / xi for z in zs]
    ts = [-m.log(scale) - (conv(1) + xi) * big_l for big_l in ls]
    if case.function.startswith("gev"):
        r = int(case.a1)
        out: list = []
        for i in range(1, len(ls), r):
            out += [*ts[1:][i - 1 : i - 1 + r], -m.exp(-ls[i + r - 1])]
        return out
    return [-conv(case.a2) * m.exp(-ls[0]), *ts[1:]]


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
                parts = terms(case)
                o, scale = mp.fsum(parts), mp.fsum(abs(t) for t in parts)
                mirrored = dtype(0)
                for t in terms(case, dtype):
                    mirrored = mirrored + t
                err = 4 * abs(mp.mpf(float(mirrored)) - o) / (eps * scale)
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
    with mp.workdps(60):
        for dtype in (np.float64, np.float32):
            generate(args.date, dtype)


if __name__ == "__main__":
    main()
