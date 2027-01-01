"""Generate independent derivative-switch and density-integral evidence; no crate calls."""
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
EP = runpy.run_path(str(ROOT / "tools/sverif/edge_points.py"), run_name="protocol_points")
FP = EP["FP"]
mp, np = FP["mp"], FP["np"]


def row(inputs: tuple, outputs: tuple) -> str:
    """Serialize the existing edge-table layout, with independently computed S values."""
    dtype, mode, name, data, a = inputs
    o, scale, k, s = outputs
    for i, (x, y) in enumerate(zip(o, s, strict=True)):
        if abs(x - y) > k * mp.mpf(2)**-52 * scale[i]:
            message = f"{name} O/S disagree: {x} versus {y}"
            raise ArithmeticError(message)
    vectors = [",".join(format(float(v), ".17g") for v in seq) for seq in (o, scale, s)]
    return "\t".join([dtype.__name__, mode, name, ",".join(map(repr, data)) or "-",
                      *map(repr, a), *["-"] * (5 - len(a)), *vectors[:2], str(k), vectors[2]])


def derivatives(dtype: type) -> list[str]:
    """Replay both adjacent typed inputs at each sign of the abs(u)=1/2 switch."""
    lines = []
    for family in ("gev", "gpd"):
        for sign in (-1, 1):
            center = dtype(sign * 0.5)
            for shape in (np.nextafter(center, dtype(-np.inf)), center,
                          np.nextafter(center, dtype(np.inf))):
                a, data = [0.0, 1.0, float(shape)], [0.375, 1.0]
                point = list(map(mp.mpf, a if family == "gev" else a[1:]))
                orders = [tuple(int(i == j) for j in range(len(point))) for i in range(len(point))]
                orders += [tuple(int(i == h) + int(j == h) for h in range(len(point)))
                           for i in range(len(point)) for j in range(len(point))]
                s = [(-1 if sum(order) == 2 else 1) * mp.diff(
                    lambda *p, family=family, data=data:
                    EP["own_ll"](family, list(map(mp.mpf, data)), p), point, order)
                     for order in orders]
                values, scales = FP["li"].oracle(FP["li"].Case(family, "switch", a), data)
                n = len(point)
                parts = (("score", slice(0, n)), ("observed_information", slice(n, None)))
                for tail, part in parts:
                    # Same derivative protocol as the module oracle: sum of absolute
                    # per-observation terms, k=256 for differentiation and summation.
                    lines.append(row((dtype, "derivative", family + "_" + tail, data, a),
                                     (values[part], scales[part], 256, s[part])))
        period, rate = float(dtype(17.3)), float(dtype(0.37))
        logarg = (-mp.log(-mp.log1p(-1 / mp.mpf(period))) if family == "gev"
                  else mp.log(mp.mpf(period) * rate))
        for sign in (-1, 1):
            center = dtype(float(sign * mp.mpf("0.5") / logarg))
            adjacent = (np.nextafter(center, dtype(-np.inf)), np.nextafter(center, dtype(np.inf)))
            for shape in adjacent:
                a = ([period, 1.0, 2.0, float(shape)] if family == "gev" else
                     [period, rate, 1.0, 2.0, float(shape)])
                o = FP["rd"].grad_mp(family, list(map(mp.mpf, a)))
                s = EP["second_gradient"](family, a)
                scale = [FP["rd"].scale_of(family, i, a, None, v) for i, v in enumerate(o)]
                lines.append(row((dtype, "derivative", family + "_return_level_gradient", [], a),
                                 (o, scale, 16, s)))
    return lines


def distribution(family: str, x: object, a: list) -> tuple:
    """Independent density and probabilities on open support, with explicit shape-zero limits."""
    loc, scale, shape = map(mp.mpf, a)
    z = (x - loc) / scale
    w = z if shape == 0 else mp.log1p(shape * z) / shape
    survival = mp.exp(-w)
    if family == "gpd":
        return survival * mp.exp(-shape * w) / scale, 1 - survival, survival
    cdf = mp.exp(-survival)
    return survival * mp.exp(-shape * w) * cdf / scale, cdf, 1 - cdf


def density(dtype: type) -> list[str]:
    """Normalize over support, then compare derivatives and partial density integrals."""
    lines = []
    for family in ("gev", "gpd"):
        for shape in (-0.25, 0.0, 0.25):
            a = [float(dtype(v)) for v in (1.125, 2.75, shape)]
            loc, scale, xi = map(mp.mpf, a)
            x = loc + scale / 2
            def transformed(t: object, family: str = family, a: list = a) -> object:
                # t=exp(-L), x=loc+scale*(t**(-xi)-1)/xi.
                # This maps the GEV support to (infinity,0), the GPD support to (1,0),
                # avoiding nested exponentials at the infinite GEV lower endpoint.
                parameter = mp.mpf(t)
                mu, sigma, shape = map(mp.mpf, a)
                observation = mu + sigma * (-mp.log(parameter) if shape == 0 else
                                             mp.expm1(-shape * mp.log(parameter)) / shape)
                jacobian = sigma * parameter**(-shape - 1)
                return distribution(family, observation, a)[0] * jacobian
            tx = mp.exp(-mp.mpf("0.5")) if xi == 0 else (1 + xi / 2)**(-1 / xi)
            left = mp.quad(transformed, [tx, 1 if family == "gpd" else mp.inf])
            right = mp.quad(transformed, [0, tx])
            # Independent quadrature must retain 45 digits, well below a binary64 ulp.
            if abs(left + right - 1) > mp.mpf(10)**-45:
                message = f"{family} density normalization failed at shape {xi}"
                raise ArithmeticError(message)
            deriv = mp.diff(lambda t, family=family, a=a: distribution(family, t, a)[1], x)
            neg_sf = -mp.diff(lambda t, family=family, a=a: distribution(family, t, a)[2], x)
            if abs(deriv - neg_sf) > mp.mpf(10)**-45:
                message = f"{family} cdf and sf derivatives disagree"
                raise ArithmeticError(message)
            for tail, s in zip(("pdf", "cdf", "sf"), (deriv, left, right), strict=True):
                name = family + "_" + tail
                args = [float(x), *a]
                values, scales, _ = FP["evaluate"](name, [], args, dtype)
                lines.append(row((dtype, "density", name, [], args), (values, scales, 16, [s])))
    return lines


def main() -> None:
    """Write all references at 80 digits after rounding the inputs to their caller width."""
    with mp.workdps(80):
        lines = [f"# generator: tools/sverif/protocol_points.py mpmath {mp.__version__}",
                 "type\tkind\tfunction\tdata\ta1\ta2\ta3\ta4\ta5\to\tscale\tk\ts"]
        for dtype in (np.float64, np.float32):
            lines += derivatives(dtype) + density(dtype)
    (ROOT / "tests/sverif/generated/protocol_points.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
