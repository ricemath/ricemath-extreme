"""Write the measured call invocations and declarations from one table.

No flag rewrites capi/src/uncertain_invocations.rs and the marked block of
capi/include/ricemath_extreme_uncertain.h; --check fails when either differs.
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
HEADER = ROOT / "capi/include/ricemath_extreme_uncertain.h"
RUST = ROOT / "capi/src/uncertain_invocations.rs"
BEGIN = "/* BEGIN GENERATED measured calls: tools/gen_capi_uncertain.py */\n"
END = "/* END GENERATED measured calls */\n"
OUT = ["out"]
PRECISIONS = [("double", "", "rm_measured"), ("float", "_f32", "rm_measured_f32")]
LM = ["out_l1", "out_l2", "out_l3"]

# (name, inputs, kind, outputs); kind is one, lm or grad.
FUNCTIONS: list[tuple[str, list[str], str, list[str]]] = [
    (n, [first, "loc", "scale", "shape"], "one", OUT)
    for n, first in (
        ("gev_pdf", "x"),
        ("gev_ln_pdf", "x"),
        ("gev_cdf", "x"),
        ("gev_sf", "x"),
        ("gev_quantile", "p"),
        ("gpd_pdf", "x"),
        ("gpd_ln_pdf", "x"),
        ("gpd_cdf", "x"),
        ("gpd_sf", "x"),
        ("gpd_quantile", "p"),
    )
]
FUNCTIONS += [
    (n, ["loc", "scale", "shape"], "one", OUT)
    for n in ("gev_mean", "gev_variance", "gpd_mean", "gpd_variance")
]
FUNCTIONS += [(n, ["shape"], "one", OUT) for n in ("gev_l_kurtosis", "gpd_l_kurtosis")]
FUNCTIONS += [
    ("gev_return_level", ["period", "loc", "scale", "shape"], "one", OUT),
    ("gpd_return_level", ["period", "rate", "threshold", "scale", "shape"], "one", OUT),
    ("gev_return_period", ["level", "loc", "scale", "shape"], "one", OUT),
    ("gpd_return_period", ["level", "rate", "threshold", "scale", "shape"], "one", OUT),
    ("gpd_mean_excess", ["level", "threshold", "scale", "shape"], "one", OUT),
    ("gev_l_moments", ["loc", "scale", "shape"], "lm", LM),
    ("gpd_l_moments", ["loc", "scale", "shape"], "lm", LM),
    (
        "gev_return_level_gradient",
        ["period", "loc", "scale", "shape"],
        "grad",
        ["out_loc", "out_scale", "out_shape"],
    ),
    (
        "gpd_return_level_gradient",
        ["period", "rate", "threshold", "scale", "shape"],
        "grad",
        ["out_rate", "out_scale", "out_shape"],
    ),
]


def names(fn: str) -> list[str]:
    """Return the four export names of a function."""
    return [
        f"rm_extreme_{fn}_u",
        f"rm_extreme_{fn}_f32_u",
        f"rm_extreme_{fn}_propagate",
        f"rm_extreme_{fn}_f32_propagate",
    ]


def rust() -> str:
    """Return the text of the invocation file."""
    out = [
        "// Invocations of the measured call macros, written by tools/gen_capi_uncertain.py.",
        "// Generated: do not edit by hand.",
        "",
    ]
    for fn, args, kind, outs in FUNCTIONS:
        head = ", ".join([*names(fn), f"{fn}_u", f"{fn}_propagate"])
        joined = ", ".join(args)
        if kind == "one":
            out.append(f"one_fn! {{ {head}, {len(args)}, [{joined}] }}")
        elif kind == "lm":
            out.append(f"lm_fn! {{ {head} }}")
        else:
            out.append(
                f"grad_fn! {{ {head}, {len(args)}, [{joined}], [{', '.join(outs)}] }}"
            )
    return "\n".join(out) + "\n"


def decls() -> str:
    """Return the marked block of declarations."""
    lines = []
    for fn, args, _kind, outs in FUNCTIONS:
        for ctype, suffix, mt in PRECISIONS:
            mo = mt.replace("measured", "measured_out")
            ins = ", ".join(f"{mt} {a}" for a in args)
            pointers = ", ".join(f"{mo} *{o}" for o in outs)
            detail = "rm_extreme_error_detail *detail"
            lines.extend(
                (
                    f"int32_t rm_extreme_{fn}{suffix}_u({ins}, {pointers}, {detail});",
                    (
                        f"int32_t rm_extreme_{fn}{suffix}_propagate(const {ctype} *value, "
                        f"const {ctype} *std_dev, const double *correlation, {pointers}, "
                        f"{ctype} *out_grad, {detail});"
                    ),
                )
            )
    return BEGIN + "\n".join(lines) + "\n" + END


def header(text: str) -> str:
    """Return the header text with the generated block in place."""
    if BEGIN in text:
        return text[: text.index(BEGIN)] + decls() + text[text.index(END) + len(END) :]
    marker = "const char *rm_extreme_note_text(int32_t note);\n"
    return text.replace(marker, marker + decls(), 1)


def main() -> int:
    """Write the generated files, or with --check compare them."""
    new_header = header(HEADER.read_text())
    if "--check" in sys.argv:
        ok = HEADER.read_text() == new_header and RUST.read_text() == rust()
        if not ok:
            sys.stdout.write(
                "gen_capi_uncertain: files differ; run it without --check\n"
            )
        return 0 if ok else 1
    HEADER.write_text(new_header)
    RUST.write_text(rust())
    return 0


if __name__ == "__main__":
    sys.exit(main())
