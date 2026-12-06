"""Generate fresh independent typed SVERIF references; never calls the crate."""
import argparse
import datetime as dt
import importlib.util
import sys
from functools import cache
from importlib import import_module
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
mp, np, scipy = (import_module(n) for n in ("mpmath", "numpy", "scipy"))
def load(name: str) -> ModuleType:
    """Import a repository oracle without executing its command-line entry point."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools/oracle" / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module
fm, gf, ei, gp, lk, li, rd, rp, rl, ti = map(load, (
    "formulas", "gen_fixtures", "gen_extremal_index", "gen_gpd_profile", "gen_l_kurtosis",
    "gen_likelihood_info", "gen_rl_delta", "gen_return_period", "gen_rlargest_pp",
    "gen_tail_index"))
COV = [[0.01, 0, 0], [0, 0.02, 0], [0, 0, 0.001]]
@cache
def mle(name: str, data: tuple, a: tuple) -> tuple:
    """Solve once per sample and reuse its componentwise implicit conditions."""
    family = name[:3]
    pw = getattr(fm, family + "_fit_pwm")(list(data), *a)
    start = [pw[k] for k in (("loc", "scale", "shape") if family == "gev" else ("scale", "shape"))]
    result = getattr(fm, name)(list(data), *a, start)
    values = [result[k] for k in ("loc", "scale", "shape")]
    conditions = fm.mle_condition(family, list(data), values if family == "gev" else values[1:],
                                  None if family == "gev" else a[0])
    if family == "gpd":
        conditions = [0, *conditions]
    return values, [abs(v) + c for v, c in zip(values, conditions, strict=True)], [None]*3
def evaluate(name: str, data: list, a: list) -> tuple:
    """Return component vectors, condition scales, and permitted upstream values."""
    family, _, tail = name.partition("_")
    if name in gf.K:
        if name.endswith("fit_mle"):
            return mle(name, tuple(data), tuple(a))
        fields = (("l1", "l2", "l3", "t3") if "l_moments" in name else
                  (("loc", "scale", "shape") if "fit_" in name else ("-",)))
        rows = [gf.sample_value(name, data, a, f) if data else gf.scalar(name, a, f)
                for f in fields]
        return [r[0] for r in rows], [abs(r[0]) + r[3] for r in rows], [r[2] for r in rows]
    if tail in ("score", "observed_information"):
        values, scales = li.oracle(li.Case(family, "fresh", a), data)
        n = 3 if family == "gev" else 2
        part = slice(0, n) if tail == "score" else slice(n, None)
        return values[part], scales[part], [None] * len(values[part])
    if name in ei.FUNCTIONS:
        o = ei.rational(data, a[0], int(a[1]), name)
        v = mp.mpf(o.numerator) / o.denominator
        return [v], [max(1, abs(v))], [ei.direct(data, a[0], int(a[1]), name)]
    if name in ti.FUNCTIONS:
        o, terms = ti.evaluate(list(map(mp.mpf, data)), int(a[0]), name, mp)
        x, _ = ti.evaluate(data, int(a[0]), name, np)
        return [o], [abs(o) + sum(map(abs, terms)) / a[0]], [x]
    return extended(name, data, a)
def extended(name: str, data: list, a: list) -> tuple:
    """Evaluate profiles, likelihood extensions and return uncertainty."""
    _family, _, tail = name.partition("_")
    if tail == "l_kurtosis":
        o = lk.oracle(name, mp.mpf(a[0]))
        return [o], [abs(o) + abs(a[0] * mp.diff(lambda x: lk.oracle(name, x), a[0]))], [None]
    if name in (gp.PROFILE, gp.INTERVAL):
        return profiles(name, data, a)
    return analytic(name, data, a)
def profiles(name: str, data: list, a: list) -> tuple:
    """Evaluate independent roots and their implicit/envelope condition scales."""
    y = [mp.mpf(v) - a[0] for v in data]
    if name == gp.PROFILE:
        values = gp.profile(y, mp.mpf(a[1]))
    else:
        fitted, _, _ = mle("gpd_fit_mle", tuple(data), (a[0],))
        _, b, xi = fitted
        maximum = sum(fm.gpd_ll_terms(y, 0, b, xi))
        def crossing(x: object) -> object:
            return 2 * (maximum - gp.profile(y, x)[1]) - a[1]
        values = [mp.findroot(crossing, (xi - 0.2, xi - 0.1)),
                  mp.findroot(crossing, (xi + 0.1, xi + 0.2))]
    scales = []
    for i, o in enumerate(values):
        b1, xi1 = (values[0], mp.mpf(a[1])) if name == gp.PROFILE else (gp.profile(y, o)[0], o)
        lx = mp.diff(lambda q, b1=b1: sum(fm.gpd_ll_terms(y, 0, b1, q)), xi1)
        fb = -sum((1+xi1)*v/(b1+xi1*v)**2 for v in y)
        db = [-(1+xi1)*b1/((b1+xi1*v)**2*fb) for v in y]
        grad = (db if i == 0 else [-(1+xi1)/(b1+xi1*v) for v in y])
        extra = abs(xi1*sum(v*(b1-v)/(b1+xi1*v)**2 for v in y)/fb) if i == 0 else abs(xi1*lx)
        if name == gp.INTERVAL:
            grad = [(-(1+xi)/(b+xi*v)+(1+xi1)/(b1+xi1*v))/lx for v in y]
            extra = abs(a[1]/(2*lx))
        scales.append(abs(o)+abs(a[0]*sum(grad))+extra+
                      sum(abs(v*g) for v,g in zip(data,grad,strict=True)))
    return values, scales, [None, None]
def analytic(name: str, data: list, a: list) -> tuple:
    """Evaluate model likelihood and return uncertainty definitions."""
    family, _, tail = name.partition("_")
    if tail in ("r_largest_log_likelihood", "process_log_likelihood"):
        case = rl.Case(name, data, a[0], a[1], a[2:])
        terms = rl.terms(case)
        return [sum(terms)], [sum(map(abs, terms))], [rl.external(case)]
    if tail == "return_period":
        value = rp.oracle(family, list(map(mp.mpf, a)), None, None, 0)
        condition = gf.cond(lambda *b: rp.oracle(family, list(b), None, None, 0), a)
        return [value], [abs(value) + condition], [None]
    values = (rd.grad_mp(family, list(map(mp.mpf, a))) if tail.endswith("gradient") else
              [rd.value_mp(family, 0, list(map(mp.mpf, a)), COV)])
    if tail.endswith("interval"):
        values = [rp.oracle(family, list(map(mp.mpf, a)), COV, 1.7, i) for i in (0, 1)]
    scales = [rd.scale_of(family, i, a, None if tail.endswith("gradient") else COV, v)
              for i, v in enumerate(values)]
    if tail.endswith("interval"):
        variance = rd.value_mp(family, 0, list(map(mp.mpf, a)), COV)
        width = mp.mpf(1.7)*mp.sqrt(variance)
        scales = [abs(v)+gf.cond(lambda *q, i=i: rp.oracle(family,list(q),COV,1.7,i),a)
                  + width*(1+sum(map(abs,rd.quad_terms(rd.grad_mp(family,a),COV)))/(2*variance))
                  for i,v in enumerate(values)]
    return values, scales, [None] * len(values)
def inputs(name: str, case: int) -> tuple:
    """Select new interior, small-shape and switch-adjacent inputs and new samples."""
    family, _, tail = name.partition("_")
    shape = [-0.250013, 0.0, 0.250017, -0.249987, 0.249987, 1e-8][case]
    if case == 5 and tail in ("mean", "variance", "l_moments", "l_kurtosis"):
        shape = (0.5 if tail == "variance" else 1) - 2**-12
    data = vars(gf)["_draw"]("gpd", 36, (0.0, 1.7, 0.13), 7231 + case)
    if name in (*ei.FUNCTIONS, *ti.FUNCTIONS):
        return data, [0.73 + case * 0.1, 2] if name in ei.FUNCTIONS else [3 + case]
    if tail in ("r_largest_log_likelihood", "process_log_likelihood"):
        return sorted(data, reverse=True), [
            1 if family == "gev" else 0.0, 2.3, 0.0, max(data), shape]
    if tail in ("score", "observed_information", "log_likelihood"):
        return data, [0.0, 8.7, shape]
    if name in (gp.PROFILE, gp.INTERVAL):
        return data, [0.0, shape if name == gp.PROFILE else 1.3 + case * 0.2]
    return scalar_inputs(name, data, shape)
def scalar_inputs(name: str, data: list, shape: float) -> tuple:
    """Select parameters for scalar and original estimator definitions."""
    family, _, tail = name.partition("_")
    if "fit_" in tail or name == "sample_l_moments":
        return data, [0.0] if family == "gpd" else []
    if name == "mean_excess":
        return data, [0.73]
    if tail == "l_kurtosis":
        return [], [shape]
    if tail in ("mean", "variance", "l_moments"):
        return [], [1.37, 2.71, shape]
    if tail.startswith("return_"):
        first = 2.73 if tail == "return_period" else 17.3
        return [], ([first, 1.37, 2.71, shape] if family == "gev" else
                    [first, 0.37, 1.37, 2.71, shape])
    return [], [0.73 if tail == "quantile" else 2.73, 1.37, 2.71, shape]
def main() -> None:
    """Write references only after evaluating independently at rounded typed inputs."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    if args.upstream_src:
        parser.error(
            "upstream source reading is forbidden by PROVENANCE.md; use installed value calls"
        )
    names = sorted({n for p in (ROOT / "src").glob("*.rs")
                    for n in __import__("re").findall(r"pub fn (\w+)<", p.read_text())})
    header = (f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date()} "
              f"mpmath {mp.__version__} upstream {scipy.__version__}")
    lines = [header, "type\tfunction\tdata\ta1\ta2\ta3\ta4\ta5\to\tscale\tk\tx"]
    with mp.workdps(60):
        for dtype in (np.float64, np.float32):
            for name in sorted(names, key=lambda n: ("fit_mle" in n or "profile" in n, n)):
                print(dtype.__name__, name, flush=True)
                for case in range(3 if any(w in name for w in ("fit_", "profile", "likelihood",
                                                                "score", "information")) else 6):
                    data, a = inputs(name, case)
                    data, a = ([float(dtype(v)) for v in seq] for seq in (data, a))
                    mp.mp.dps = 60
                    values, scales, external = evaluate(name, data, a)
                    k = gf.K.get(name, 1024 if "profile" in name else 16)
                    if name.endswith("l_kurtosis"):
                        mirror = float(lk.typed_formula(name, dtype(a[0])))
                        error = 4*abs(mp.mpf(mirror)-values[0])/(np.finfo(dtype).eps*scales[0])
                        k = 2**max(4, int(mp.ceil(mp.log(max(1,error),2))))
                    vectors = [
                        ",".join("-" if v is None else format(float(v), ".17g") for v in seq)
                        for seq in (values, scales, external)
                    ]
                    fields = [dtype.__name__, name, ",".join(map(repr, data)) or "-",
                              *map(repr, a), *["-"] * (5-len(a)), *vectors[:2], str(k), vectors[2]]
                    lines.append("\t".join(fields))
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text("\n".join(lines) + "\n")
if __name__ == "__main__":
    main()
