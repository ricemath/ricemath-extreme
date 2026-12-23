"""Generate the public inventory and seam calculations from repository definitions."""

from __future__ import annotations

import re
import runpy
from pathlib import Path
from typing import TYPE_CHECKING, Any

import mpmath
from mpmath import mp

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[2]
Number = Any


def exprel(x: Number) -> Number:
    """Continue expm1(x)/x at zero."""
    return mp.expm1(x) / x if x else mp.mpf(1)


def mean(k: Number) -> Number:
    """Evaluate the standard GEV mean, continued at zero."""
    return mp.expm1(mp.loggamma(1 - k)) / k if k else mp.euler


def variance(k: Number) -> Number:
    """Evaluate the standard GEV variance, continued at zero."""
    if abs(k) < mp.mpf(".25"):
        ratio = mp.fsum(mp.zeta(n) * (2**n - 2) * k ** (n - 2) / n for n in range(2, 82))
        return mp.exp(2 * mp.loggamma(1 - k)) * ratio * exprel(k * k * ratio)
    return (mp.gamma(1 - 2 * k) - mp.gamma(1 - k) ** 2) / k**2


def distribution(family: str, kind: str, x: Number, k: Number) -> Number:
    """Interior distribution formulas, location 1 and scale 2."""
    z = (x - 1) / 2
    ll = mp.log1p(k * z) / k if k else z
    tail = mp.exp(-ll)
    if kind == "cdf":
        return mp.exp(-tail) if family == "gev" else -mp.expm1(-ll)
    if kind == "sf":
        return -mp.expm1(-tail) if family == "gev" else tail
    log_pdf = -mp.log(2) - (1 + k) * ll - (tail if family == "gev" else 0)
    return log_pdf if kind == "ln_pdf" else mp.exp(log_pdf)


def quantile(family: str, p: Number, k: Number) -> Number:
    """Quantile from the distribution definition."""
    ll = -mp.log(-mp.log(p)) if family == "gev" else -mp.log1p(-p)
    return 1 + 2 * ll * exprel(k * ll)


def smooth_functions() -> dict[str, Any]:
    """Functions whose shape-zero branches have removable singularities."""
    functions: dict[str, Any] = {}
    for family in ("gev", "gpd"):
        for kind in ("pdf", "ln_pdf", "cdf", "sf"):
            functions[f"{family}_{kind}"] = lambda k, family=family, kind=kind: distribution(
                family, kind, mp.mpf(3), k
            )
        functions[f"{family}_quantile"] = lambda k, family=family: quantile(family, mp.mpf(".5"), k)
        functions[f"{family}_return_level"] = lambda k, family=family: quantile(
            family, mp.mpf(".99") if family == "gev" else mp.mpf(".98"), k
        )
        functions[f"{family}_return_period"] = lambda k, family=family: (
            1 / distribution(family, "sf", mp.mpf(3), k) / (1 if family == "gev" else mp.mpf(".5"))
        )
    functions["gev_mean"] = lambda k: 1 + 2 * mean(k)
    functions["gev_variance"] = lambda k: 4 * variance(k)
    return functions


def inventory() -> list[tuple[str, str, str, str]]:
    """List every free public function and exposed Float method, with its classification."""
    rows = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        source = path.read_text(encoding="utf-8")
        for match in re.finditer(r"^pub fn (\w+)([^\{]*)\{", source, re.MULTILINE):
            name, signature = match.groups()
            key = f"rust:{path.relative_to(ROOT)}:{name}"
            inputs = signature.split("->")[0]
            if "[" in inputs:
                reason = "out: batch arrays" if "batch" in name else "out: array or sample input"
                rows.append(
                    (key, reason, "See the function's Rust documentation.", "not applicable")
                )
            elif "T: Float" not in signature:
                rows.append(
                    (key, "out: kernel selection helper", "not applicable", "not applicable")
                )
            else:
                limits, seams = classify(name)
                rows.append((key, "in scope", limits, seams))
        if path.name == "float.rs":
            body = source.split("pub trait Float:")[1].split("\n}")[0]
            rows.extend(
                (
                    f"trait:Float:{name}",
                    "out: arithmetic/conversion helper",
                    "See Float documentation.",
                    "not applicable",
                )
                for name in re.findall(r"^    fn (\w+)", body, re.MULTILINE)
            )
    return rows


def classify(name: str) -> tuple[str, str]:
    """Assign only the limits and branch seams found in the current scalar implementations."""
    base = "finite inputs; scale > 0"
    if "return_" in name:
        return classify_return(name)
    if name.endswith(("_pdf", "_cdf", "_sf")):
        return base + "; x any finite value", "Z, S" + (", T" if name.startswith("gpd") else "")
    if name.endswith("_quantile"):
        return base + "; 0 <= p <= 1; finite endpoint only", "Z, Q"
    if name.endswith(("_mean", "_l_moments", "_l_kurtosis")):
        seams = "M: shape < 1"
        if name.startswith("gev"):
            seams += "; Z, K" if name.endswith("_kurtosis") else "; Z, G"
        return ("finite shape < 1" if name.endswith("_kurtosis") else base + "; shape < 1", seams)
    if name.endswith("_variance"):
        return base + "; shape < 1/2", "M: shape < 1/2" + (
            "; Z, G" if name.startswith("gev") else ""
        )
    if name == "gpd_mean_excess":
        return (
            base + "; shape < 1; level >= threshold; scale + shape*(level-threshold) > 0",
            "M: shape < 1; E",
        )
    message = f"Unclassified scalar function: {name}"
    raise ValueError(message)


def classify_return(name: str) -> tuple[str, str]:
    """Classify the three scalar return functions and their gradients."""
    base = "finite inputs; scale > 0"
    if name.endswith("_return_level_gradient"):
        return return_limits(name), "Z, R, H (each gradient component)"
    if name.endswith("_return_level"):
        return return_limits(name), "Z, R"
    if name.endswith("_return_period"):
        extra = "; 0 < rate <= 1; level >= threshold" if name.startswith("gpd") else ""
        return base + extra + "; positive survival and finite reciprocal", "Z, S, T"
    message = f"Unknown return function: {name}"
    raise ValueError(message)


def return_limits(name: str) -> str:
    """Limits shared by a return level and its gradient."""
    base = "finite inputs; scale > 0; "
    return base + (
        "period > 0; 0 < rate <= 1; period*rate >= 1" if name.startswith("gpd") else "period > 1"
    )


def fmt(x: Number) -> str:
    """Use 14 significant digits for readable 50-digit calculations."""
    return str(mp.nstr(x, 14))


def row(label: str, left: Callable, right: Callable, seam: Number) -> str:
    """Evaluate both branch extensions at the seam, including their derivatives."""
    step = right(seam) - left(seam)
    dl, dr = mp.diff(left, seam, addprec=100), mp.diff(right, seam, addprec=100)
    category = "corner" if abs(step) <= mp.mpf(".0001") else "jump"
    return f"| {label} | {fmt(step)} | {fmt(dl)} | {fmt(dr)} | {category} |"


def branch_rows() -> list[str]:
    """Measure the truncated series against the adjacent closed formula."""
    constants = (ROOT / "src/generated/consts.rs").read_text(encoding="utf-8")
    zeta_body = constants.split("const ZETA:")[1].split("= [")[1].split("];")[0]
    zetas = [
        mp.mpf(float(v.replace("_", ""))) for v in re.findall(r"[0-9][0-9_.eE+\-]*", zeta_body)
    ]
    euler_text = re.search(r"EULER: f64 = ([^;]+);", constants)
    assert euler_text is not None
    euler = mp.mpf(float(euler_text[1].replace("_", "")))

    def log_gamma_series(x: Number) -> Number:
        return -euler * x + mp.fsum((-1) ** n * z * x**n / n for n, z in enumerate(zetas, 2))

    def mean_series(k: Number) -> Number:
        return mp.expm1(log_gamma_series(-k)) / k

    def variance_series(k: Number) -> Number:
        d = mp.fsum(z * (2**n - 2) * k**n / n for n, z in enumerate(zetas, 2))
        return mp.exp(2 * log_gamma_series(-k)) * mp.expm1(d) / k**2

    rows = []
    for seam in (mp.mpf("-.25"), mp.mpf(".25")):
        for name, series, exact in (
            ("gev_mean", mean_series, mean),
            ("gev_variance", variance_series, variance),
        ):
            left, right = (exact, series) if seam < 0 else (series, exact)
            scale = 4 if name.endswith("variance") else 2
            rows.append(
                row(
                    f"G: {name}, shape={seam}",
                    lambda k, scale=scale, left=left: scale * left(k),
                    lambda k, scale=scale, right=right: scale * right(k),
                    seam,
                )
            )
        for component in ("l2", "l3"):

            def lm(k: Number, *, series: bool, component: str = component) -> Number:
                a2 = mp.log(2) * exprel(k * mp.log(2))
                a3 = mp.log(3) * exprel(k * mp.log(3))
                gamma = mp.exp(log_gamma_series(-k) if series else mp.loggamma(1 - k))
                return 2 * gamma * (a2 if component == "l2" else 2 * a3 - 3 * a2)

            rows.append(
                row(
                    f"G: gev_l_moments.{component}, shape={seam}",
                    lambda k, lm=lm, seam=seam: lm(k, series=seam > 0),
                    lambda k, lm=lm, seam=seam: lm(k, series=seam < 0),
                    seam,
                )
            )
    return rows + gradient_and_kurtosis_rows()


def gradient_and_kurtosis_rows() -> list[str]:
    """Measure the gradient and L-kurtosis truncated expansions."""
    rows = []
    for seam in (mp.mpf("-.5"), mp.mpf(".5")):

        def series(u: Number) -> Number:
            return mp.fsum((n + 1) * u**n / mp.factorial(n + 2) for n in range(18))

        def closed(u: Number) -> Number:
            return (u * mp.exp(u) - mp.expm1(u)) / u**2

        left, right = (closed, series) if seam < 0 else (series, closed)
        rows.append(row(f"H: delta_h, u={seam}", left, right, seam))
    ln2, ln3, ln4 = mp.log(2), mp.log(3), mp.log(4)

    def kurtosis_series(k: Number) -> Number:
        numerator = mp.fsum(
            k ** (n - 1) * (5 * ln4**n - 10 * ln3**n + 6 * ln2**n) / mp.factorial(n)
            for n in range(1, 25)
        )
        return numerator / (ln2 * exprel(k * ln2))

    def kurtosis(k: Number) -> Number:
        return (5 * ln4 * exprel(k * ln4) - 10 * ln3 * exprel(k * ln3)) / (
            ln2 * exprel(k * ln2)
        ) + 6

    rows.extend(
        (
            row("K: gev_l_kurtosis, shape=-1", kurtosis, kurtosis_series, mp.mpf(-1)),
            row("Z: gev_l_kurtosis, shape=0", kurtosis_series, kurtosis_series, mp.mpf(0)),
        )
    )
    return rows


def generate() -> None:
    """Write the website report; no library calls enter these seam calculations."""
    page = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    lines = [
        "# Plain functions and uncertainty",
        "",
        page["LANGS"],
        "",
        "Plain calls retain their signatures and result bits. This table describes which",
        "functions can accept uncertain real inputs in a later change. It adds no uncertainty API.",
        "",
        "Inputs and results use the caller's f32 or f64 type. All inputs must be finite.",
        "A finite formula can still overflow; such a call returns an error. A boundary with",
        "an error on one side has no two-sided numerical slope and needs domain handling.",
        "",
        "Every public free function and every Float method appears below. Root aliases refer",
        "to the same functions. Array inputs, including a fixed covariance matrix, are excluded;",
        "a fixed small gradient result is included. C functions mirror these classifications:",
        "the `_f32` suffix selects f32, and error/version functions are helpers.",
        "",
        "| Function (source identity) | Decision | Input limits | Seams |",
        "|---|---|---|---|",
    ]
    lines.extend(
        f"| `{key}` | {decision} | {limits} | {seams} |"
        for key, decision, limits, seams in inventory()
    )
    lines += [
        "",
        "## Seam rule and measurement",
        "",
        "For this audit a typical output std_dev is 0.01 in the output's unit (per component",
        "for a record). A step no larger than 1% of that std_dev, 0.0001, is a corner;",
        "a larger finite step is a jump. Smooth joins also count as corners under this rule.",
        "This is an explicit example, not a promise about a caller's uncertainty. A step J",
        "changes class at std_dev = 100*abs(J). Infinite steps cannot meet the corner bound.",
        "",
        "Values below use location/threshold 1, scale 2, x/level 3, probability 0.5,",
        "period 100 and rate 0.5 unless stated. Slopes are with respect to the named seam",
        "coordinate, holding all other inputs fixed. Step means right limit minus left limit.",
        "The generator uses mpmath at 50 decimal digits; tables show 14 significant digits.",
        "These are branch formulas, not adjacent floating-point samples. IEEE rounding,",
        "underflow to zero, and overflow/error boundaries depend on the input and float width.",
        "They are not additional hard-coded regime switches in these scalar sources.",
        "",
        "## Smooth zero branches (Z)",
        "",
        "The log1p ratio switches at u=shape*(x-loc)/scale=0. The exponential ratio switches",
        "at v=shape*L=0. Their extensions are smooth: log1p(u)/u has slopes -1/2 on both",
        "sides and expm1(v)/v has slopes 1/2 on both sides; each step is zero (corner).",
        "Thus x=loc and shape=0 do not introduce a mathematical corner. The following",
        "shape derivatives quantify the shape-zero branch of the public formulas.",
        "",
        "| Function at shape=0 | Step | Left slope | Right slope | Class |",
        "|---|---|---|---|---|",
    ]
    lines.extend(
        row(name, function, function, mp.mpf(0)) for name, function in smooth_functions().items()
    )
    lines += [
        "",
        "For gev_l_moments, l1 uses gev_mean above. At zero the standard l2 is ln(2),",
        "t3 is 2*ln(3)/ln(2)-3 and l3=l2*t3; all four shape branches have zero step",
        "and identical left/right derivatives. Their derivatives at scale 2 follow below.",
        "",
        "| Component at shape=0 | Step | Left slope | Right slope | Class |",
        "|---|---|---|---|---|",
    ]
    for comp in ("l2", "l3", "t3"):

        def component(k: Number, comp: str = comp) -> Number:
            a2, a3 = mp.log(2) * exprel(k * mp.log(2)), mp.log(3) * exprel(k * mp.log(3))
            l2, t3 = 2 * mp.gamma(1 - k) * a2, 2 * a3 / a2 - 3
            return {"l2": l2, "l3": l2 * t3, "t3": t3}[comp]

        lines.append(row(comp, component, component, mp.mpf(0)))
    lines += [
        "",
        "## Series and closed formulas (G, H, K)",
        "",
        "G is abs(shape)=1/4 in the GEV mean, variance and L-moments. L1 shares the mean",
        "row; t3 does not use gamma and has zero step and equal slopes. GEV variance's",
        "log-gamma(-2*shape) call occurs only outside this interval, so there is no extra",
        "switch at abs(shape)=1/8. The series through degree 60 uses stored f64 Euler/zeta values.",
        "H is abs(u)=1/2 in the gradient's 18-term delta_h series,",
        "where u=-shape*ln(-ln(1-1/period))",
        "for GEV and u=shape*ln(period*rate) for GPD. Multiply the H step and slopes by",
        "scale*L^2 for the shape-gradient component (and apply du/dinput to its slopes).",
        "K is shape=-1 in GEV L-kurtosis's 24-term numerator. The positive switch at +1",
        "is outside its valid domain. H/K use exact coefficients here; f32/f64 coefficient",
        "rounding adds roundoff beyond these truncation steps. G uses the stored coefficients.",
        "",
        "| Seam and output | Step | Left slope | Right slope | Class |",
        "|---|---|---|---|---|",
        *branch_rows(),
        "",
        "## Support, threshold and endpoints (S, T, Q)",
        "",
        "S is 1+shape*z=0. For GEV shape>0 the lower support join is flat: density, cdf",
        "and sf have step 0 and slopes 0 on both sides (corner). Log density returns an",
        "error outside either support end. For an upper end let a=-1/shape>0 and d=end-x.",
        "Both families' interior density is asymptotic to C*d^(a-1), C>0. Its outside",
        "value/slope are zero. For a>1 its step is zero; its interior slope is zero for",
        "a>2, finite negative for a=2, and negative infinity for 1<a<2. For a=1 the",
        "density drops by 1/scale (jump at typical std_dev); for a<1 it diverges (jump).",
        "CDF/sf have zero step; their interior slopes are +/-density and their exterior",
        "slopes are zero. Thus they have finite slope corners at a=1 and infinite slope",
        "corners at a<1 under the stated value-step rule. GEV sf used by return_period",
        "has the same support seam, but a zero survival gives an error after reciprocal.",
        "",
        "T is the GPD threshold x=loc. The density has step 1/scale; its right slope is",
        "-(1+shape)/scale^2 and its left slope is 0. CDF/sf have zero step and slopes",
        "0 and +/-1/scale. Log density has an error on the left, not a finite step.",
        "For gpd_return_period the threshold value is 1/rate and the right level slope is",
        "1/(rate*scale), both 2 and 1 respectively at rate .5 and scale 2. The left side",
        "is an invalid-input error, so no two-sided numerical step exists.",
        "",
        "The next numbers evaluate these limits at scale 2, with shape stated per row.",
        "",
        "| Seam and output | Step | Left slope | Right slope | Class |",
        "|---|---|---|---|---|",
    ]

    def zero(_x: Number) -> Number:
        return mp.mpf(0)

    lines.extend(
        [
            row("T: gpd_pdf, shape=0, x=1", zero, lambda x: mp.exp(-(x - 1) / 2) / 2, mp.mpf(1)),
            row("T: gpd_cdf, shape=0, x=1", zero, lambda x: -mp.expm1(-(x - 1) / 2), mp.mpf(1)),
            row(
                "T: gpd_sf, shape=0, x=1",
                lambda _x: mp.mpf(1),
                lambda x: mp.exp(-(x - 1) / 2),
                mp.mpf(1),
            ),
            row("S: gpd_pdf, shape=-1/2, x=5", lambda x: (5 - x) / 8, zero, mp.mpf(5)),
            row("S: gpd_pdf, shape=-1, x=3", lambda _x: mp.mpf(".5"), zero, mp.mpf(3)),
            row(
                "S: gev_pdf, shape=-1/2, x=5",
                lambda x: (5 - x) / 8 * mp.exp(-(((5 - x) / 4) ** 2)),
                zero,
                mp.mpf(5),
            ),
            row("S: gev_pdf, shape=-1, x=3", lambda x: mp.exp(-(3 - x) / 2) / 2, zero, mp.mpf(3)),
        ]
    )
    lines += [
        "",
        "Q is p=0 or 1. At finite GEV endpoints the value step is zero, but there is",
        "no valid exterior derivative; infinite endpoints give errors. Interior quantile",
        "slope is 1/pdf(Q(p)). GPD at p=0 has value loc and right slope scale; at p=1",
        "with shape<0 it has value loc-scale/shape and left slope 0 for shape<-1, scale",
        "for shape=-1, and infinity for -1<shape<0. These are domain boundaries, not",
        "two-sided corners or jumps. GEV also has v=0 at p=exp(-1), a smooth interior join.",
        "",
        "| Interior quantile seam | Step | Left slope | Right slope | Class |",
        "|---|---|---|---|---|",
    ]
    lines.append(
        row(
            "gev_quantile p=exp(-1), shape=0",
            lambda p: quantile("gev", p, 0),
            lambda p: quantile("gev", p, 0),
            mp.exp(-1),
        )
    )
    period_seam = 1 / (1 - mp.exp(-1))
    lines += [
        "",
        "GEV return levels also have L=0 at period=1/(1-exp(-1)). The level is loc,",
        "with zero step and equal period slopes scale*exp(1)/period^2 (corner).",
        "The gradient is [1,0,0], with zero step and equal period slopes",
        "[0,exp(1)/period^2,0] on both sides (corner for every component).",
        "",
        "| Return-level interior seam | Step | Left slope | Right slope | Class |",
        "|---|---|---|---|---|",
        row(
            "gev_return_level L=0, shape=0",
            lambda p: quantile("gev", 1 - 1 / p, 0),
            lambda p: quantile("gev", 1 - 1 / p, 0),
            period_seam,
        ),
    ]
    lines += [
        "",
        "## Domain seams (M, R, E)",
        "",
        "M is shape=1 for means, L-moments and L-kurtosis and shape=1/2 for variances.",
        "The source returns an error on or above the limit; there is no right value or slope.",
        "Means/variances and unnormalised L-moments diverge on approach; the L-kurtosis",
        "ratios have a finite limit but remain undefined at shape=1 by the API contract.",
        "R is period=1 for GEV (error at and below), and period*rate=1 for GPD (error below).",
        "At the valid GPD boundary the level is threshold and its right period slope is",
        "scale*rate (1 for scale 2, rate .5); the gradient tends to [scale/rate,0,0]=[4,0,0].",
        "Each has no numerical left slope. The GEV gradient's constant component is 1",
        "and the other components use exprel/delta_h; at shape=0 they are smooth.",
        "For scale 2, period 100, rate .5 the gradient shape-seam values and slopes are:",
        "",
        "| Gradient component at shape=0 | Step | Left slope | Right slope | Class |",
        "|---|---|---|---|---|",
    ]
    for family in ("gev", "gpd"):
        ll = -mp.log(-mp.log1p(-mp.mpf(".01"))) if family == "gev" else mp.log(50)
        for comp in range(3):

            def gradient(
                k: Number, family: str = family, comp: int = comp, ll: Number = ll
            ) -> Number:
                return [
                    mp.mpf(1) if family == "gev" else 4 * mp.exp(k * ll),
                    ll * exprel(k * ll),
                    2 * mp.diff(lambda t: ll * exprel(t * ll), k, addprec=100),
                ][comp]

            lines.append(row(f"{family} gradient[{comp}]", gradient, gradient, mp.mpf(0)))
    lines += [
        "",
        "E is level=threshold (invalid below) and scale+shape*(level-threshold)=0",
        "(error at and above the finite upper end). The mean-excess value approaches 0",
        "at an upper end with interior slope shape/(1-shape); exterior slope is undefined.",
        "At the threshold it equals scale/(1-shape), with the same interior level slope.",
        "At shape=0 and scale 2 these values are 2 and slope 0. E has no finite two-sided",
        "step to classify because one side is an error. Scale=0, nonfinite inputs, invalid",
        "rate, and unrepresentable intermediate/result values are also domain boundaries.",
        "",
        "No scalar source has a table-row lookup or a clamp. The only scalar approximations",
        "with regime switches are G, H and K; slice fits and their private solvers are excluded.",
        "",
        "## Release notes",
        "",
        "Added the plain-call inventory and seam audit for later uncertainty support.",
        "",
        "## Technical notes",
        "",
        "Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py` (version 1).",
        "Definitions and branch conditions were read directly from the linked source paths,",
        "including the private helpers in `src/special.rs`. No outside formula text was read.",
        f"mpmath {mpmath.__version__}; precision 50 digits.",
        "The bit snapshot generator is separate from this mathematical audit.",
        "",
        page["FOOTER"],
        "",
    ]
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(50):
        generate()
