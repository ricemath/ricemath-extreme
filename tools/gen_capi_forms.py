"""Write the `_ratio` and `_i64` C functions, their header lines and their tests from one table.

usage, always with `python3 -I tools/gen_capi_forms.py` (no flag writes; --check compares):
  capi/src/forms.rs        the exported functions, as full text (no macro joins a name)
  capi/tests/forms.rs      one call for each form, with the example of docs/number-forms.tsv
The header lines go into capi/include/ricemath_extreme.h through tools/gen_capi.py.

A function has the forms when its `numbers!` export in capi/src/lib.rs has real parameters only
and docs/number-forms.tsv has no `-` in its `ratio` or `integer` column. The result of an
exact function is an `rm_ratio`; any other result is a `double`.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "capi/src/lib.rs"
TABLE = ROOT / "docs/number-forms.tsv"
RUST = ROOT / "capi/src/forms.rs"
TESTS = ROOT / "capi/tests/forms.rs"
EXPORT = re.compile(
    r'^numbers! \{ ("(?:[^"\\]|\\.)*"), (rm_extreme_\w+), rm_extreme_\w+_f32, '
    r"(\w+)::(\w+), ([\w, ]+) \}$",
    re.MULTILINE,
)
WIDTH = 100
NULL = "core::ptr::null_mut()"
RUN = "python3 -I tools/gen_capi_forms.py"
SAFETY = """///
/// # Safety
/// A nonnull `out` must be aligned, writable and exclusively accessible for one output value.
/// `detail` is null, or aligned and valid for a write of one struct, and it does not
/// overlap another argument. The library does not check overlap."""


def table() -> dict[str, tuple[str, str, str]]:
    """Return function -> (ratio, integer, example) from the joined list."""
    rows = {}
    for line in TABLE.read_text(encoding="utf-8").splitlines()[1:]:
        cells = line.split("\t")
        rows[cells[1]] = (cells[5], cells[6], cells[8])
    return rows


def functions() -> list[dict]:
    """Return the scalar exports that have number forms, in source order."""
    source = SOURCE.read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
    rows = table()
    found = []
    for doc, name, module, core, args in EXPORT.findall(source):
        ratio, integer, example = rows.get(core, ("-", "-", ""))
        if ratio == "-":
            continue
        found.append(
            {
                "doc": json.loads(doc),
                "name": name,
                "module": module,
                "core": core,
                "args": args.split(", "),
                "exact": ratio == "exact",
                "integer": integer != "-",
                "example": example,
            }
        )
    return found


def forms(item: dict) -> list[tuple[str, str]]:
    """Return the (suffix, C type of a real parameter) pairs of a function."""
    return [("_ratio", "rm_ratio"), *([("_i64", "int64_t")] if item["integer"] else [])]


def result_type(item: dict) -> str:
    """C type of the output value."""
    return "rm_ratio" if item["exact"] else "double"


def header_lines() -> list[str]:
    """Return the declarations for capi/include/ricemath_extreme.h."""
    lines = []
    for item in functions():
        lines.append(f"/* {item['doc'].replace('*/', '* /')} */")
        for suffix, kind in forms(item):
            params = [f"{kind} {arg}" for arg in item["args"]]
            params += [f"{result_type(item)} *out", "rm_extreme_error_detail *detail"]
            lines.append(f"int32_t {item['name']}{suffix}({', '.join(params)});")
    return lines


def rust_function(item: dict, suffix: str) -> list[str]:
    """One exported function as rustfmt writes it."""
    rust = "RmRatio" if suffix == "_ratio" else "i64"
    out = "RmRatio" if item["exact"] else "f64"
    args = item["args"]
    params = [f"{a}: {rust}" for a in args] + [
        f"out: *mut {out}",
        "detail: *mut RmExtremeErrorDetail",
    ]
    head = f'pub unsafe extern "C" fn {item["name"]}{suffix}('
    one = head + ", ".join(params) + ") -> i32 {"
    sig = [one] if len(one) <= WIDTH else [head, *(f"    {p}," for p in params), ") -> i32 {"]
    conversion = "pair()" if item["exact"] else 'rounded("{name}")?'
    pass_in = [f"{a}.{conversion.format(name=a)}" if suffix == "_ratio" else a for a in args]
    names = ", ".join(f'"{a}"' for a in (*args, "out"))
    call = f"{item['module']}::{item['core']}_ratio({', '.join(pass_in)})?"
    if len(f"        let value = {call};") > WIDTH:
        call = (
            f"{item['module']}::{item['core']}_ratio(\n            "
            + ", ".join(pass_in)
            + ",\n        )?"
        )
    inner = ['not_null("out", out)?;', f"let value = {call};"]
    if item["exact"]:
        inner.append("let value = RmRatio::of(value)?;")
    inner += [
        "// SAFETY: null was rejected; the caller guarantees aligned, exclusive writable storage.",
        "unsafe {",
        "    out.write(value);",
        "}",
        "Ok(())",
    ]
    text = [f"    finish(run(&[{names}], || {{"]
    text += [f"        {line}" for line in "\n".join(inner).splitlines()]
    text += ["    }), detail)", "}"]
    doc = f"/// {item['doc']}"
    kind = "a ratio `num / den`" if suffix == "_ratio" else "an `int64_t`"
    note = f"/// Each real parameter is {kind}. " + (
        "The result is the exact ratio; a result that does not fit in `rm_ratio` is an error."
        if item["exact"]
        else "The result is the rounded `double` of the plain function."
    )
    return [doc, note, SAFETY, "#[unsafe(no_mangle)]", *sig, *text]


def rust_text() -> str:
    """Return the text of capi/src/forms.rs."""
    lines = [
        "// @generated by tools/gen_capi_forms.py. Do not edit. Change docs/number-forms/*.tsv.",
        "//! The `_ratio` and `_i64` forms of the C functions: exact input numbers.",
        "use super::{Fail, Fault, RM_EXTREME_NO_VALUE, RmExtremeErrorDetail, RmRatio};",
        "use super::{finish, not_null, run};",
        "use ricemath_extreme::{",
        "    Error, ExactNumber, Fraction, gev, gpd, lmoments, moments, return_level, threshold,",
        "};",
        "",
        "impl RmRatio {",
        "    const fn pair(self) -> (i64, i64) {",
        "        (self.num, self.den)",
        "    }",
        "",
        "    fn rounded(self, name: &'static str) -> Result<(i64, i64), Fail> {",
        "        if self.num.checked_rem(self.den) == Some(0)",
        "            && self.num.checked_div(self.den).is_some_and(|n| n.to_f64().is_none())",
        "        {",
        "            return Err(Error::InvalidInput {",
        "                name,",
        '                reason: "the integer cannot be represented exactly as double",',
        "            }.into());",
        "        }",
        "        Ok(self.pair())",
        "    }",
        "",
        "    fn of(value: Fraction) -> Result<Self, Fail> {",
        "        match (i64::try_from(value.numer()), i64::try_from(value.denom())) {",
        "            (Ok(num), Ok(den)) => Ok(Self { num, den }),",
        "            _ => Err(Fail::Fault(Fault {",
        "                code: RM_EXTREME_NO_VALUE,",
        '                field: "",',
        '                reason: "the exact result does not fit in rm_ratio",',
        "            })),",
        "        }",
        "    }",
        "}",
    ]
    for item in functions():
        for suffix, _ in forms(item):
            lines += ["", *rust_function(item, suffix)]
    return "\n".join(lines) + "\n"


def number(text: str) -> Fraction:
    """One example argument as an exact ratio."""
    return Fraction(text.replace("_f64", "").replace("_", "").strip())


def test_text() -> str:
    """The text of capi/tests/forms.rs."""
    lines = [
        "// @generated by tools/gen_capi_forms.py. Do not edit. Change docs/number-forms/*.tsv.",
        "//! Calls of each scalar `_f32`, `_ratio` and `_i64` form from the listed examples.",
        "use ricemath_extreme_capi::*;",
        "",
        "fn same(a: f64, b: f64) -> bool {",
        "    (a - b).abs() <= 1e-12 * a.abs().max(b.abs())",
        "}",
        "",
        "fn value(r: RmRatio) -> f64 {",
        "    let part = |n: i64| f64::from(i32::try_from(n).unwrap_or(i32::MAX));",
        "    part(r.num) / part(r.den)",
        "}",
    ]
    for item in functions():
        parts = [number(p) for p in item["example"].split(",")]
        plain = item["name"]
        floats = ", ".join(f"{float(p)!r}" for p in parts)
        check = "value(out)" if item["exact"] else "out"
        zero = "RmRatio { num: 0, den: 1 }" if item["exact"] else "0.0"
        ratios = ", ".join(f"RmRatio {{ num: {p.numerator}, den: {p.denominator} }}" for p in parts)
        lines += [
            "",
            "#[test]",
            f"fn {plain}_forms() {{",
            "    let mut want = 0.0;",
            "    // SAFETY: valid output pointer; a null detail is allowed.",
            f"    let code = unsafe {{ {plain}({floats}, &raw mut want, core::ptr::null_mut()) }};",
            "    assert_eq!(code, 0);",
            f"    let mut out = {zero};",
            "    // SAFETY: valid output pointer; a null detail is allowed.",
            f"    let code = unsafe {{ {plain}_ratio({ratios}, &raw mut out, {NULL}) }};",
            "    assert_eq!(code, 0);",
            f"    assert!(same({check}, want));",
            "    let mut narrow = 0.0_f32;",
            "    // SAFETY: valid output pointer; a null detail is allowed.",
            f"    let code = unsafe {{ {plain}_f32({floats}, &raw mut narrow, {NULL}) }};",
            "    assert_eq!(code, 0);",
            "    assert!((f64::from(narrow) - want).abs() <= 1e-5 * want.abs().max(1.0));",
        ]
        if item["integer"] and all(p.denominator == 1 for p in parts):
            ints = ", ".join(str(p.numerator) for p in parts)
            lines += [
                f"    let mut out = {zero};",
                "    // SAFETY: valid output pointer; a null detail is allowed.",
                f"    let code = unsafe {{ {plain}_i64({ints}, &raw mut out, {NULL}) }};",
                "    assert_eq!(code, 0);",
                f"    assert!(same({check}, want));",
            ]
        elif item["integer"]:
            # A fractional example has no i64 spelling. Compare its integer numerators,
            # including domain errors, with the same inputs through the plain function.
            ints = ", ".join(str(p.numerator) for p in parts)
            float_ints = ", ".join(f"{float(p.numerator)!r}" for p in parts)
            lines += [
                "    // SAFETY: valid output pointer; a null detail is allowed.",
                f"    let expected = unsafe {{ {plain}({float_ints}, &raw mut want, {NULL}) }};",
                f"    let mut out = {zero};",
                "    // SAFETY: valid output pointer; a null detail is allowed.",
                f"    let code = unsafe {{ {plain}_i64({ints}, &raw mut out, {NULL}) }};",
                "    assert_eq!(code, expected);",
                "    if code == 0 {",
                f"        assert!(same({check}, want));",
                "    }",
            ]
        lines += ["}"]
    return "\n".join(lines) + "\n"


def formatted(text: str) -> str:
    """Return the text as rustfmt writes it."""
    run = subprocess.run(
        ["/usr/bin/env", "rustfmt", "--edition", "2024", "--emit", "stdout"],
        input=text,
        capture_output=True,
        text=True,
        check=True,
    )
    body = run.stdout
    return body[body.index("// @generated") :]


def main() -> None:
    """Write both files, or with --check compare them."""
    outputs = {RUST: formatted(rust_text()), TESTS: formatted(test_text())}
    if "--check" in sys.argv[1:]:
        for path, text in outputs.items():
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                sys.exit(f"{path.relative_to(ROOT)}: missing or not current; run {RUN}")
        return
    for path, text in outputs.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
