"""Generate the C99 API header from the deliberately restricted Rust export syntax."""

import argparse
import json
import pathlib
import re
import sys
from typing import NoReturn

ROOT = pathlib.Path(__file__).resolve().parents[1]
SOURCE = "capi/src/lib.rs"
HEADER = "capi/include/ricemath_extreme.h"
TYPES = {"i32": "int32_t", "u32": "uint32_t", "u64": "uint64_t", "f64": "double",
         "f32": "float", "usize": "size_t", "c_char": "char"}
SHAPES = {"numbers", "l_moments", "data_number", "data_params", "data_l_moments",
<<<<<<< HEAD
          "gradient", "variance", "data_count", "data_array", "data_tail",
          "data_run", "data_clusters", "interval"}
=======
          "gradient", "variance", "data_count", "data_array", "interval", "data_index",
          "data_index_count"}
>>>>>>> origin/dev-001
FIXED = {"rm_extreme_error_kind": "code: i32) -> i32",
         "rm_extreme_error_kind_name": "code: i32) -> *const c_char",
         "rm_extreme_version": ") -> *const c_char"}
COMMENT = """/*
 * Result: 0, or kind + 256 * (position + 1). Position is zero-based in
 * the C parameter list; inputs, lengths and output pointers all count.
 * The kind alone is returned when no parameter applies.
 * Kinds: 0 ok, 1 invalid_input, 2 no_value, 3 no_convergence,
 * 4 null_pointer, 5 panic, 6 unknown_error.
 * Shape is xi of Coles, as in the crate documentation.
 * x, loc, scale, thresholds, levels and return levels use the data unit;
 * probabilities, shape, return periods and rates have no unit.
 * Null data is an error even with data_len 0. An empty sample has a
 * nonnull pointer and data_len 0. The library does not sort or copy data.
 * cov holds 9 finite, symmetric values row by row, in loc, scale, shape
 * or rate, scale, shape order. A bad element gives the position of cov.
 * Gradients have one output per component, written all together or not at all.
 * Each core error name is a C parameter name; data identifies the pointer,
 * also for a bad sample element.
 * The first null pointer in parameter order gives kind 4 and its position,
 * before every other check. An error writes no single output value.
 * detail may be null; otherwise the whole struct is written: all zero on success,
 * else code, core field and reason; numbers are valid only with their set bit.
 * Each call in progress needs its own detail struct, overlapping no argument.
 * No state is stored: calls with different outputs can run at the same time.
 * Returned strings are static and must not be freed.
 */"""


def reject(number: int, line: str) -> NoReturn:
    """Stop before writing output and identify the unsupported source line."""
    sys.exit(f"{SOURCE}:{number}: unsupported or duplicate declaration: {line}")


def claim(name: str, names: set[str], number: int, line: str) -> None:
    """Reserve a C identifier in the shared ordinary-identifier namespace."""
    if name in names:
        reject(number, line)
    names.add(name)


def c_type(word: str, number: int, line: str) -> str:
    """Translate only explicitly supported Rust scalar types."""
    if word not in TYPES:
        reject(number, line)
    return TYPES[word]


def struct_lines(lines: list[str], start: int) -> tuple[int, list[str]]:
    """Read an entire repr(C) struct, rejecting unread fields and types."""
    if lines[start] != "#[repr(C)]":
        reject(start + 1, lines[start])
    index = start + 1
    while index < len(lines) and lines[index].startswith("#["):
        index += 1
    if index == len(lines):
        reject(start + 1, lines[start])
    match = re.fullmatch(r"pub struct (\w+)(<T>)? \{", lines[index])
    if not match:
        reject(index + 1, lines[index])
    name, generic = match.groups()
    name = re.sub(r"(?<!^)([A-Z])", r"_\1", name).lower()
    fields = []
    index += 1
    while index < len(lines) and lines[index] != "}":
        line = lines[index].strip()
        if not line.startswith("///"):
            field = re.fullmatch(r"pub (\w+): (\w+|\[c_char; (?:32|128)\]),", line)
            if not field:
                reject(index + 1, lines[index])
            key, word = field.groups()
            array = re.fullmatch(r"\[c_char; (\d+)\]", word)
            if array:
                fields.append(f"char {key}[{array[1]}];")
            else:
                kind = "@" if generic and word == "T" else c_type(word, index + 1, line)
                fields.append(f"{kind} {key};")
        index += 1
    if index == len(lines) or not fields:
        reject(start + 1, lines[start])
    variants = [("", "double"), ("_f32", "float")] if generic else [("", "")]
    return index, [f"typedef struct {{ {' '.join(fields).replace('@', kind)} }} {name}{end};"
                   for end, kind in variants]


def export_lines(line: str, number: int) -> list[str]:
    """Expand one complete export invocation using its documented parameter shape."""
    match = re.fullmatch(
        r'(\w+)! \{ ("(?:[^"\\]|\\.)*"), (rm_extreme_\w+), (rm_extreme_\w+), '
        r'\w+::\w+((?:, \w+)*)(; \w+(?:, \w+)*)? \}', line)
    if not match or match[1] not in SHAPES:
        reject(number, line)
    shape, doc, f64, f32, args, outputs = match.groups()
    arguments = args.removeprefix(", ").split(", ") if args else []
    if ((shape in {"gradient", "data_index", "data_index_count"}) != bool(outputs)
            or (shape == "gradient" and len(outputs[2:].split(", ")) != 3)
            or (shape in {"data_index", "data_index_count"} and "," in (outputs or ""))):
        reject(number, line)
    result = [f"/* {str(json.loads(doc)).replace('*/', '* /')} */"]
    for name, kind, suffix in ((f64, "double", ""), (f32, "float", "_f32")):
        params = [f"{kind} {arg}" for arg in arguments]
        if shape.startswith("data_"):
            count = (
                ["size_t r"] if shape == "data_count"
                else ["size_t k"] if shape == "data_tail" else []
            )
            params = [f"const {kind} *data", "size_t data_len", *count, *params]
<<<<<<< HEAD
        if shape in {"data_run", "data_clusters"}:
            params.append("size_t run")
=======
        if shape in {"data_index", "data_index_count"}:
            params.append(f"size_t {outputs[2:]}")
>>>>>>> origin/dev-001
        if shape in {"variance", "interval"}:
            params.append(f"const {kind} *cov")
        if shape == "interval":
            params.append(f"{kind} z")
<<<<<<< HEAD
        output = "size_t" if shape == "data_clusters" else kind
=======
        output = "size_t" if shape == "data_index_count" else kind
>>>>>>> origin/dev-001
        if shape in {"l_moments", "data_l_moments", "data_params"}:
            output = "rm_extreme_" + ("params" if shape == "data_params" else "l_moments")
            output += suffix
        pointers = outputs[2:].split(", ") if shape == "gradient" else ["out"]
        params.extend(f"{output} *{pointer}" for pointer in pointers)
        params.append("rm_extreme_error_detail *detail")
        result.append(f"int32_t {name}({', '.join(params)});")
    return result


def macro_end(lines: list[str], start: int) -> int:
    """Validate each macro's exported arm and find its column-one closing brace."""
    if lines[start] not in {f"macro_rules! {shape} {{" for shape in SHAPES}:
        reject(start + 1, lines[start])
    index = start + 1
    while index < len(lines) and lines[index] != "}":
        line = lines[index]
        if line.strip() == "#[unsafe(no_mangle)]":
            signature = lines[index + 1] if index + 1 < len(lines) else ""
            args = "$($arg: $t,)+ "
            params = {"data_count": "data: *const $t, data_len: usize, r: usize, $($arg: $t,)* "
                                      "out: *mut $output, ",
                      "data_array": "data: *const $t, data_len: usize, $($arg: $t,)* "
                                    "out: *mut $t, ",
                      "numbers": args + "out: *mut $output, ",
                      "data_number": "data: *const $t, data_len: usize, $($arg: $t,)* "
                                     "out: *mut $output, ",
                      "data_index": "data: *const $t, data_len: usize, $($arg: $t,)* "
                                    "$index: usize, out: *mut $output, ",
                      "data_index_count": "",
                      "interval": args + "cov: *const $t, z: $t, out: *mut $t, ",
                      "gradient": args + "$($out: *mut $t,)+ ",
                      "variance": args + "cov: *const $t, out: *mut $t, "}
            params["data_tail"] = params["data_count"].replace("r: usize", "k: usize")
            params["data_run"] = params["data_number"].replace("out:", "run: usize, out:")
            params["data_clusters"] = params["data_run"]
            params["interval"] = params["variance"].replace("out:", "z: $t, out:")
            shape = lines[start].split()[1]
            expected = params.get(shape, "") + "detail: *mut RmExtremeErrorDetail) -> i32 {"
            if signature.strip() != 'pub unsafe extern "C" fn $f(' + expected:
                reject(index + 2, signature)
        for word in re.findall(r"\b(?:f\d+|Rm\w+)\b", line.split("//", 1)[0]):
            if word not in {"RmExtremeParams", "RmExtremeLMoments", "RmExtremeErrorDetail"}:
                c_type(word, index + 1, line)
        index += 1
    if index == len(lines):
        reject(start + 1, lines[start])
    return index


def fixed_line(signature: str, number: int) -> tuple[str, str]:
    """Validate a fixed export signature and return its C declaration."""
    match = re.fullmatch(r'pub extern "C" fn (\w+)\((.*) \{', signature)
    if not match or match[1] not in FIXED or match[2] != FIXED[match[1]]:
        reject(number, signature)
    name = match[1]
    params = "int32_t code" if name != "rm_extreme_version" else "void"
    kind = "int32_t " if name == "rm_extreme_error_kind" else "const char *"
    return name, f"{kind}{name}({params});"


def claim_lines(items: list[str], names: set[str], number: int, line: str) -> None:
    """Reserve the names from C typedefs or function declarations."""
    for item in items:
        claim(item.split("(", 1)[0].split()[-1].strip("*;"), names, number, line)


def declarations(lines: list[str]) -> tuple[list[str], list[str], list[str]]:
    """Collect constants, typedefs and all exports, failing closed on unfamiliar forms."""
    constants, structs, exports = [], [], []
    names: set[str] = set()
    fixed: dict[str, str] = {}
    index = 0
    while index < len(lines):
        line, number = lines[index], index + 1
        if line.startswith("pub const RM_"):
            match = re.fullmatch(r"pub const (RM_\w+): (i32|u32) = (-?\d+);", line)
            if not match:
                reject(number, line)
            claim(match[1], names, number, line)
            constants.append(f"#define {match[1]} {match[3]}{'u' if match[2] == 'u32' else ''}")
        elif line.startswith("#[repr(C)]"):
            index, found = struct_lines(lines, index)
            claim_lines(found, names, number, line)
            structs.extend(found)
        elif line.startswith("macro_rules!"):
            index = macro_end(lines, index)
        elif re.match(r"\w+(?:::\w+)*\s*!", line):
            found = export_lines(line, number)
            claim_lines(found[1:], names, number, line)
            exports.extend(found)
        elif line.strip() == "#[unsafe(no_mangle)]":
            index += 1
            signature = lines[index] if index < len(lines) else ""
            name, declaration = fixed_line(signature, number)
            claim(name, names, number, signature)
            fixed[name] = declaration
        index += 1
    if fixed.keys() != FIXED.keys():
        reject(len(lines), f"missing fixed functions: {', '.join(FIXED.keys() - fixed.keys())}")
    return constants, structs, [*fixed.values(), *exports]


def main() -> None:
    """Write the header, or check it without modifying any file."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    options = parser.parse_args()
    source = (ROOT / SOURCE).read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
    constants, structs, exports = declarations(source.splitlines())
    text = "\n".join([
        "/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
        "#ifndef RICEMATH_EXTREME_H", "#define RICEMATH_EXTREME_H",
        "#include <stddef.h>", "#include <stdint.h>", "#ifdef __cplusplus",
        'extern "C" {', "#endif", COMMENT, *constants, *structs, *exports,
        "#ifdef __cplusplus", "}", "#endif", "#endif", "",
    ])
    header = ROOT / HEADER
    if options.check:
        if not header.is_file() or header.read_text(encoding="utf-8") != text:
            sys.exit(f"{HEADER}: missing or not current; run python3 -I tools/gen_capi.py")
    else:
        header.parent.mkdir(parents=True, exist_ok=True)
        header.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
