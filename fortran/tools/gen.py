"""Write the Fortran module and the replay dispatcher from the C header.

Run from anywhere: python3 -I fortran/tools/gen.py [--check]. Standard library only.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
ARRAYS = {
    "gev_score": (3,), "gpd_score": (2,), "gev_observed_information": (3, 3),
    "gpd_observed_information": (2, 2), "gpd_profile_log_likelihood": (2,),
    "gpd_shape_profile_interval": (2,), "gev_return_level_interval": (2,),
    "gpd_return_level_interval": (2,),
}
STRUCTS = {
    "rm_extreme_params": ("params", "double", "loc scale shape"),
    "rm_extreme_params_f32": ("params_f32", "float", "loc scale shape"),
    "rm_extreme_l_moments": ("l_moments", "double", "l1 l2 l3 t3"),
    "rm_extreme_l_moments_f32": ("l_moments_f32", "float", "l1 l2 l3 t3"),
}
KIND = {"double": "real(c_double)", "float": "real(c_float)", "size_t": "integer(c_size_t)"}
FORMS_BEGIN = "<!-- BEGIN GENERATED number forms: fortran/tools/gen.py -->"
FORMS_END = "<!-- END GENERATED number forms -->"


def wrap(line: str) -> str:
    """Break a long free-form Fortran line at commas or blanks. A comment stays whole."""
    if line.lstrip().startswith("!"):
        return line
    out = []
    indent = " " * (len(line) - len(line.lstrip()) + 4)
    while len(line) > 100:
        cut = max(line.rfind(", ", 0, 98) + 1, 0) or line.rfind(" ", 0, 98)
        out.append(line[:cut].rstrip() + " &")
        line = indent + line[cut:].lstrip()
    return "\n".join([*out, line])


def functions() -> list[tuple[str, str, list[tuple[str, str, bool, bool]]]]:
    """Return (comment, name, [(C type, name, is pointer, is const)]) of each function."""
    header = (ROOT / "capi/include/ricemath_extreme.h").read_text(encoding="utf-8")
    found = []
    pattern = (r"(?:/\* ([^\n]*?) \*/\n)?int32_t rm_extreme_(\w+)"
               r"\(([^)]*rm_extreme_error_detail \*detail)\);")
    comment = ""
    for match in re.finditer(pattern, header):
        comment = match[1] or comment
        params = []
        for text in match[3].split(", ")[:-1]:
            param = re.fullmatch(r"(const )?(\w+) (\*?)(\w+)", text)
            if not param:
                raise SystemExit("gen.py: unknown parameter: " + text)
            params.append((param[2], param[4], bool(param[3]), bool(param[1])))
        found.append((comment, match[2], params))
    return found


def base(name: str) -> str:
    """Return the name without the f32 suffix."""
    return name.removesuffix("_f32")


def number_form(name: str, known: set[str]) -> bool:
    """Exclude a ratio or integer form only when its plain function exists."""
    return any(name.endswith(suffix) and name.removesuffix(suffix) in known
               for suffix in ("_ratio", "_i64"))


def number_forms_page(excluded: list[str]) -> str:
    """Record every excluded C name and its reason in the page."""
    page = (ROOT / "fortran/README.md").read_text(encoding="utf-8")
    block = "\n".join([
        FORMS_BEGIN,
        "## Number types",
        "",
        "The plain and `_f32` procedures use `real(c_double)` and `real(c_float)`.",
        ("The following C functions are not in this module: the forms of this language "
         "come with its own task."),
        "",
        *(f"- `rm_extreme_{name}`" for name in excluded),
        FORMS_END,
    ])
    if FORMS_BEGIN in page:
        before, rest = page.split(FORMS_BEGIN, 1)
        _, after = rest.split(FORMS_END, 1)
        return before + block + after
    return page.replace("## Release notes", block + "\n\n## Release notes", 1)


def output_lines(name: str, ctype: str, arg: str, kind: str) -> tuple[str, str]:
    """Return the declaration and the initialisation of one output argument."""
    struct = STRUCTS.get(ctype)
    dims = ARRAYS.get(base(name)) if arg == "out" else None
    shape_text = "(" + ", ".join(map(str, dims)) + ")" if dims else ""
    declaration = f"{kind}, intent(out) :: {arg}{shape_text}"
    if struct:
        real = KIND[struct[1]]
        nan = f"ieee_value(0.0_{real[5:-1]}, ieee_quiet_nan)"
        nans = ", ".join([nan] * len(struct[2].split()))
        return declaration, f"{arg} = {struct[0]}({nans})"
    if ctype == "size_t":
        return declaration, f"{arg} = 0_c_size_t"
    return declaration, f"{arg} = ieee_value(0.0_{kind[5:-1]}, ieee_quiet_nan)"


def wrapper(comment: str, name: str, params: list) -> tuple[str, str]:
    """Return the interface block and the public subroutine of one function."""
    decl, cdecl, names, call, init = [], [], [], [], []
    for ctype, arg, pointer, const in params:
        cdims = "(*)" if arg in ("data", "cov") or (arg == "out" and base(name) in ARRAYS) else ""
        if arg == "data_len":
            cdecl.append("integer(c_size_t), value :: data_len")
            call.append("size(data, kind=c_size_t)")
            continue
        names.append(arg)
        struct = STRUCTS.get(ctype)
        kind = f"type({struct[0]})" if struct else KIND[ctype]
        if not pointer:
            cdecl.append(f"{kind}, value :: {arg}")
            if ctype == "size_t":
                decl.append(f"integer, intent(in) :: {arg}")
                call.append(f"int({arg}, c_size_t)")
            else:
                decl.append(f"{kind}, intent(in) :: {arg}")
                call.append(arg)
            continue
        intent = "in" if const else "inout"
        cdecl.append(f"{kind}, intent({intent}) :: {arg}{cdims}")
        call.append(arg)
        if arg == "data":
            decl.append(f"{kind}, intent(in) :: data(:)")
        elif arg == "cov":
            decl.append(f"{kind}, intent(in) :: cov(3, 3)")
            call[-1] = "reshape(transpose(cov), [9])"
        else:
            out_decl, out_init = output_lines(name, ctype, arg, kind)
            decl.append(out_decl)
            init.append(out_init)
    for position, (ctype, arg, pointer, _) in enumerate(params):
        if ctype == "size_t" and not pointer and arg != "data_len":
            code = f"rm_invalid_input + 256 * {position + 1}"
            init += [f"if ({arg} < 0) then",
                     f"  call reject({code}, '{arg}', status, detail)",
                     "  return", "end if"]
    cnames = [p[1] for p in params] + ["detail"]
    interface = [
        f"    function c_{name}({', '.join(cnames)}) result(code) &",
        f"        bind(c, name='rm_extreme_{name}')",
        "      import",
        *("      " + d for d in cdecl),
        "      type(error_detail), intent(inout), optional :: detail",
        "      integer(c_int32_t) :: code",
        f"    end function c_{name}",
    ]
    body = [
        f"  !> {comment}",
        f"  subroutine {name}({', '.join([*names, 'status', 'detail'])})",
        *("    " + d for d in decl),
        "    integer, intent(out) :: status",
        "    type(error_detail), intent(inout), optional :: detail",
        *("    " + i for i in init),
        f"    status = int(c_{name}({', '.join([*call, 'detail'])}))",
        f"  end subroutine {name}",
    ]
    return "\n".join(map(wrap, interface)), "\n".join(map(wrap, body))


GEV = ["loc", "scale", "shape"]
# (name, inputs) of each procedure that has a measured form. It is the same set as Ada.
MEASURED = [(f"{fam}_{fn}", ["x", *GEV]) for fam in ("gev", "gpd")
            for fn in ("pdf", "ln_pdf", "cdf", "sf")]
MEASURED += [(f"{fam}_quantile", ["p", *GEV]) for fam in ("gev", "gpd")]
MEASURED += [(f"{fam}_{fn}", GEV) for fam in ("gev", "gpd") for fn in ("mean", "variance")]
MEASURED += [("gev_return_level", ["period", *GEV]),
             ("gpd_return_level", ["period", "rate", "threshold", "scale", "shape"]),
             ("gpd_mean_excess", ["level", "threshold", "scale", "shape"])]


def measured_parts(funcs: list) -> tuple[str, str, str]:
    """Return the C interfaces, the generic interfaces and the procedures of measured calls."""
    known = {f[1] for f in funcs}
    cifs, generics, procs = [], [], []
    for name, inputs in MEASURED:
        n = len(inputs)
        for single in (0, 1):
            full = name + "_f32" * single
            if full not in known:
                raise SystemExit("gen.py: no plain procedure " + full)
            kind = "real(c_float)" if single else "real(c_double)"
            mtype = "measured_f32" if single else "measured"
            otype = "measured_out_f32" if single else "measured_out"
            ctype = "c_out_f32" if single else "c_out"
            nan = f"ieee_value(0.0_{kind[5:-1]}, ieee_quiet_nan)"
            cifs += [
                (f"    function c_{full}_propagate(value, std_dev, correlation, "
                 "out, grad, detail) &"),
                f"        result(code) bind(c, name='rm_extreme_{full}_propagate')",
                "      import",
                f"      {kind}, intent(in) :: value(*), std_dev(*)",
                "      type(c_ptr), value :: correlation",
                f"      type({ctype}), intent(inout) :: out",
                f"      {kind}, intent(inout) :: grad(*)",
                "      type(error_detail), intent(inout), optional :: detail",
                "      integer(c_int32_t) :: code",
                f"    end function c_{full}_propagate",
                f"    function c_{full}_u({', '.join(inputs)}, out, detail) result(code) &",
                f"        bind(c, name='rm_extreme_{full}_u')",
                "      import",
                f"      type({mtype}), value :: {', '.join(inputs)}",
                f"      type({ctype}), intent(inout) :: out",
                "      type(error_detail), intent(inout), optional :: detail",
                "      integer(c_int32_t) :: code",
                f"    end function c_{full}_u"]
            generics += [f"  interface {full}",
                         f"    module procedure {full}, {full}_measured",
                         f"  end interface {full}"]
            quoted = ", ".join(f"'{i}'" for i in inputs)
            procs += [
                (f"  !> {name} with measured inputs; the C propagate call gives "
                 "value, std_dev, note, gradient."),
                (f"  subroutine {full}_measured({', '.join(inputs)}, "
                 "out, status, detail, correlation, gradient)"),
                f"    type({mtype}), intent(in) :: {', '.join(inputs)}",
                f"    type({otype}), intent(out) :: out",
                "    integer, intent(out) :: status",
                "    type(error_detail), intent(inout), optional :: detail",
                "    real(c_double), intent(in), optional :: correlation(:, :)",
                f"    {kind}, intent(out), optional :: gradient(:)",
                f"    {kind} :: v({n}), s({n}), g({n})",
                f"    real(c_double), target :: c({n * n})",
                f"    type({ctype}) :: co, cu",
                "    type(c_ptr) :: cp",
                f"    character(len=12), parameter :: names({n}) = [character(len=12) :: {quoted}]",
                f"    v = [{', '.join(i + '%value' for i in inputs)}]",
                f"    s = [{', '.join(i + '%std_dev' for i in inputs)}]",
                f"    g = {nan}",
                f"    co = {ctype}({nan}, {nan}, 0)",
                f"    cu = {ctype}({nan}, {nan}, 0)",
                f"    out = {otype}({nan}, {nan}, 0, 0, '')",
                "    cp = c_null_ptr",
                "    if (present(correlation)) then",
                f"      if (size(correlation, 1) /= {n} .or. size(correlation, 2) /= {n}) then",
                "        call reject_text(rm_invalid_input, 'correlation', &",
                "            'must have one row and one column for each input', status, detail)",
                "        if (present(gradient)) gradient = " + nan,
                "        return",
                "      end if",
                f"      c = reshape(transpose(correlation), [{n * n}])",
                "      cp = c_loc(c)",
                "    end if",
                f"    status = int(c_{full}_propagate(v, s, cp, co, g, detail))",
                "    if (status == 0) then",
                ("      ! The propagate call knows no input names: "
                 "ask the plain measured call for the name."),
                "      if (iand(co%note, 255_c_int32_t) == 1_c_int32_t .and. co%note < 256) then",
                f"        if (int(c_{full}_u({', '.join(inputs)}, cu)) == 0) co%note = cu%note",
                "      end if",
                "      out%value = co%value",
                "      out%std_dev = co%std_dev",
                ("      call decode_note(co%note, names, out%note_kind, "
                 "out%note_position, out%note_input)"),
                "    end if",
                "    if (present(gradient)) then",
                "      gradient = " + nan,
                f"      gradient(1:min({n}, size(gradient))) = g(1:min({n}, size(gradient)))",
                "    end if",
                f"  end subroutine {full}_measured"]
    return "\n".join(map(wrap, cifs)), "\n".join(generics), "\n".join(map(wrap, procs))


def module(funcs: list) -> str:
    """Return the source of the module."""
    types = []
    for name, real, fields in STRUCTS.values():
        types += [f"  type, bind(c), public :: {name}",
                  f"    {KIND[real]} :: {', '.join(fields.split())}",
                  f"  end type {name}"]
    pairs = [wrapper(*f) for f in funcs]
    m_ifs, m_generics, m_procs = measured_parts(funcs)
    public = [wrap("  public :: " + f[1]) for f in funcs]
    head = (ROOT / "fortran/tools/module_head.f90").read_text(encoding="utf-8")
    tail = (ROOT / "fortran/tools/module_tail.f90").read_text(encoding="utf-8")
    return "\n".join([
        "! Generated by python3 -I fortran/tools/gen.py. Do not edit by hand.",
        head.rstrip(), *types, *public, "", "  interface",
        "\n".join(p[0] for p in pairs), head_interfaces(), m_ifs,
        "  end interface", "", m_generics, "", "contains", "",
        "\n\n".join(p[1] for p in pairs), "", m_procs, "", tail.rstrip(), "",
        "end module ricemath_extreme", "",
    ])


def head_interfaces() -> str:
    """Return the interfaces of the functions that return text or a kind."""
    lines = [
        "    function c_error_kind(code) result(kind) bind(c, name='rm_extreme_error_kind')",
        "      import",
        "      integer(c_int32_t), value :: code",
        "      integer(c_int32_t) :: kind",
        "    end function c_error_kind",
        "    function c_error_kind_name(code) result(text) &",
        "        bind(c, name='rm_extreme_error_kind_name')",
        "      import",
        "      integer(c_int32_t), value :: code",
        "      type(c_ptr) :: text",
        "    end function c_error_kind_name",
        "    function c_version() result(text) bind(c, name='rm_extreme_version')",
        "      import",
        "      type(c_ptr) :: text",
        "    end function c_version",
        "    pure function c_strlen(text) result(length) bind(c, name='strlen')",
        "      import",
        "      type(c_ptr), value :: text",
        "      integer(c_size_t) :: length",
        "    end function c_strlen",
    ]
    return "\n".join(lines)


def output_argument(name: str, ctype: str, arg: str, real: str, start: int) -> tuple:
    """Return (declaration, store count, store line) of one output argument."""
    struct = STRUCTS.get(ctype)
    dims = ARRAYS.get(name) if arg == "out" else None
    if struct:
        fields = struct[2].split()
        declaration = f"type({struct[0]}) :: {arg}"
        values = [f"real({arg}%{f}, c_double)" for f in fields]
    elif dims:
        size = 1
        for d in dims:
            size *= d
        declaration = f"{real} :: {arg}({', '.join(map(str, dims))})"
        values = [f"real(reshape({arg}, [{size}]), c_double)"]
        fields = range(size)
    else:
        declaration = f"{KIND[ctype] if ctype == 'size_t' else real} :: {arg}"
        values = [f"real({arg}, c_double)"]
        fields = [arg]
    count = len(fields)
    return declaration, count, f"res({start + 1}:{start + count}) = [{', '.join(values)}]"


def case_block(name: str, full: str, params: list, single: int) -> list[str]:
    """Return the lines of one case of the dispatcher."""
    cast = "real({}, c_float)" if single else "{}"
    real = "real(c_float)" if single else "real(c_double)"
    decl, args, store, offset, data = [], [], [], 1, False
    for ctype, arg, pointer, _const in params:
        if arg == "data_len":
            continue
        if arg == "data":
            data = True
            args.append("DATA")
        elif arg == "cov":
            part = f"v({offset}:{offset + 8})"
            args.append(f"transpose(reshape({cast.format(part)}, [3, 3]))")
            offset += 9
        elif not pointer:
            scalar = f"int(v({offset}))" if ctype == "size_t" else cast.format(f"v({offset})")
            args.append(scalar)
            offset += 1
        else:
            args.append(arg)
            start = sum(s[0] for s in store)
            declaration, count, line = output_argument(name, ctype, arg, real, start)
            decl.append(declaration)
            store.append((count, line))
    if data:
        args[args.index("DATA")] = cast.format(f"v({offset}:)")
    return [*("      " + d for d in decl),
            f"      call {full}({', '.join([*args, 'status', 'detail'])})",
            *("      " + s[1] for s in store),
            f"      n = {sum(s[0] for s in store)}", "    end block"]


def dispatcher(funcs: list) -> str:
    """Return the include file of the replay test: one case for each function."""
    source = (ROOT / "wasm/src/lib.rs").read_text(encoding="utf-8")
    block = source.split("pub const FUNCTION_NAMES:", 1)[1].split("];", 1)[0]
    order = re.findall(r'c"(\w+)"', block)
    by_name = {f[1]: f[2] for f in funcs}
    if sorted(by_name) != sorted(order + [n + "_f32" for n in order]):
        message = "gen.py: the header and FUNCTION_NAMES name different functions"
        raise SystemExit(message)
    lines = ["! Generated by python3 -I fortran/tools/gen.py. Do not edit by hand.",
             f"integer, parameter :: function_count = {len(order)}",
             "contains",
             "subroutine dispatch(index, single, v, res, n, status, detail)",
             "  integer, intent(in) :: index",
             "  logical, intent(in) :: single",
             "  real(c_double), intent(in) :: v(:)",
             "  real(c_double), intent(out) :: res(:)",
             "  integer, intent(out) :: n, status",
             "  type(error_detail), intent(inout) :: detail",
             "  n = 0",
             "  status = -1",
             "  select case (index * 2 + merge(1, 0, single))"]
    for number, name in enumerate(order):
        for single, full in enumerate((name, name + "_f32")):
            lines += [f"  case ({number * 2 + single})", "    block"]
            lines += case_block(name, full, by_name[full], single)
    lines += ["  end select", "end subroutine dispatch"]
    return "\n".join(map(wrap, lines)) + "\n"


def main() -> int:
    """Write the module, dispatcher and exclusions, or check that they are current."""
    funcs = functions()
    known = {f[1] for f in funcs}
    excluded = [f[1] for f in funcs if number_form(f[1], known)]
    funcs = [f for f in funcs if f[1] not in excluded]
    files = {"fortran/src/ricemath_extreme.f90": module(funcs),
             "fortran/test/dispatch.inc": dispatcher(funcs),
             "fortran/README.md": number_forms_page(excluded)}
    check = "--check" in sys.argv
    stale = []
    for rel, text in files.items():
        path = ROOT / rel
        if not check:
            path.write_text(text, encoding="utf-8")
        elif not path.is_file() or path.read_text(encoding="utf-8") != text:
            stale.append(rel)
    for rel in stale:
        sys.stderr.write(f"gen.py: {rel} is out of date\n")
    return 1 if stale else 0


if __name__ == "__main__":
    sys.exit(main())
