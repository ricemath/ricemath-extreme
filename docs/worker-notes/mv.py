rows = []
for m in ("gev", "gpd"):
    for f in ("pdf", "ln_pdf", "cdf", "sf"):
        rows.append((f"{m}_{f}", "x loc scale shape", "float"))
for m in ("gev", "gpd"):
    rows.append((f"{m}_quantile", "p loc scale shape", "float"))
rows += [
    ("gev_log_likelihood", "data loc scale shape", "float"),
    ("gpd_log_likelihood", "data threshold scale shape", "float"),
    ("gev_r_largest_log_likelihood", "data r loc scale shape", "float"),
    ("point_process_log_likelihood", "data threshold blocks loc scale shape", "float"),
    ("gev_score", "data loc scale shape", "tuple[float, float, float]"),
    ("gev_observed_information", "data loc scale shape", "tuple[tuple[float, ...], ...]"),
    ("gpd_score", "data threshold scale shape", "tuple[float, float]"),
    ("gpd_observed_information", "data threshold scale shape", "tuple[tuple[float, ...], ...]"),
    ("gpd_fit_mle", "data threshold", "Params"),
    ("gpd_profile_log_likelihood", "data threshold shape", "tuple[float, float]"),
    ("gpd_shape_profile_interval", "data threshold critical", "tuple[float, float]"),
]
for m in ("gev", "gpd"):
    for f in ("mean", "variance"):
        rows.append((f"{m}_{f}", "loc scale shape", "float"))
out = [
    '"""Type stubs of ricemath_extreme."""',
    "",
    "import enum",
    "from collections.abc import Sequence",
    "from dataclasses import dataclass",
    "",
    "__version__: str",
    "",
    "class LibraryNotFoundError(OSError): ...",
    "",
    "class Kind(enum.IntEnum):",
]
for i, k in enumerate(("OK", "INVALID_INPUT", "NO_VALUE", "NO_CONVERGENCE", "NULL_POINTER", "PANIC", "UNKNOWN_ERROR")):
    out.append(f"    {k} = {i}")
out += [
    "",
    "class ExtremeError(Exception):",
    "    status: int",
    "    kind: int",
    "    kind_name: str",
    "    name: str",
    "    reason: str",
    "    position: int | None",
    "    expected: int | None",
    "    found: int | None",
    "    index: int | None",
    "    expected_value: float | None",
    "    found_value: float | None",
    "",
]
for c, base in (("InvalidInputError", "ValueError"), ("NoValueError", "ArithmeticError"),
                ("NoConvergenceError", "ArithmeticError"), ("NullPointerError", "ValueError"),
                ("PanicError", "RuntimeError"), ("UnknownError", "RuntimeError")):
    out.append(f"class {c}(ExtremeError, {base}): ...")
out += ["", "@dataclass(frozen=True)", "class Params:", "    loc: float", "    scale: float", "    shape: float", ""]
for name, names, ret in rows:
    for suffix in ("", "_f32"):
        args = ", ".join(f"{n}: " + ("Sequence[float]" if n == "data" else "int" if n == "r" else "float") for n in names.split())
        out.append(f"def {name}{suffix}({args}) -> {ret}: ...")
open("python/ricemath_extreme/__init__.pyi", "w").write("\n".join(out) + "\n")
