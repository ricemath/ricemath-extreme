"""Generate GPD profile references independently; run with --date YYYY-MM-DD."""
import argparse
import csv
import platform
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy import stats

ROOT = Path(__file__).resolve().parents[2]
mp.mp.dps = 60


def rows(path: Path) -> list[dict]:
    """Read original oracle data without changing it."""
    with path.open(encoding="utf-8") as stream:
        return list(csv.DictReader((s for s in stream if not s.startswith("#")), delimiter="\t"))


def likelihood(y: list, b: mp.mpf, xi: mp.mpf) -> mp.mpf:
    """Distribution definition, including the exponential limit."""
    return -len(y) * mp.log(b) - (1 + xi) * mp.fsum(
        mp.log1p(xi * v / b) / xi if xi else v / b for v in y
    )


def profile(y: list, xi: mp.mpf) -> tuple:
    """Find the zero of the scale score at 60 digits inside its support."""
    lower = max(mp.mpf(0), -xi * max(y))
    lo = lower + mp.mpf("1e-50")
    hi = max(mp.fsum(y) / len(y), 2 * lower, mp.mpf(1))

    def score(b: mp.mpf) -> mp.mpf:
        return mp.fsum(-1 + (1 + xi) * v / (b + xi * v) for v in y)

    while score(hi) > 0:
        hi *= 2
    b = mp.findroot(score, (lo, hi), solver="anderson", tol=mp.mpf("1e-55"))
    return b, likelihood(y, b, xi)


def condition(data: list, threshold: mp.mpf, xi: mp.mpf, point: tuple) -> list:
    """C9 implicit scale-score and envelope sensitivities in original coordinates."""
    b, lp = point
    y = [v - threshold for v in data]
    fb = -mp.fsum((1 + xi) * v / (b + xi * v) ** 2 for v in y)
    fy = [(1 + xi) * b / (b + xi * v) ** 2 for v in y]
    fx = mp.fsum(v * (b - v) / (b + xi * v) ** 2 for v in y)
    db = [-v / fb for v in fy]
    dl = [-(1 + xi) / (b + xi * v) for v in y]
    lx = mp.diff(lambda q: likelihood(y, b, q), xi)
    return [
        abs(b) + abs(threshold * mp.fsum(db)) + abs(xi * fx / fb)
        + mp.fsum(abs(v * d) for v, d in zip(data, db, strict=True)),
        abs(lp) + abs(threshold * mp.fsum(dl)) + abs(xi * lx)
        + mp.fsum(abs(v * d) for v, d in zip(data, dl, strict=True)),
    ]


def inputs(dtype: type) -> tuple:
    """Load the sample and threshold inputs from existing generated fixtures."""
    samples = {}
    for r in rows(ROOT / "tests/fixtures/samples.tsv"):
        samples.setdefault(r["sample"], []).append(mp.mpf(float(dtype(r["value"]))))
    fits = {}
    for r in rows(ROOT / "tests/fixtures/values.tsv"):
        if r["function"] == "gpd_fit_mle":
            name, field = r["variant"].split("/")
            if name in ("gpd_a", "gpd_b", "gpd_c"):
                fits.setdefault(name, {"threshold": float(r["a1"])})
                if r["error"] == "-":
                    fits[name][field] = float(r["o"])
    return samples, fits


def generate(dtype: type, date: str) -> None:
    """Emit five shape profiles and two intervals for each of three samples."""
    samples, fits = inputs(dtype)
    out = []

    def emit(key: tuple, error: str = "-", *, values: tuple | list = (),
             scales: tuple | list = (), x: tuple | list = ()) -> None:
        function, sample, threshold, argument = key

        def vector(v: tuple | list) -> str:
            return ",".join(repr(float(a)) for a in v) if v else "-"
        out.append("\t".join([function, sample, repr(float(threshold)), repr(float(argument)),
                              error, vector(values), vector(scales), "1024", vector(x)]))

    for name, fit in fits.items():
        threshold = mp.mpf(float(dtype(fit["threshold"])))
        data = samples[name]
        y = [v - threshold for v in data]
        # An independent two-score root supplies the centre even for the unusable base start.
        initial = stats.genpareto.fit(np.array(y, dtype=float), floc=0)
        b0, xi0 = mp.findroot(
            lambda b, xi, y=y: (mp.diff(lambda q: likelihood(y, q, xi), b),
                                mp.diff(lambda q: likelihood(y, b, q), xi)),
            (initial[2], initial[0]), tol=mp.mpf("1e-55"),
        )
        lm = likelihood(y, b0, xi0)
        for offset in (-0.2, -0.1, 0, 0.1, 0.2):
            xi = mp.mpf(float(dtype(float(xi0) + offset)))
            b, lp = profile(y, xi)
            bx = stats.genpareto.fit(np.array(y, dtype=float), fc=float(xi), floc=0)[2]
            lx = float(np.sum(stats.genpareto.logpdf(np.array(y, dtype=float),
                                                    float(xi), scale=bx)))
            emit(("gpd_profile_log_likelihood", name, threshold, xi), values=[b, lp],
                 scales=condition(data, threshold, xi, (b, lp)), x=[bx, lx])
        for probability in (0.90, 0.95):
            critical = mp.mpf(float(dtype(stats.chi2.ppf(probability, 1))))
            if "shape" not in fit:
                emit(("gpd_shape_profile_interval", name, threshold, critical), "NoValue")
                continue
            ends, scales = [], []
            for direction in (-1, 1):
                outer = xi0 + direction * mp.mpf("0.1")
                while 2 * (lm - profile(y, outer)[1]) < critical:
                    outer += direction * mp.mpf("0.1")
                end = mp.findroot(lambda q, lm=lm, y=y, c=critical: 2 * (lm - profile(y, q)[1]) - c,
                                  (xi0, outer), solver="anderson", tol=mp.mpf("1e-50"))
                b, _ = profile(y, end)
                lx = mp.diff(lambda q, y=y, b=b: likelihood(y, b, q), end)
                grad = [(-(1 + xi0) / (b0 + xi0 * v)
                         + (1 + end) / (b + end * v)) / lx for v in y]
                ends.append(end)
                scales.append(abs(end) + abs(threshold * mp.fsum(grad))
                              + abs(critical / (2 * lx))
                              + mp.fsum(abs(v * d) for v, d in zip(data, grad, strict=True)))
            emit(("gpd_shape_profile_interval", name, threshold, critical),
                 values=ends, scales=scales)
    for fn, sample, threshold, arg, error in [
        ("gpd_profile_log_likelihood", "gpd_a", float("nan"), 0, "InvalidInput:threshold"),
        ("gpd_profile_log_likelihood", "empty", 0, 0, "InvalidInput:data"),
        ("gpd_profile_log_likelihood", "nonfinite", 0, 0, "InvalidInput:data"),
        ("gpd_profile_log_likelihood", "gpd_a", 6, 0, "InvalidInput:data"),
        ("gpd_profile_log_likelihood", "gpd_a", 5, float("nan"), "InvalidInput:shape"),
        ("gpd_profile_log_likelihood", "constant", 0, 0, "NoValue"),
        ("gpd_shape_profile_interval", "gpd_a", 5, 0, "InvalidInput:critical"),
        ("gpd_shape_profile_interval", "gpd_a", 5, float("inf"), "InvalidInput:critical"),
        ("gpd_shape_profile_interval", "gpd_a", 5, 1e6, "NoValue"),
    ]:
        emit((fn, sample, threshold, arg), error)
    suffix = "_f32" if dtype == np.float32 else ""
    header = (f"# tools/oracle/gen_gpd_profile.py v1; {date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; "
              f"scipy {scipy.__version__}; dps=60\n"
              "# shape=xi; O: abs(y-o)<=1024 eps C9_scale; X: 1e-4 relative; no crate calls\n")
    (ROOT / f"tests/data/gpd_profile{suffix}.tsv").write_text(
        header + "function\tsample\tthreshold\targument\terror\to\tscale\tk\tx\n"
        + "\n".join(out) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for precision in (np.float64, np.float32):
        generate(precision, args.date)
