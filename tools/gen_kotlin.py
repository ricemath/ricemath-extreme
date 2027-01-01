"""Write the Kotlin wrapper files and the function table of the Kotlin page.

Run: python3 -I tools/gen_kotlin.py [--check]. The input is the Java source of the Java package,
the two C headers and docs/pages/functions.md. With --check, a difference is an error.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA_DIR = ROOT / "java/src/main/java/com/ricemath/extreme"
KT_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/extreme/kotlin"
HEADERS = ("capi/include/ricemath_extreme.h", "capi/include/ricemath_extreme_uncertain.h")
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
PACKAGE = "com.ricemath.extreme.kotlin"
JAVA_PACKAGE = "com.ricemath.extreme"
KOTLIN_TYPES = {
    "double": "Double", "float": "Float", "double[]": "DoubleArray", "float[]": "FloatArray",
    "long": "Long", "int": "Int", "String": "String", "double[][]": "Array<DoubleArray>?",
    "ExtremeException.Kind": "ErrorKind", "boolean": "Boolean",
}
DEFAULTS = {"loc": ("0.0", "0f"), "scale": ("1.0", "1f"), "shape": ("0.0", "0f")}
RESERVED = {"in", "is", "as", "fun", "val", "var", "when", "object", "class", "typeof", "null"}
SIGNATURE = re.compile(r"^ {4}public static (\S+) (\w+)\((.*?)\)\s*(?:throws \w+\s*)?\{")
LABEL = re.compile(r"\*\*([A-Za-z ]+):\*\*")
ALIASES = (
    ("Params", "Extreme.Params", "Location, scale and shape of a fitted curve."),
    ("ParamsF32", "Extreme.ParamsF32", "Location, scale and shape of a float fit."),
    ("LMoments", "Extreme.LMoments", "The four L-moment fields `l1`, `l2`, `l3` and `t3`."),
    ("LMomentsF32", "Extreme.LMomentsF32", "The four L-moment fields in float precision."),
    ("Measured", "Measured", "A value with a standard deviation."),
    ("Propagation", "Propagation", "A result with a standard deviation, gradients and notes."),
    ("ExtremeException", "ExtremeException", "The error of a rejected call."),
    ("ErrorKind", "ExtremeException.Kind", "The kind of an error."),
)


@dataclass
class Method:
    """One public static method of the Java class with its Javadoc."""

    name: str
    returns: str
    params: list[tuple[str, str]]
    doc: list[str] = field(default_factory=list)

    @property
    def types(self) -> tuple[str, ...]:
        """Return the Java parameter types."""
        return tuple(t for t, _ in self.params)

    @property
    def narrow(self) -> bool:
        """Return True when the method uses the float number type."""
        return any(t.startswith("float") for t in self.types) or self.returns.startswith(
            ("float", "ParamsF32", "LMomentsF32"))

    @property
    def measured(self) -> bool:
        """Return True for a Measured overload."""
        return bool(self.params) and self.params[0][0] == "Measured"

    @property
    def plain(self) -> bool:
        """Return True for a call that takes numbers or arrays and returns no Propagation."""
        return not self.measured and self.returns != "Propagation"


def camel(snake: str) -> str:
    """Return a snake_case name in camelCase."""
    first, *rest = snake.split("_")
    return first + "".join(p[:1].upper() + p[1:] for p in rest)


def snake(name: str) -> str:
    """Return a camelCase name in snake_case."""
    return re.sub(r"([A-Z])", r"_\1", name).lower()


def read_methods() -> list[Method]:
    """Return the public static methods of Extreme.java in file order."""
    lines = (JAVA_DIR / "Extreme.java").read_text(encoding="utf-8").splitlines()
    methods: list[Method] = []
    doc: list[str] = []
    in_doc = False
    for line in lines:
        text = line.strip()
        if text.startswith("/**"):
            in_doc, doc = True, []
        if in_doc:
            doc.append(text)
            in_doc = not text.endswith("*/")
            continue
        found = SIGNATURE.match(line)
        if found:
            raw = [p.strip().rsplit(" ", 1) for p in found.group(3).split(",") if p.strip()]
            params = [(p[0], p[1]) for p in raw]
            methods.append(Method(found.group(2), found.group(1), params, doc))
        doc = []
    return methods


def keep_methods(methods: list[Method]) -> list[Method]:
    """Return the methods without an overload that another overload makes redundant."""
    keys = {(m.name, m.types) for m in methods}
    return [m for m in methods if (m.name, (*m.types, "double[][]")) not in keys]


def kdoc(lines: list[str], indent: str) -> list[str]:
    """Return KDoc lines made from the lines of a Javadoc comment."""
    body = []
    for raw in lines:
        text = re.sub(r"^(/\*\*|\*/|\*)\s?", "", raw).replace("*/", "").strip()
        body.append(text)
    while body and not body[-1]:
        body.pop()
    while body and not body[0]:
        body.pop(0)
    out = [f"{indent}/**"]
    out.extend(f"{indent} * {t}".rstrip() for t in body)
    out.append(f"{indent} */")
    return out


def param_text(method: Method, index: int) -> str:
    """Return the Kotlin text of one parameter."""
    jtype, name = method.params[index]
    name = f"`{name}`" if name in RESERVED else name
    text = f"{name}: {KOTLIN_TYPES.get(jtype, jtype)}"
    if name == "correlation":
        return text + " = null"
    if name in DEFAULTS and jtype in ("double", "float"):
        return text + " = " + DEFAULTS[name][jtype == "float"]
    return text


def kotlin_call(method: Method) -> str:
    """Return the Kotlin source of one wrapper function."""
    names = [f"`{n}`" if n in RESERVED else n for _, n in method.params]
    ret = KOTLIN_TYPES.get(method.returns, method.returns)
    params = ", ".join(param_text(method, i) for i in range(len(method.params)))
    head = f"    @JvmStatic\n    fun {method.name}({params}): {ret} ="
    call = f"JavaExtreme.{method.name}({', '.join(names)})"
    one = f"{head} {call}"
    last = one.splitlines()[-1]
    body = one if len(last) <= 100 else f"{head}\n        {call}"
    return "\n".join([*kdoc(method.doc, "    "), body])


def generated(text: str) -> str:
    """Return a source file with the DO NOT EDIT header."""
    head = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
    return head + "// Run: python3 -I tools/gen_kotlin.py\n\n" + text


def extreme_file(methods: list[Method]) -> str:
    """Return the text of Extreme.kt."""
    out = [f"package {PACKAGE}", "", f"import {JAVA_PACKAGE}.Extreme as JavaExtreme", "",
           "/** Extreme value statistics through the Java package. Each function calls the Java",
           " * method of the same name; this layer adds names, default arguments and docs only.",
           " * Shape is xi: positive shapes have heavy upper tails. */",
           "object Extreme {"]
    out.extend(("\n\n".join(kotlin_call(m) for m in keep_methods(methods)), "}"))
    return generated("\n".join(out) + "\n")


def types_file() -> str:
    """Return the text of Types.kt."""
    out = [f"package {PACKAGE}", ""]
    for name, target, text in ALIASES:
        out += [f"/** {text} */", f"typealias {name} = {JAVA_PACKAGE}.{target}", ""]
    return generated("\n".join(out))


def header_names() -> list[str]:
    """Return the C function names of both headers, without the rm_extreme_ prefix."""
    names: list[str] = []
    for header in HEADERS:
        text = (ROOT / header).read_text(encoding="utf-8")
        names += re.findall(r"(?:int32_t |const char \*)rm_extreme_(\w+)\(", text)
    return names


def has_wrapper(name: str, methods: list[Method]) -> bool:
    """Return True when a Java method exists for the C function `name`."""
    narrow = "_f32" in name
    base = name.replace("_f32", "")
    kind = "u" if base.endswith("_u") else "propagate" if base.endswith("_propagate") else ""
    if kind:
        base = base.rsplit("_", 1)[0]
    java = camel(base) + ("Propagate" if kind == "propagate" else "")
    if kind and narrow:
        return False
    return any(m.name == java and m.narrow == narrow and (m.measured or kind != "u")
               for m in methods if kind != "u" or m.measured)


def not_here(methods: list[Method]) -> str:
    """Return the text of not-in-this-package.tsv."""
    rows = []
    for name in header_names():
        if has_wrapper(name, methods):
            continue
        if "_f32" in name and name.endswith(("_u", "_propagate")):
            why = "The Java package has no float form of a Measured call."
        elif name.endswith(("_ratio", "_i64")):
            why = "The forms of this language come with its own task."
        else:
            why = "The Java package has no method for this function."
        rows.append(f"rm_extreme_{name}\t{why}")
    return "".join(f"{r}\n" for r in rows)


def read_reference() -> dict[str, dict[str, str]]:
    """Return the labelled blocks of each ### section of docs/pages/functions.md."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    out: dict[str, dict[str, str]] = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        title, _, body = part.partition("\n")
        blocks: dict[str, str] = {}
        for block in re.split(r"\n\n(?=\*\*)", body.strip("\n")):
            found = LABEL.match(block)
            if found:
                blocks.setdefault(found.group(1), block.split("\n\n## ")[0].strip())
        out[title.strip()] = blocks
    return out


def unit_of(text: str) -> str:
    """Return a unit word for a parameter text."""
    if "data unit" in text:
        return "data unit"
    return "no unit" if "unitless" in text or "no unit" in text else "see the section"


def row_inputs(method: Method, blocks: dict[str, str]) -> str:
    """Return the Inputs cell of a table row."""
    units = dict(re.findall(r"^- `(\w+)` \(([^)]*)\)", blocks.get("Inputs", ""), re.MULTILINE))
    cells = []
    for _, name in method.params:
        text = next((s for s in method.doc if s.startswith(f"* @param {name} ")), "")
        cells.append(f"{name} ({units.get(name) or unit_of(text)})")
    return ", ".join(cells) if cells else "none"


def row_result(method: Method, blocks: dict[str, str]) -> str:
    """Return the Result cell of a table row."""
    if "Result" in blocks:
        first = blocks["Result"].split(":**", 1)[1].strip().split(". ")[0].rstrip(".")
        return first.replace("|", "/")
    ret = next((s for s in method.doc if s.startswith("* @return")), "")
    return ret.replace("* @return", "").strip() or method.returns


def signature_text(method: Method) -> str:
    """Return the Kotlin signature text of a method."""
    params = ", ".join(param_text(method, i) for i in range(len(method.params)))
    return f"fun {method.name}({params}): {KOTLIN_TYPES.get(method.returns, method.returns)}"


def group_methods(methods: list[Method]) -> dict[str, list[Method]]:
    """Group the kept methods by the name of the plain function."""
    groups: dict[str, list[Method]] = {}
    for method in keep_methods(methods):
        name = method.name.removesuffix("Propagate")
        groups.setdefault(name, []).append(method)
    return groups


def forms_text(group: list[Method]) -> str:
    """Return the Forms cell of a table row."""
    forms = []
    if any(m.plain and not m.narrow for m in group):
        forms.append("Double")
    if any(m.plain and m.narrow for m in group):
        forms.append("Float")
    if any(m.measured for m in group):
        forms.append("Measured")
    if any(m.name.endswith("Propagate") for m in group):
        forms.append("Propagate")
    return ", ".join(forms)


def section_text(name: str, group: list[Method], blocks: dict[str, str]) -> str:
    """Return the Markdown section of one function."""
    first = next((m for m in group if m.plain and not m.narrow), group[0])
    sigs = [signature_text(first)]
    sigs += [signature_text(m) for m in group if m is not first and (m.measured or m.narrow)
             and not (m.narrow and not m.measured)]
    out = [f"### {name}", "", "```kotlin", *sigs, "```", ""]
    lines = [s.removeprefix("* ") for s in first.doc[1:] if s and not s.startswith(("*", "@"))]
    doc = " ".join(lines)
    plain = blocks.get("In plain words") or (
        "**In plain words:** " + re.sub(r"^/\*\*\s*|\s*\*/$", "", first.doc[0]).strip() + " " + doc)
    out += [plain.strip(), ""]
    for label in ("Inputs", "Result", "It fails when"):
        if label in blocks:
            out += [blocks[label], ""]
    return "\n".join(out)


def page_block(methods: list[Method]) -> str:
    """Return the generated function table and sections of the page."""
    ref = read_reference()
    groups = group_methods(methods)
    rows = ["| Function | Inputs (unit) | Result (unit) | Forms |", "| --- | --- | --- | --- |"]
    sections = []
    for name, group in groups.items():
        blocks = ref.get(snake(name), {})
        first = next((m for m in group if m.plain and not m.narrow), group[0])
        rows.append(f"| `{name}` | {row_inputs(first, blocks)} | {row_result(first, blocks)} "
                    f"| {forms_text(group)} |")
        sections.append(section_text(name, group, blocks))
    done = {re.sub(r"[_`]", "", snake(n)) for n in groups}
    missing = [k for k, b in ref.items() if "In plain words" in b
               and re.sub(r"[_`]", "", k).lower() not in done]
    intro = [
        "The table has one line for each function. A line lists the inputs with their units",
        "and the result with its unit. The `Float` form takes `Float` and `FloatArray` and",
        "returns a float result. The `Measured` form takes a `Measured` for each input and",
        "returns a `Propagation`.",
        "The `Propagate` form takes the values and the standard deviations as arrays.",
        "",
    ]
    tail = [
        "A C function that the Java package does not have is a line in",
        "`kotlin/not-in-this-package.tsv` with the reason.",
        "",
        "The `Measured` calls and the `Propagate` calls that the C library names with the endings",
        "`_u` and `_propagate` are the `Measured` forms and the `Propagate` forms above.",
        "",
        "Not in this language: " + " ".join(missing),
    ]
    return "\n".join([BEGIN, "", *intro, *rows, "", *sections, *tail, "", END])


def page_text(methods: list[Method], current: str) -> str:
    """Return the page with the block between the markers replaced."""
    start = current.find(BEGIN)
    stop = current.find(END)
    if start < 0 or stop < 0:
        message = "kotlin/README.md has no marker comments for the function table"
        raise SystemExit(message)
    return current[:start] + page_block(methods) + current[stop + len(END):]


def outputs() -> dict[Path, str]:
    """Return each generated file and its text."""
    methods = read_methods()
    page = ROOT / "kotlin/README.md"
    return {
        KT_DIR / "Extreme.kt": extreme_file(methods),
        KT_DIR / "Types.kt": types_file(),
        ROOT / "kotlin/not-in-this-package.tsv": not_here(methods),
        page: page_text(methods, page.read_text(encoding="utf-8")),
    }


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them and return 1 on a difference."""
    check = "--check" in argv
    bad = 0
    for path, text in outputs().items():
        old = path.read_text(encoding="utf-8") if path.is_file() else None
        if check and old != text:
            print(f"gen_kotlin: {path.relative_to(ROOT)} differs (run tools/gen_kotlin.py)")
            bad = 1
        elif not check and old != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
