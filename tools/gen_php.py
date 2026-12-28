"""Generate the PHP package files from the C headers: python3 -I tools/gen_php.py [--check].

It writes php/src/declarations.h (the C declarations for FFI::cdef), php/src/Extreme.php (one
static method for each C function) and the two generated blocks of php/README.md (the function
table and the function reference). With --check it writes nothing and fails when a file differs.
"""

import dataclasses
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
HEADERS = ("capi/include/ricemath_extreme.h", "capi/include/ricemath_extreme_uncertain.h")
DECL_OUT = "php/src/declarations.h"
WRAP_OUT = "php/src/Extreme.php"
PAGE = "php/README.md"
FUNCTIONS_MD = "docs/pages/functions.md"
TABLE_BEGIN = "<!-- BEGIN GENERATED function table: tools/gen_php.py -->"
TABLE_END = "<!-- END GENERATED function table -->"
REF_BEGIN = "<!-- BEGIN GENERATED function reference: tools/gen_php.py -->"
REF_END = "<!-- END GENERATED function reference -->"
PREFIX = "rm_extreme_"
DECL = re.compile(r"^(int32_t |const char \*)(rm_extreme_\w+)\((.*)\);$")
COMMENT = re.compile(r"^/\* (.*) \*/$")
TYPEDEF = re.compile(r"^typedef struct \{.*\} (\w+);$", re.MULTILINE)
SUFFIX = re.compile(r"_(propagate|u|f32)$")
SPECIAL = {"version", "error_kind", "error_kind_name", "note_text"}
# Number of values that a call with one array output writes (the header gives no length).
ARRAY_OUT = {
    "gev_score": 3, "gpd_score": 2, "gev_observed_information": 9, "gpd_observed_information": 4,
    "gpd_profile_log_likelihood": 2, "gpd_shape_profile_interval": 2,
    "gev_return_level_interval": 2, "gpd_return_level_interval": 2,
}
UNITS = {
    "x": "data unit", "loc": "data unit", "scale": "data unit", "threshold": "data unit",
    "level": "data unit", "data": "data unit", "p": "no unit", "shape": "no unit",
    "period": "no unit", "rate": "no unit", "z": "no unit", "critical": "no unit",
    "blocks": "no unit", "r": "count", "k": "count", "run": "count", "cov": "covariance",
}
RESULT_UNITS = (
    ("in log inverse data units", "log(1 / data unit)"),
    ("in inverse data units", "1 / data unit"),
    ("in squared data units", "data unit squared"),
    ("in data units", "data unit"),
    ("probability", "no unit (probability)"),
)
RESULT_TEXT = {
    "sample_l_moments": "`LMoments`: `l1`, `l2`, `l3` (data unit), `t3` (no unit)",
    "gev_l_moments": "`LMoments`: `l1`, `l2`, `l3` (data unit), `t3` (no unit)",
    "gpd_l_moments": "`LMoments`: `l1`, `l2`, `l3` (data unit), `t3` (no unit)",
    "gev_fit_pwm": "`Params`: `loc`, `scale` (data unit), `shape` (no unit)",
    "gev_fit_mle": "`Params`: `loc`, `scale` (data unit), `shape` (no unit)",
    "gpd_fit_pwm": "`Params`: `loc`, `scale` (data unit), `shape` (no unit)",
    "gpd_fit_mle": "`Params`: `loc`, `scale` (data unit), `shape` (no unit)",
    "gev_return_level_gradient": "array `loc`, `scale`, `shape`: no unit, no unit, data unit",
    "gpd_return_level_gradient": "array `rate`, `scale`, `shape`: data unit, no unit, data unit",
    "gev_return_level_variance": "variance (data unit squared)",
    "gpd_return_level_variance": "variance (data unit squared)",
    "gev_score": "list of 3 numbers: `loc`, `scale`, `shape` (log(1 / data unit) per unit)",
    "gpd_score": "list of 2 numbers: `scale`, `shape` (log(1 / data unit) per unit)",
    "gev_observed_information": "list of 9 numbers, row by row (no unit for the curve)",
    "gpd_observed_information": "list of 4 numbers, row by row (no unit for the curve)",
    "gpd_profile_log_likelihood": "list of 2 numbers: `scale` (data unit), log-likelihood (no unit)",
    "gpd_shape_profile_interval": "list of 2 numbers: lower and upper `shape` (no unit)",
    "gev_return_level_interval": "list of 2 numbers: lower and upper level (data unit)",
    "gpd_return_level_interval": "list of 2 numbers: lower and upper level (data unit)",
    "runs_cluster_count": "number of clusters (count)",
    "mean_excess": "average excess (data unit)",
    "gpd_mean_excess": "average excess (data unit)",
}
SIGNATURE = {"double": "float", "float": "float", "size_t": "int"}


@dataclasses.dataclass
class Param:
    """One C parameter."""

    ctype: str
    name: str


@dataclasses.dataclass
class Func:
    """One C function of the headers."""

    name: str
    ret: str
    params: list[Param]
    doc: str

    @property
    def base(self) -> str:
        """Return the name without the prefix."""
        return self.name[len(PREFIX):]

    @property
    def stem(self) -> str:
        """Return the base name without the f32, u and propagate suffixes."""
        text = self.base
        while SUFFIX.search(text) and text not in SPECIAL:
            text = SUFFIX.sub("", text)
        return text

    @property
    def form(self) -> str:
        """Return plain, u or propagate."""
        if self.base.endswith("_propagate"):
            return "propagate"
        return "u" if self.base.endswith("_u") else "plain"

    @property
    def narrow(self) -> bool:
        """Return true for the float form."""
        return "_f32" in self.base

    def line(self) -> str:
        """Return the declaration as one C line."""
        args = ", ".join(f"{p.ctype}{'' if p.ctype.endswith('*') else ' '}{p.name}"
                         for p in self.params)
        return f"{self.ret}{self.name}({args});"


def camel(text: str, first_upper: bool = False) -> str:  # noqa: FBT001, FBT002
    """Return snake_case text as camelCase (or PascalCase)."""
    parts = text.split("_")
    head = parts[0].capitalize() if first_upper else parts[0]
    return head + "".join(p.capitalize() for p in parts[1:])


def parse_params(text: str) -> list[Param]:
    """Return the parameters of a C declaration."""
    if text.strip() in ("", "void"):
        return []
    found = []
    for argument in text.split(", "):
        match = re.match(r"^(.*?)(\w+)$", argument.strip())
        if match is None:
            message = f"bad parameter: {argument}"
            raise SystemExit(message)
        found.append(Param(match.group(1).strip(), match.group(2)))
    return found


def parse_header(text: str) -> list[Func]:
    """Return the functions of a header, in file order."""
    funcs: list[Func] = []
    doc = ""
    for line in text.splitlines():
        comment = COMMENT.match(line)
        if comment and not comment.group(1).startswith(("BEGIN", "END")):
            doc = comment.group(1)
        match = DECL.match(line)
        if match:
            ret = match.group(1)
            funcs.append(Func(match.group(2), ret, parse_params(match.group(3)), doc))
    return funcs


def load() -> tuple[list[Func], str]:
    """Return all functions and the text of both headers."""
    funcs: list[Func] = []
    texts = []
    for header in HEADERS:
        text = (ROOT / header).read_text(encoding="utf-8")
        texts.append(text)
        funcs.extend(parse_header(text))
    docs = {f.stem: f.doc for f in funcs if f.doc}
    for f in funcs:
        f.doc = docs.get(f.stem, "") if not f.doc else f.doc
    return funcs, "\n".join(texts)


def declarations(funcs: list[Func], text: str) -> str:
    """Return the text of declarations.h: each type once, then each function once."""
    out = ["/* DO NOT EDIT: made by tools/gen_php.py from the C headers. */"]
    seen: set[str] = set()
    for match in re.finditer(r"^typedef struct \{.*\} (\w+);$", text, re.MULTILINE):
        if match.group(1) not in seen:
            seen.add(match.group(1))
            out.append(match.group(0))
    out.extend(f.line() for f in funcs)
    return "\n".join(out) + "\n"


def base_type(ctype: str) -> str:
    """Return the C type without const and the pointer star."""
    return ctype.replace("const ", "").replace("*", "").strip()


def count_inputs(funcs: list[Func], f: Func) -> int:
    """Return the number of measured inputs of the call that f belongs to."""
    for g in funcs:
        if g.stem == f.stem and g.form == "u" and g.narrow == f.narrow:
            return sum(1 for p in g.params if p.ctype.startswith("rm_measured") and "*" not in
                       p.ctype)
    return 0


def prepare_input(p: Param, n_in: int) -> tuple[str, list[str], str]:
    """Return the PHP parameter, the preparation lines and the C argument of one input."""
    var = "$" + camel(p.name)
    if p.ctype in SIGNATURE:
        lines = [f"Support::count({var}, '{camel(p.name)}');"] if p.ctype == "size_t" else []
        return f"{SIGNATURE[p.ctype]} {var}", lines, var
    if p.ctype.startswith("rm_measured"):
        lines = [f"{var}C = Support::measured($ffi, '{p.ctype}', {var});"]
        return f"Measured {var}", lines, f"{var}C"
    ctype = base_type(p.ctype)
    exact = {"cov": 9, "value": n_in, "std_dev": n_in}.get(p.name)
    if p.name == "correlation":
        lines = [f"{var}C = Support::matrix($ffi, '{ctype}', {var}, {n_in});"]
        return f"?array {var} = null", lines, f"{var}C"
    lines = [f"{var}C = Support::array($ffi, '{ctype}', {var}, '{camel(p.name)}', "
             f"{'null' if exact is None else exact});"]
    if p.name == "data":
        lines.insert(0, f"$dataLen = count({var});")
    return f"array {var}", lines, f"{var}C"


def out_type(f: Func, p: Param) -> str:
    """Return the FFI type text of an output buffer."""
    if p.name == "out_grad":
        return f"{base_type(p.ctype)}[{{GRAD}}]"
    size = ARRAY_OUT.get(f.stem, 1) if p.name == "out" and f.form == "plain" else 1
    if p.ctype.startswith("rm_extreme_params") or p.ctype.startswith("rm_extreme_l_moments"):
        size = 1
    return f"{base_type(p.ctype)}[{size}]"


def result_of(f: Func, outs: list[Param]) -> tuple[str, str]:
    """Return the PHP return type and the return expression."""
    first = outs[0]
    kind = base_type(first.ctype)
    items = [p for p in outs if p.name != "out_grad"]
    grad = any(p.name == "out_grad" for p in outs)
    if grad:
        values = ", ".join(f"Support::measuredOut(${camel(p.name)}[0])" for p in items)
        return "Propagation", (f"return new Propagation([{values}], "
                               f"Support::list($outGrad, {len(items)} * {{N}}));")
    if kind.startswith("rm_measured_out"):
        if len(items) == 1:
            return "MeasuredOut", "return Support::measuredOut($out[0]);"
        pairs = ", ".join(f"'{p.name[4:]}' => Support::measuredOut(${camel(p.name)}[0])"
                          for p in items)
        return "array", f"return [{pairs}];"
    if kind == "rm_extreme_l_moments" or kind == "rm_extreme_l_moments_f32":
        return "LMoments", "return Support::lMoments($out[0]);"
    if kind.startswith("rm_extreme_params"):
        return "Params", "return Support::params($out[0]);"
    if len(items) > 1:
        pairs = ", ".join(f"'{p.name[4:]}' => ${camel(p.name)}[0]" for p in items)
        return "array", f"return [{pairs}];"
    size = ARRAY_OUT.get(f.stem, 1) if f.form == "plain" else 1
    if size > 1:
        return "array", f"return Support::list($out, {size});"
    return ("int" if kind == "size_t" else "float"), "return $out[0];"


def method(funcs: list[Func], f: Func) -> str:
    """Return the PHP static method of one C function."""
    n_in = count_inputs(funcs, f)
    sig, prep, args, outs = [], [], [], []
    for p in f.params:
        if p.name == "detail":
            args.append("$detail")
        elif p.name == "data_len":
            args.append("$dataLen")
        elif p.name.startswith("out"):
            outs.append(p)
            args.append("$" + camel(p.name))
        else:
            decl, lines, arg = prepare_input(p, n_in)
            sig.append(decl)
            prep.extend(lines)
            args.append(arg)
    ret_type, ret_expr = result_of(f, outs)
    ret_expr = ret_expr.replace("{N}", str(n_in))
    body = ["$ffi = Support::ffi();"]
    body.extend(prep)
    grad = (len(outs) - 1) * n_in
    for p in outs:
        text = out_type(f, p).replace("{GRAD}", str(grad))
        body.append(f"${camel(p.name)} = $ffi->new('{text}');")
    body.append("$detail = Support::detail($ffi);")
    body.append(f"Support::check($ffi->{f.name}({', '.join(args)}), $detail);")
    body.append(ret_expr)
    name = camel(f.base)
    head = [f"    /** {php_doc(f)} */",
            f"    public static function {name}({', '.join(sig)}): {ret_type}", "    {"]
    return "\n".join([*head, *(f"        {line}" for line in body), "    }"])


def php_doc(f: Func) -> str:
    """Return the one-line doc comment of a method."""
    text = f.doc or f"The {f.stem.replace('_', ' ')} result."
    suffix = {"u": " Measured inputs: value and std_dev for each input.",
              "propagate": " Arrays of values and std_dev; the gradient is a flat list."}
    return text + suffix.get(f.form, "") + (" Float form." if f.narrow else "")


SPECIAL_METHODS = """\
    /** The version of the C library. */
    public static function version(): string
    {
        return Support::ffi()->rm_extreme_version();
    }

    /** The kind of a status code that a C call returned. */
    public static function errorKind(int $code): ErrorKind
    {
        return ErrorKind::fromCode(Support::ffi()->rm_extreme_error_kind($code));
    }

    /** The static name of the kind of a status code. */
    public static function errorKindName(int $code): string
    {
        return Support::ffi()->rm_extreme_error_kind_name($code);
    }

    /** The static text of a note code of a measured result. */
    public static function noteText(int $note): string
    {
        return Support::ffi()->rm_extreme_note_text($note);
    }
"""


def wrapper(funcs: list[Func]) -> str:
    """Return the text of Extreme.php."""
    head = ["<?php", "// DO NOT EDIT: made by tools/gen_php.py from the C headers.",
            "declare(strict_types=1);", "", "namespace RiceMath\\Extreme;", "",
            "/** Static methods for every function of the C library. */", "final class Extreme",
            "{", "    private function __construct()", "    {", "    }", ""]
    body = ["\n" + SPECIAL_METHODS]
    body.extend(method(funcs, f) + "\n" for f in funcs if f.base not in SPECIAL)
    return "\n".join(head) + "\n".join(body) + "}\n"


def units_of(f: Func) -> str:
    """Return the input list with units of a function for the table."""
    parts = []
    for p in f.params:
        if p.name in ("detail", "data_len") or p.name.startswith("out"):
            continue
        unit = UNITS.get(p.name, "no unit")
        parts.append(f"`{camel(p.name)}` ({unit})")
    return ", ".join(parts)


def result_unit(f: Func) -> str:
    """Return the result text with unit of a function for the table."""
    if f.stem in RESULT_TEXT:
        return RESULT_TEXT[f.stem]
    for key, unit in RESULT_UNITS:
        if key in f.doc:
            return f"number ({unit})"
    return "number (no unit)"


def table(funcs: list[Func]) -> str:
    """Return the function table of the page."""
    rows = ["| Function | Forms | Inputs | Result |", "| --- | --- | --- | --- |"]
    stems: dict[str, list[Func]] = {}
    for f in funcs:
        if f.base not in SPECIAL:
            stems.setdefault(f.stem, []).append(f)
    for stem, group in stems.items():
        plain = next((g for g in group if g.form == "plain" and not g.narrow), group[0])
        forms = ", ".join(f"`{camel(g.base)}`" for g in group)
        rows.append(f"| `{camel(stem)}` | {forms} | {units_of(plain)} | {result_unit(plain)} |")
    return "\n".join(rows)


def functions_md() -> dict[str, str]:
    """Return the text of each ### section of functions.md, by header."""
    text = (ROOT / FUNCTIONS_MD).read_text(encoding="utf-8")
    sections: dict[str, str] = {}
    key, buf = None, []
    for line in [*text.splitlines(), "### end"]:
        match = re.match(r"###\s+(.*)", line)
        if match:
            if key is not None:
                sections[key] = "\n".join(buf)
            key, buf = match.group(1).strip(), []
        else:
            buf.append(line)
    return sections


def reference(funcs: list[Func]) -> str:
    """Return the reference sections: the words of functions.md for each function."""
    sections = functions_md()
    names = {f.base: camel(f.base) for f in funcs}
    out = []
    for header, body in sections.items():
        if header not in names:
            continue
        keep = []
        for block in re.split(r"\n\s*\n", body.strip()):
            if re.match(r"\*\*(In plain words|Inputs|Result|It fails when):\*\*", block):
                keep.append(block.strip())
        if keep:
            out.append(f"### {names[header]}\n\n" + "\n\n".join(keep))
    return "\n\n".join(out)


def replace_block(text: str, begin: str, end: str, block: str) -> str:
    """Return text with the lines between two marker comments replaced."""
    start = text.index(begin) + len(begin)
    stop = text.index(end)
    return text[:start] + "\n\n" + block + "\n\n" + text[stop:]


def page(funcs: list[Func]) -> str:
    """Return the page text with both generated blocks made again."""
    text = (ROOT / PAGE).read_text(encoding="utf-8")
    text = replace_block(text, TABLE_BEGIN, TABLE_END, table(funcs))
    return replace_block(text, REF_BEGIN, REF_END, reference(funcs))


def outputs(funcs: list[Func], text: str) -> dict[str, str]:
    """Return the text of each generated file, by path."""
    result = {DECL_OUT: declarations(funcs, text), WRAP_OUT: wrapper(funcs)}
    if (ROOT / PAGE).is_file() and TABLE_BEGIN in (ROOT / PAGE).read_text(encoding="utf-8"):
        result[PAGE] = page(funcs)
    return result


def main() -> int:
    """Write the generated files, or with --check compare them."""
    funcs, text = load()
    status = 0
    for rel, content in outputs(funcs, text).items():
        path = ROOT / rel
        if "--check" in sys.argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != content:
                sys.stderr.write(f"gen_php: {rel} is not equal to the headers (run gen_php.py)\n")
                status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main())
