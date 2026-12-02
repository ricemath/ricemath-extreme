"""Generate independent route O and quantile-integral references for L-kurtosis."""

import argparse
import datetime as dt
import platform
from importlib import import_module
from pathlib import Path

mp, np, scipy = (import_module(name) for name in ("mpmath", "numpy", "scipy"))
ROOT = Path(__file__).resolve().parents[2]
SHAPES = [-0.9, -0.5, -0.3, -0.1, -1e-4, -1e-8, 0.0, 1e-8, 1e-4, 0.1, 0.3, 0.5, 0.9]
BAD = [("nan", "InvalidInput:shape"), ("inf", "InvalidInput:shape"), ("1", "NoValue"), ("1.5", "NoValue")]
FUNCTIONS = ("gev_l_kurtosis", "gpd_l_kurtosis")


def oracle(function: str, xi):
    """Evaluate closed form with mpmath."""
    if function == "gpd_l_kurtosis":
        return (1 + xi) * (2 + xi) / ((3 - xi) * (4 - xi))
    def a(c):
        return mp.log(c) if xi == 0 else mp.expm1(xi * mp.log(c)) / xi
    return (5 * a(4) - 10 * a(3) + 6 * a(2)) / a(2)


def independent(function: str, xi):
    """Integrate quantile times shifted P3 and P1; return l4/l2."""
    def quantile(u):
        if function == "gev_l_kurtosis":
            return -mp.log(-mp.log(u)) if xi == 0 else (mp.power(-mp.log(u), -xi) - 1) / xi
        return -mp.log(1-u) if xi == 0 else (mp.power(1-u, -xi) - 1) / xi
    # u=1-exp(-t) removes the GPD upper endpoint singularity; split the
    # semi-infinite interval to keep mpmath quadrature well conditioned.
    def integrals(poly):
        def transformed(t):
            u = 1-mp.exp(-t)
            return quantile(u)*poly(u)*mp.exp(-t)
        return mp.quad(transformed, [0, 1, 4, 12, 40, 80], method="tanh-sinh", maxdegree=20)
    # Integrate against p=-log(1-u) = exponential variate.
    def transformed_t(t):
        u = 1-mp.exp(-t)
        return quantile(u)
    l2 = mp.quad(lambda t: transformed_t(t)*(1-2*mp.exp(-t))*mp.exp(-t), [0, 1, 4, 12, 40, 80], method="tanh-sinh", maxdegree=20)
    l4 = mp.quad(lambda t: transformed_t(t)*(1-12*mp.exp(-t)+30*mp.exp(-2*t)-20*mp.exp(-3*t))*mp.exp(-t), [0, 1, 4, 12, 40, 80], method="tanh-sinh", maxdegree=20)
    return l4/l2


def f32(x):
    return float(np.float32(x))


def typed_formula(function: str, xi):
    """Mirror formula in selected numpy scalar arithmetic."""
    log = np.log
    if function == "gpd_l_kurtosis":
        return (1+xi)*(2+xi)/((3-xi)*(4-xi))
    def a(c):
        lc = log(type(xi)(c))
        return lc if xi == 0 else np.expm1(xi*lc)/xi
    return (5*a(4)-10*a(3)+6*a(2))/a(2)


def generate(dtype, date: str):
    eps = float(np.finfo(dtype).eps)
    rows = []
    for function in FUNCTIONS:
        for shape in SHAPES:
            typed_shape = dtype(shape)
            xi = mp.mpf(float(typed_shape))
            o = oracle(function, xi)
            x = independent(function, xi)
            if abs(o-x) > mp.mpf("1e-30"):
                raise ArithmeticError(f"routes disagree: {function} {shape}: {o} {x}")
            mirror = float(typed_formula(function, typed_shape))
            # Derivative contribution from the shape argument sets scale.
            deriv = mp.diff(lambda v: oracle(function, v), xi)
            scale = abs(o) + abs(xi*deriv)
            err = abs(mp.mpf(mirror)-o)/(eps*scale) if scale else mp.mpf(0)
            k = 2 ** max(4, int(mp.ceil(mp.log(max(1, 4*err), 2))))
            rows.append((function, repr(shape), "-", mp.nstr(o, 65), mp.nstr(scale, 65), str(k), mp.nstr(x, 18)))
        rows.extend((function, shape, err, "-", "-", "-", "-") for shape, err in BAD)
    suffix = "_f32" if dtype is np.float32 else ""
    head = [f"# generator: tools/oracle/gen_l_kurtosis.py 1.0; date {date}",
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; precision 60 digits",
            "# abs(y-o) <= k eps scale; scale = abs(o) + abs(shape * do/dshape)",
            "# k is power of two >= 16 and >= four times typed mirror error in eps scale",
            "# function shape error o scale k x; x is independent quantile quadrature"]
    lines = head + ["\t".join(row) for row in rows]
    (ROOT / "tests" / "data" / f"l_kurtosis{suffix}.tsv").write_text("\n".join(lines)+"\n")


def main():
    """Generate f64 and f32 data using explicit UTC-independent date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    with mp.workdps(60):
        for dtype in (np.float64, np.float32):
            generate(dtype, args.date.isoformat())


if __name__ == "__main__":
    main()
