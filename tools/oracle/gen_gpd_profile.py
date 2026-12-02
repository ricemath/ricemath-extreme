"""Generate GPD profile references independently; run with --date YYYY-MM-DD."""
import argparse
import platform
import runpy
from importlib import import_module
from pathlib import Path

# Oracle dependencies are optional; the repository gate does not need them.
mp, np, scipy, stats = (import_module(name) for name in ("mpmath", "numpy", "scipy", "scipy.stats"))

ROOT = Path(__file__).resolve().parents[2]
PROFILE = "gpd_profile_log_likelihood"
INTERVAL = "gpd_shape_profile_interval"
read_rows = runpy.run_path(str(Path(__file__).with_name("gen_likelihood_info.py")))["read_rows"]
gpd_ll_terms = runpy.run_path(str(Path(__file__).with_name("formulas.py")))["gpd_ll_terms"]


def profile(y: list, xi: mp.mpf) -> tuple:
    """Find the supported scale-score root at 60 digits."""
    lower = max(mp.mpf(0), -xi * max(y))
    lo = lower + mp.mpf("1e-50")
    hi = max(mp.fsum(y) / len(y), 2 * lower, mp.mpf(1))
    def score(b: mp.mpf) -> mp.mpf:
        return mp.fsum(-1 + (1 + xi) * v / (b + xi * v) for v in y)
    while score(hi) > 0:
        hi *= 2
    b = mp.findroot(score, (lo, hi), solver="anderson", tol=mp.mpf("1e-55"))
    return b, mp.fsum(gpd_ll_terms(y, mp.mpf(0), b, xi))
def generate(dtype: type, date: str) -> None:
    """Emit independent profiles, intervals and errors for one precision."""
    samples = {}
    for r in read_rows(ROOT / "tests/fixtures/samples.tsv"):
        samples.setdefault(r["sample"], []).append(mp.mpf(float(dtype(r["value"]))))
    fits = {}
    for r in read_rows(ROOT / "tests/fixtures/values.tsv"):
        if r["function"] == "gpd_fit_mle":
            name, field = r["variant"].split("/")
            if name in ("gpd_a", "gpd_b", "gpd_c"):
                fits.setdefault(name, {"threshold": float(r["a1"])})
                if r["error"] == "-":
                    fits[name][field] = float(r["o"])
    out = []
    def emit(key: tuple, error: str = "-", *, values: tuple | list = (),
             scales: tuple | list = (), x: tuple | list = ()) -> None:
        function, sample, threshold, argument = key
        vectors = [",".join(repr(float(a)) for a in v) if v else "-"
                   for v in (values, scales, x)]
        out.append("\t".join([function, sample, repr(float(threshold)), repr(float(argument)),
                              error, *vectors[:2], "1024", vectors[2]]))
    for name, fit in fits.items():
        threshold = mp.mpf(float(dtype(fit["threshold"])))
        data = samples[name]
        y = [v - threshold for v in data]
        # An independent two-score root supplies the centre even for the unusable base start.
        initial = stats.genpareto.fit(np.array(y, dtype=float), floc=0)
        b0, xi0 = mp.findroot(
            lambda b, xi, y=y: (mp.diff(lambda q: mp.fsum(gpd_ll_terms(y, mp.mpf(0), q, xi)), b),
                                mp.diff(lambda q: mp.fsum(gpd_ll_terms(y, mp.mpf(0), b, q)), xi)),
            (initial[2], initial[0]), tol=mp.mpf("1e-55"),
        )
        lm = mp.fsum(gpd_ll_terms(y, mp.mpf(0), b0, xi0))
        for offset in (-0.2, -0.1, 0, 0.1, 0.2):
            xi = mp.mpf(float(dtype(float(xi0) + offset)))
            b, lp = profile(y, xi)
            bx = stats.genpareto.fit(np.array(y, dtype=float), fc=float(xi), floc=0)[2]
            lx = float(np.sum(stats.genpareto.logpdf(np.array(y, dtype=float),
                                                    float(xi), scale=bx)))
            # C9 sensitivities from the implicit scale score and likelihood envelope.
            fb = -mp.fsum((1 + xi) * v / (b + xi * v) ** 2 for v in y)
            fy = [(1 + xi) * b / (b + xi * v) ** 2 for v in y]
            fx = mp.fsum(v * (b - v) / (b + xi * v) ** 2 for v in y)
            db = [-v / fb for v in fy]
            dl = [-(1 + xi) / (b + xi * v) for v in y]
            lx_shape = mp.diff(lambda q: mp.fsum(gpd_ll_terms(y, mp.mpf(0), b, q)), xi)
            scales = [
                abs(b) + abs(threshold * mp.fsum(db)) + abs(xi * fx / fb)
                + mp.fsum(abs(v * d) for v, d in zip(data, db, strict=True)),
                abs(lp) + abs(threshold * mp.fsum(dl)) + abs(xi * lx_shape)
                + mp.fsum(abs(v * d) for v, d in zip(data, dl, strict=True)),
            ]
            emit((PROFILE, name, threshold, xi), values=[b, lp], scales=scales, x=[bx, lx])
        for probability in (0.90, 0.95):
            critical = mp.mpf(float(dtype(stats.chi2.ppf(probability, 1))))
            if "shape" not in fit:
                emit((INTERVAL, name, threshold, critical), "NoValue")
                continue
            ends, scales = [], []
            for direction in (-1, 1):
                outer = xi0 + direction * mp.mpf("0.1")
                while 2 * (lm - profile(y, outer)[1]) < critical:
                    outer += direction * mp.mpf("0.1")
                end = mp.findroot(lambda q, lm=lm, y=y, c=critical: 2 * (lm - profile(y, q)[1]) - c,
                                  (xi0, outer), solver="anderson", tol=mp.mpf("1e-50"))
                b, _ = profile(y, end)
                lx = mp.diff(lambda q, y=y, b=b: mp.fsum(gpd_ll_terms(y, mp.mpf(0), b, q)), end)
                grad = [(-(1 + xi0) / (b0 + xi0 * v)
                         + (1 + end) / (b + end * v)) / lx for v in y]
                ends.append(end)
                scales.append(abs(end) + abs(threshold * mp.fsum(grad))
                              + abs(critical / (2 * lx))
                              + mp.fsum(abs(v * d) for v, d in zip(data, grad, strict=True)))
            emit((INTERVAL, name, threshold, critical),
                 values=ends, scales=scales)
    for fn, sample, threshold, arg, error in (
        (PROFILE, "gpd_a", float("nan"), 0, "InvalidInput:threshold"),
        (PROFILE, "empty", 0, 0, "InvalidInput:data"),
        (PROFILE, "nonfinite", 0, 0, "InvalidInput:data"),
        (PROFILE, "gpd_a", 6, 0, "InvalidInput:data"),
        (PROFILE, "gpd_a", 5, float("nan"), "InvalidInput:shape"),
        (PROFILE, "constant", 0, 0, "NoValue"),
        (INTERVAL, "gpd_a", 5, 0, "InvalidInput:critical"),
        (INTERVAL, "gpd_a", 5, float("inf"), "InvalidInput:critical"),
        (INTERVAL, "gpd_a", 5, 1e6, "NoValue"),
    ):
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
    with mp.workdps(60):
        for precision in (np.float64, np.float32):
            generate(precision, args.date)
