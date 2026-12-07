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


SECOND = ("gev_fit_mle", "gpd_fit_mle", "gpd_profile_log_likelihood", "gpd_shape_profile_interval")
# Shape switch points that both widths hold exactly, including the f32 normal and subnormal ends.
SWITCH_SHAPES = [0.0, *[s * v for v in (2.0**-12, 2.0**-24, 2.0**-40, 1.1754943508222875e-38,
                                         1.401298464324817e-45) for s in (1, -1)]]
SWITCH = ("gev_log_likelihood", "gpd_log_likelihood", "gev_return_level_gradient",
          "gpd_return_level_gradient")


def own_ll(family: str, data: list, p: tuple) -> object:
    """Route S log-likelihood, written out here and not taken from the formulas module."""
    if family == "gpd":
        b, xi = p
        if b <= 0 or min(b + xi * v for v in data) <= 0:
            return mp.mpf("-inf")
        lead = -len(data) * mp.log(b)
        if xi == 0:
            return lead - mp.fsum(data) / b
        return lead - (1 + 1 / xi) * mp.fsum(mp.log1p(xi * v / b) for v in data)
    mu, s, xi = p
    z = [(v - mu) / s for v in data]
    if s <= 0 or min(1 + xi * t for t in z) <= 0:
        return mp.mpf("-inf")
    w = list(z) if xi == 0 else [mp.log1p(xi * t) / xi for t in z]
    return -len(z) * mp.log(s) - mp.fsum((1 + xi) * t + mp.exp(-t) for t in w)


def s_scale(y: list, xi: object) -> object:
    """Route S profile scale: numeric scale score of own_ll, Illinois bracket solver."""
    lower = max(mp.mpf(0), -xi * max(y))
    # The score is taken in t = log(b), so the numeric step never leaves the support.
    def score(t: object) -> object:
        return mp.diff(lambda q: own_ll("gpd", y, (mp.exp(q), xi)), t)
    lo = mp.log(lower * (1 + mp.mpf("1e-8")) if lower > 0 else mp.fsum(y) * mp.mpf("1e-5"))
    hi = mp.log(max(mp.fsum(y), 4 * lower))
    while score(hi) > 0:
        hi += 1
    while score(lo) < 0:
        lo = mp.log((mp.exp(lo) + lower) / 2) if lower > 0 else lo - 1
    for _ in range(170):  # plain bisection on the sign of the score: 2^-170 of the bracket
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if score(mid) > 0 else (lo, mid)
    return mp.exp((lo + hi) / 2)


TOL = mp.mpf(10) ** -40  # squared residual of a numeric score at 45 digits


def s_gpd_shape(y: list, start: object) -> object:
    """Route S GPD shape root of the envelope shape score, secant from the PWM shape."""
    def score(x: object) -> object:
        b = s_scale(y, x)
        return mp.diff(lambda q: own_ll("gpd", y, (b, q)), x)
    return mp.findroot(score, (start - mp.mpf("0.05"), start + mp.mpf("0.05")), tol=TOL)


def second(name: str, data: list, a: list) -> list:
    """Route S values of the MLE and profile functions at 45 digits."""
    fm = gf.fm
    with mp.workdps(fm.S_DPS):
        if name == "gev_fit_mle":
            pw = fm.gev_fit_pwm(data)
            def grad(*p: object) -> list:
                return [mp.diff(lambda *q: own_ll("gev", data, q), p,
                                tuple(int(i == j) for j in range(3))) for i in range(3)]
            sol = mp.findroot(grad, [pw["loc"], pw["scale"], pw["shape"]], tol=TOL)
            return [sol[0], sol[1], sol[2]]
        y = [mp.mpf(v) - mp.mpf(a[0]) for v in data]
        if name == "gpd_profile_log_likelihood":
            b = s_scale(y, mp.mpf(a[1]))
            return [b, own_ll("gpd", y, (b, mp.mpf(a[1])))]
        xi = s_gpd_shape(y, fm.gpd_fit_pwm(data, a[0])["shape"])
        if name == "gpd_fit_mle":
            return [mp.mpf(a[0]), s_scale(y, xi), xi]
        top = own_ll("gpd", y, (s_scale(y, xi), xi))
        def crossing(x: object) -> object:
            return 2 * (top - own_ll("gpd", y, (s_scale(y, x), x))) - a[1]
        roots = []
        for step in (mp.mpf("-0.05"), mp.mpf("0.05")):
            near, far = xi, xi + step
            while crossing(far) < 0:
                near, far = far, far + step
            roots.append(mp.findroot(crossing, (near, far), solver="illinois", tol=TOL))
        return roots


def second_rows(dtype: type) -> list[str]:
    """Route O beside the second-solver route S for the MLE and profile functions."""
    lines = []
    for name in SECOND:
        for case in range(3):
            data, a = FP["inputs"](name, case)
            data, a = ([float(dtype(v)) for v in seq] for seq in (data, a))
            o, scale, _ = FP["evaluate"](name, data, a, dtype)
            s = second(name, data, a)
            k = gf.K.get(name, 1024)
            for i, (x, y) in enumerate(zip(o, s, strict=True)):
                if abs(x - y) > k * mp.mpf(2.0**-52) * scale[i]:
                    message = f"{name} case {case} component {i}: O {x} and S {y} disagree"
                    raise ArithmeticError(message)
            lines.append("\t".join([dtype.__name__, "os", name, ",".join(map(repr, data)),
                                    *map(repr, a), *["-"] * (5 - len(a)),
                                    *(",".join(format(float(v), ".17g") for v in seq)
                                      for seq in (o, scale)), str(k),
                                    ",".join(format(float(v), ".17g") for v in s)]))
    return lines


def second_gradient(family: str, a: list) -> list:
    """Route S return-level gradient: numeric derivative of the return level."""
    # Written out here: the formulas module rounds its arguments to float, which hides the step.
    def fun(*b: object) -> object:
        if family == "gev":
            period, loc, scale, k = b
            g = -mp.log1p(-1 / period)
            # expm1 keeps the numeric step in the shape free of cancellation near shape 0.
            return loc + scale * (-mp.log(g) if k == 0 else mp.expm1(-k * mp.log(g)) / k)
        period, rate, thr, scale, k = b
        m = period * rate
        return thr + scale * (mp.log(m) if k == 0 else mp.expm1(k * mp.log(m)) / k)
    out = []
    for i in (1, 2, 3) if family == "gev" else (1, 3, 4):
        def level(t: object, i: int = i) -> object:
            b = [mp.mpf(v) for v in a]
            b[i] = t
            return fun(*b)
        out.append(mp.diff(level, mp.mpf(a[i])))
    return out


def switch_rows(dtype: type) -> list[str]:
    """Likelihood and return-level gradient at the shape switch points, with O and S."""
    lines = []
    saved = gf.fm.O_DPS, gf.fm.S_DPS
    gf.fm.O_DPS = gf.fm.S_DPS = 200
    rd = FP["rd"]
    for name in SWITCH:
        family = name[:3]
        for shape in SWITCH_SHAPES:
            data, a = FP["inputs"](name, 0)
            data, a = ([float(dtype(v)) for v in seq] for seq in (data, [*a[:-1], shape]))
            with mp.workdps(200):
                if name.endswith("log_likelihood"):
                    o, s, _, c = gf.sample_value(name, data, a, "-")
                    o, s, scale, k = [o], [s], [abs(o) + c], gf.K[name]
                else:
                    o = rd.grad_mp(family, [mp.mpf(v) for v in a])
                    s = second_gradient(family, a)
                    scale = [rd.scale_of(family, i, a, None, v) for i, v in enumerate(o)]
                    k = 16
                for i, (x, y) in enumerate(zip(o, s, strict=True)):
                    if abs(x - y) > k * mp.mpf(2.0**-52) * scale[i]:
                        message = f"{name} shape {shape} component {i}: O {x}, S {y}"
                        raise ArithmeticError(message)
            lines.append("\t".join([dtype.__name__, "switch", name,
                                    ",".join(map(repr, data)) or "-",
                                    *map(repr, a), *["-"] * (5 - len(a)),
                                    *(",".join(format(float(v), ".17g") for v in seq)
                                      for seq in (o, scale)), str(k),
                                    ",".join(format(float(v), ".17g") for v in s)]))
    gf.fm.O_DPS, gf.fm.S_DPS = saved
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
        lines += os_rows(dtype) + second_rows(dtype) + switch_rows(dtype) + grid_rows(dtype)
    (ROOT / "tests/sverif/generated/edge_points.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
