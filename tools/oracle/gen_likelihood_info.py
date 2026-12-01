"""Generate independent likelihood derivative references; no crate code is called."""

import argparse
import csv
import platform
from dataclasses import dataclass
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy

ROOT = Path(__file__).resolve().parents[2]
mp.mp.dps = 60


@dataclass
class Case:
    """One sample and parameter point, or an input/support error."""

    family: str
    sample: str
    params: list[float]
    error: str = "-"


def read_rows(path: Path) -> list[dict]:
    """Read the repository's tabular oracle inputs without changing them."""
    with path.open(encoding="utf-8") as stream:
        return list(csv.DictReader((s for s in stream if not s.startswith("#")), delimiter="\t"))


def cases(samples: dict, dtype: type) -> list[Case]:
    """Use all distribution samples, fitted points and six moved shape points."""
    fits = {}
    for row in read_rows(ROOT / "tests/fixtures/values.tsv"):
        if row["function"] in {"gev_fit_mle", "gpd_fit_mle"} and row["error"] == "-":
            name, field = row["variant"].split("/")
            fits.setdefault(name, {})[field] = float(row["o"])
    out = []
    for name, data in samples.items():
        if not name.startswith(("gev_", "gpd_")):
            continue
        family = name[:3]
        fit = fits.get(name)
        loc = fit["loc"] if fit else min(data)
        scale = max(abs(x - loc) for x in data)
        if fit:
            out.append(Case(family, name, [fit[k] for k in ("loc", "scale", "shape")]))
        out.extend(
            Case(family, name, [loc, scale, shape]) for shape in [-0.4, -0.2, 0.0, 1e-12, 0.2, 0.4]
        )
    for family in ("gev", "gpd"):
        out.extend(
            Case(family, "unit", [0.0, 1.0, xi])
            for xi in (-0.500001, -0.5, -0.499999, 0.499999, 0.5, 0.500001)
        )
        out.extend(
            [
                Case(family, "empty", [float("nan"), 0.0, float("nan")], "InvalidInput:data"),
                Case(family, "nonfinite", [0.0, 1.0, 0.0], "InvalidInput:data"),
                Case(
                    family,
                    "unit",
                    [float("inf"), 0.0, float("nan")],
                    "InvalidInput:" + ("loc" if family == "gev" else "threshold"),
                ),
                Case(family, "unit", [0.0, 0.0, float("nan")], "InvalidInput:scale"),
                Case(family, "unit", [0.0, 1.0, float("nan")], "InvalidInput:shape"),
                Case(family, "unit", [0.0, 1.0, -1.0], "NoValue"),
                Case(family, "unit", [0.0, 1.0, -2.0], "NoValue"),
                Case(family, "unit", [0.0, float(np.finfo(dtype).tiny), 0.0], "NoValue"),
            ]
        )
    out.append(Case("gpd", "unit", [2.0, 1.0, 0.0], "NoValue"))
    return out


def log_density(family: str, x: mp.mpf, fixed: mp.mpf, *p: mp.mpf) -> mp.mpf:
    """Define a single log density for arbitrary precision numerical differentiation."""
    loc, scale, xi = p if family == "gev" else (fixed, *p)
    z = (x - loc) / scale
    big_l = mp.log1p(xi * z) / xi if xi else z
    return -mp.log(scale) - (1 + xi) * big_l - (mp.exp(-big_l) if family == "gev" else 0)


def oracle(case: Case, data: list) -> tuple[list, list]:
    """Route O: differentiate each log density independently at 60 decimal digits."""
    params = [mp.mpf(float(p)) for p in case.params]
    point = params if case.family == "gev" else params[1:]
    n = len(point)
    orders = [tuple(int(i == j) for j in range(n)) for i in range(n)]
    orders += [
        tuple(int(i == k) + int(j == k) for k in range(n)) for i in range(n) for j in range(n)
    ]
    terms = [[] for _ in orders]
    for x in data:
        for column, order in zip(terms, orders, strict=True):

            def density(*p: mp.mpf, observation: float = x) -> mp.mpf:
                return log_density(case.family, mp.mpf(float(observation)), params[0], *p)

            sign = -1 if sum(order) == 2 else 1
            column.append(sign * mp.diff(density, point, order))
    return [mp.fsum(t) for t in terms], [mp.fsum(abs(v) for v in t) for t in terms]


def mirror(case: Case, data: list, dtype: type) -> list:
    """Float mirror used only to select k, never as the validation oracle."""
    loc, scale, xi = map(dtype, case.params)
    q = dtype(1) / scale
    g, h = np.zeros(3, dtype=dtype), np.zeros((3, 3), dtype=dtype)
    for x in data:
        z = (dtype(x) - loc) / scale
        u = xi * z
        inv = dtype(1) / (dtype(1) + u)
        r = np.log1p(u) / u if u else dtype(1)
        if abs(u) < dtype(0.5):
            rp = rpp = dtype(0)
            for n in range(80, 0, -1):
                k, sign = dtype(n), dtype(1 if n % 2 == 0 else -1)
                rp = rp * u + sign * k / (k + dtype(1))
                if n >= 2:
                    rpp = rpp * u + sign * k * (k - dtype(1)) / (k + dtype(1))
        else:
            rp = (inv - r) / u
            rpp = (-inv * inv - dtype(2) * rp) / u
        big_l = z * r
        e = np.exp(-big_l) if case.family == "gev" else dtype(0)
        a = e - dtype(1) - xi
        dl = np.array([-q * inv, -z * q * inv, z * z * rp], dtype=dtype)
        ms, mx, sx = q * q * inv * inv, q * z * inv * inv, q * z * z * inv * inv
        ddl = np.array(
            [
                [-xi * ms, ms, mx],
                [ms, q * q * z * (dtype(2) + u) * inv * inv, sx],
                [mx, sx, z * z * z * rpp],
            ],
            dtype=dtype,
        )
        g += a * dl - np.array([0, q, big_l], dtype=dtype)
        cross = np.zeros((3, 3), dtype=dtype)
        cross[2, :] += dl
        cross[:, 2] += dl
        correction = np.zeros((3, 3), dtype=dtype)
        correction[1, 1] = q * q
        h -= a * ddl - e * (dl[:, None] * dl[None, :]) - cross + correction
    if case.family == "gpd":
        g, h = g[1:], h[1:, 1:]
    return [*g, *h.flat]


def central(case: Case, data: list) -> list:
    """Route X: numpy central differences of summed log densities in float64."""
    p = np.array(case.params if case.family == "gev" else case.params[1:])
    steps = np.full(len(p), 1e-4)
    steps[-2] *= p[-2]
    if case.family == "gev":
        steps[0] *= p[1]

    def value(theta: np.ndarray) -> float:
        loc, scale, xi = theta if case.family == "gev" else (case.params[0], *theta)
        z = (np.array(data, dtype=np.float64) - loc) / scale
        big_l = np.log1p(xi * z) / xi if xi else z
        return float(
            np.sum(
                -np.log(scale) - (1 + xi) * big_l - (np.exp(-big_l) if case.family == "gev" else 0)
            )
        )

    basis = np.diag(steps)
    score = [
        (value(p + d) - value(p - d)) / (2 * step) for d, step in zip(basis, steps, strict=True)
    ]
    info = [
        -(value(p + a + b) - value(p + a - b) - value(p - a + b) + value(p - a - b))
        / (4 * steps[i] * steps[j])
        for i, a in enumerate(basis)
        for j, b in enumerate(basis)
    ]
    return score + info


def generate(date: str, samples: dict, dtype: type) -> None:
    """Write both functions per family, with a separate bound per component."""
    suffix = "_f32" if dtype == np.float32 else ""
    path = ROOT / f"tests/data/likelihood_info{suffix}.tsv"
    header = (
        "# generator: tools/oracle/gen_likelihood_info.py 1.0; "
        f"python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {date}\n"
        "# route O: mpmath 60 digits; coordinates loc,scale,shape (GEV), scale,shape (GPD).\n"
        "# |y-o| <= k eps scale; scale=sum_i |derivative term_i|; "
        "k=power of two >= max(16,4*float-mirror error/(eps*scale)).\n"
        "# Vectors and row-major matrices use comma-separated components. "
        "X: numpy central differences; |y-x| <= 1e-4 max(1,scale).\n"
    )
    with path.open("w", encoding="utf-8") as stream:
        stream.write(header + "function\tsample\tloc\tscale\tshape\terror\to\tbound_scale\tk\tx\n")
        for original in cases(samples, dtype):
            case = Case(
                original.family,
                original.sample,
                [float(dtype(v)) for v in original.params],
                original.error,
            )
            data = samples[case.sample]
            n = 3 if case.family == "gev" else 2
            if case.error == "-":
                values, scales = oracle(case, data)
                approx, external = mirror(case, data, dtype), central(case, data)
                factors = [
                    2
                    ** max(
                        4,
                        int(
                            mp.ceil(
                                mp.log(
                                    max(
                                        1,
                                        4
                                        * abs(mp.mpf(float(y)) - o)
                                        / (float(np.finfo(dtype).eps) * s),
                                    ),
                                    2,
                                )
                            )
                        ),
                    )
                    if s
                    else 16
                    for y, o, s in zip(approx, values, scales, strict=True)
                ]
            else:
                values = scales = factors = external = ["-"] * (n + n * n)
            for tail, part in (("score", slice(0, n)), ("observed_information", slice(n, None))):
                fields = [
                    case.family + "_" + tail,
                    case.sample,
                    *map(repr, case.params),
                    case.error,
                ]
                fields.extend(
                    ",".join(str(float(v)) if v != "-" else v for v in column[part])
                    for column in (values, scales, factors, external)
                )
                stream.write("\t".join(fields) + "\n")


def main() -> None:
    """Generate reproducible derivative fixtures at the supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    samples = {"unit": [1.0], "empty": [], "nonfinite": [float("nan")]}
    for row in read_rows(ROOT / "tests/fixtures/samples.tsv"):
        samples.setdefault(row["sample"], []).append(float(row["value"]))
    for dtype in (np.float64, np.float32):
        generate(args.date, samples, dtype)


if __name__ == "__main__":
    main()
