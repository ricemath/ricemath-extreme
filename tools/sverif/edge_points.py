"""Generate fresh O/S pairs and the switch/subnormal grid; never calls the crate."""
import datetime as dt
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FP = runpy.run_path(str(ROOT / "tools/sverif/fresh_points.py"), run_name="edge_points")
mp, np, gf = FP["mp"], FP["np"], FP["gf"]
DIST = [f"{f}_{n}" for f in ("gev", "gpd") for n in ("pdf", "ln_pdf", "cdf", "sf", "quantile")]


def os_rows(dtype: type) -> list[str]:
    """Route O beside route S for every quantile-integral and second-solver function."""
    lines = []
    for name in sorted(gf.K):
        if name.endswith("fit_mle") or name in DIST or "log_likelihood" in name:
            continue
        for case in range(3):
            data, a = FP["inputs"](name, case)
            if not data and name.endswith(("mean", "variance", "l_moments")):
                a = [0.0, 1.0, a[2]]  # route S integrates the standard quantile only
            data, a = ([float(dtype(v)) for v in seq] for seq in (data, a))
            fields = (("l1", "l2", "l3", "t3") if "l_moments" in name else
                      (("loc", "scale", "shape") if "fit_" in name else ("-",)))
            rows = [gf.sample_value(name, data, a, f) if data else gf.scalar(name, a, f)
                    for f in fields]
            if any(r[1] is None for r in rows):
                continue
            o, s = [[format(float(r[i]), ".17g") for r in rows] for i in (0, 1)]
            scale = [format(float(abs(r[0]) + r[3]), ".17g") for r in rows]
            lines.append("\t".join([dtype.__name__, "os", name, ",".join(map(repr, data)) or "-",
                                    *map(repr, a), *["-"] * (5 - len(a)), ",".join(o),
                                    ",".join(scale), str(gf.K[name]), ",".join(s)]))
    return lines


def grid_rows(dtype: type) -> list[str]:
    """Shape switch and subnormal points of the distribution functions in one width."""
    info = np.finfo(dtype)
    tiny = float(info.smallest_subnormal)
    sub = [tiny, float(info.tiny) - tiny, float(info.tiny)]
    shapes = [0.0, *sub, *[-v for v in sub], *[s * 2.0**-e for e in (12, 24, 40) for s in (1, -1)]]
    lines = []
    # A subnormal shape needs about 330 digits before the shape term leaves the rounding of 1.
    saved = gf.fm.O_DPS, gf.fm.S_DPS
    gf.fm.O_DPS = gf.fm.S_DPS = 700
    for name in DIST:
        points = [[0.73 if name.endswith("quantile") else 2.73, 1.37, 2.71, k] for k in shapes]
        if not name.endswith("quantile"):
            points += [[x, 0.0, 1.0, k] for x in sub for k in (0.0, 0.13, -0.13)]
        for point in points:
            a = [float(dtype(v)) for v in point]
            values, scales, _ = FP["evaluate"](name, [], a, dtype)
            if not mp.isfinite(values[0]) or abs(values[0]) > info.max:
                continue
            lines.append("\t".join([dtype.__name__, "grid", name, "-", *map(repr, a), "-",
                                    format(float(values[0]), ".17g"),
                                    format(float(scales[0]), ".17g"), str(gf.K[name]), "-"]))
    gf.fm.O_DPS, gf.fm.S_DPS = saved
    return lines


def main() -> None:
    """Write the table after evaluating at rounded typed inputs."""
    header = (f"# generator: tools/sverif/edge_points.py {dt.datetime.now(dt.UTC).date()} "
              f"mpmath {mp.__version__}")
    lines = [header, "type\tkind\tfunction\tdata\ta1\ta2\ta3\ta4\ta5\to\tscale\tk\ts"]
    for dtype in (np.float64, np.float32):
        lines += os_rows(dtype) + grid_rows(dtype)
    (ROOT / "tests/sverif/generated/edge_points.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
