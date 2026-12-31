# Exact decimals must be dyadic; use fractions, cited: sources, exact-ok: limits,
# cited-begin/end for measured data, or exact-ok-begin/end for formula constants.
"""Check scoped Rust literals without rounding their decimal values."""

import re
import sys
from collections.abc import Iterator
from fractions import Fraction
from pathlib import Path

# Identifiers are consumed whole, so a raw-string prefix inside a name is inert.
IGNORED = re.compile(
    r'(?P<comment>//[^\n]*)|(?P<block>/\*)'
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")'
    r'|(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<character>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
    r"|(?P<identifier>[^\W\d]\w*)|(?P<other>[\s\S])"
)
CODE_TOKEN = re.compile(
    r"0[xob][a-zA-Z0-9_]*"
    r"|[0-9][0-9_]*(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:[a-zA-Z_]\w*)?"
    r"|[^\W\d]\w*|\.\.=?|\S"
)
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")


def block_end(text: str, start: int) -> int:
    """Skip a Rust block comment, including arbitrarily nested comments."""
    depth = 1
    cursor = start + 2
    while depth:
        found = re.search(r"/\*|\*/", text[cursor:])
        if found is None:
            return len(text)
        cursor += found.end()
        depth += 1 if found[0] == "/*" else -1
    return cursor


def ignored_end(text: str, match: re.Match[str]) -> int:
    """Locate the end of a block comment, raw string or ordinary token."""
    if match.lastgroup == "block":
        return block_end(text, match.start())
    # The named hashes group belongs to the enclosing raw group.
    if match.group("raw") is not None:
        closing = '"' + match["hashes"]
        end = text.find(closing, match.end())
        return len(text) if end < 0 else end + len(closing)
    return match.end()


def mask_source(text: str) -> tuple[str, dict[int, str]]:
    """Replace comments and quoted literals by spaces, retaining line positions."""
    pieces = []
    comments = {}
    cursor, line = 0, 1
    while cursor < len(text):
        match = IGNORED.match(text, cursor)
        assert match is not None
        end = ignored_end(text, match)
        token = text[cursor:end]
        if match.lastgroup == "comment":
            comments[line] = token[2:].strip()
        if match.lastgroup in {"identifier", "other"}:
            pieces.append(token)
        else:
            pieces.append(re.sub(r"[^\n]", " ", token))
        line += token.count("\n")
        cursor = end
    return "".join(pieces), comments


def production_lines(code: str) -> list[str]:
    """Stop before a test-only module attribute in unquoted Rust code."""
    lines = []
    for line in code.splitlines():
        if line.strip() == "#[cfg(test)]":
            break
        lines.append(line)
    return lines


def line_marks(comment: str, active: set[str]) -> tuple[bool, str]:
    """Update marked regions and reject a citation or reason with no text."""
    if comment in {"cited-end", "exact-ok-end"}:
        active.discard(comment.removesuffix("-end"))
        return bool(active), ""
    match = MARK.fullmatch(comment)
    if match is None:
        return bool(active), ""
    kind, begin, reason = match.groups()
    if not reason.strip():
        return bool(active), f"mark {kind}{begin or ''}: needs text"
    if begin:
        active.add(kind)
    return True, ""


def marked_lines(lines: list[str], comments: dict[int, str]) -> tuple[set[int], list[str]]:
    """Return exempt line numbers and line-numbered malformed-mark diagnostics."""
    allowed, active = set(), set()
    errors = []
    for number in range(1, len(lines) + 1):
        marked, error = line_marks(comments.get(number, ""), active)
        if marked:
            allowed.add(number)
        if error:
            errors.append(f"{number}: {error}")
    return allowed, errors


def decimal_literals(lines: list[str]) -> Iterator[tuple[int, str]]:
    """Yield decimal number tokens, excluding bases, identifiers and tuple fields."""
    previous = ""
    for number, line in enumerate(lines, start=1):
        for match in CODE_TOKEN.finditer(line):
            token = match[0]
            if token[0].isdigit() and previous != "." and is_decimal(token):
                yield number, token
            previous = token


def is_decimal(token: str) -> bool:
    """Distinguish float tokens from integers and nondecimal base literals."""
    return not token.startswith(("0x", "0o", "0b")) and (
        "." in token or bool(re.search(r"[eE][+-]?[0-9]", token)) or token.endswith(("f32", "f64"))
    )


def is_dyadic(token: str) -> bool:
    """Test the exact decimal rational, without an intermediate binary float."""
    value = re.sub(r"f(?:32|64)$", "", token).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def check_text(path: str, text: str) -> list[str]:
    """Return diagnostics for rounded decimal literals in Rust production code."""
    code, comments = mask_source(text)
    lines = production_lines(code)
    allowed, mark_errors = marked_lines(lines, comments)
    errors = [f"{path}:{error}" for error in mark_errors]
    errors.extend(
        f"{path}:{line}: literal {token} is not exact; use a fraction or mark"
        for line, token in decimal_literals(lines)
        if line not in allowed and not is_dyadic(token)
    )
    return errors


def self_test() -> list[str]:
    """Exercise every required passing and failing Rust form in memory."""
    passes = [
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        "/* 0.1 /* 0.2 */ 0.3 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "3usize + 2isize + 4u128 + 5i64 + 6_u16",
        "0x1e7 + 0xFF_f64 + 0o7_u8 + 0b1_i32",
        "1..=2; 1..0.125; pair.0; pair.1.0; 1.max(2)",
        "0.125_f64 + 125e-3 + 5e-1 + 0e-99",
        "// cited: x\\n0.5",
        "/* outer\\n/* nested */\\n*/ 0.5",
        '\\'a\\'; b\\'0\\'; \\'\\\\n\\'; \\'\\\\u{30}\\'; \\'"\\'',
        'r###"0.1 "# 0.2"###; br##"0.3"##; cr"0.4"',
        '"escaped \\\\" 0.1"; b"0.2"; c"0.3"',
        '"#[cfg(test)]"; 0.5',
        'r#"\\n#[cfg(test)]\\n0.3"#; 0.5',
        "#[cfg(test)]\\n// cited-begin:",
        "// exact-ok-begin: generator\\n0.1\\n// exact-ok-end\\n0.5",
    ]
    fails = [
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: x\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// cited-begin:   ",
        "// exact-ok-begin:   ",
        "0.5; // cited:",
        "// exact-ok-begin: formula\\n0.1\\n// exact-ok-end\\n0.2",
        "0.1; // cited: x\\n0.2",
        "0.1; // exact-ok: limit\\n0.2",
        '0.1; " // cited: x"',
        "0.1; /* cited: x */",
        "/* // cited-begin: x */ 0.1",
        'r#"// cited-begin: x"#; 0.1',
        '"\\n#[cfg(test)]\\n"; 0.1',
        "/*\\n#[cfg(test)]\\n*/ 0.1",
        'r#"\\n#[cfg(test)]\\n"#; 0.1',
        "fn f<'a>(x: &'a f64) { 0.1; }",
        "1..0.1",
        "1..=0.1",
        "1.0..0.1",
        "0.1.max(2)",
        "let version1e7 = 0.1;",
        '"escaped \\\\""; 0.1',
        "/* outer\\n/* nested */\\n*/ 0.1",
    ]
    errors = [f"passing case rejected: {case!r}" for case in passes if check_text("x.rs", case)]
    errors.extend(
        f"failing case accepted: {case!r}" for case in fails if not check_text("x.rs", case)
    )
    expected = "x.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("x.rs", "\n0.3333333333333333") != [expected]:
        errors.append("literal diagnostic must name the path, line and original token")
    return errors


def check_scope(root: Path) -> list[str]:
    """Check each file named by the repository-relative scope."""
    errors = []
    scope = root / "tools/exact_scope.txt"
    for name in scope.read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
            continue
        errors.extend(check_text(name, path.read_text(encoding="utf-8")))
    return errors


def main() -> int:
    """Run the scope check or its in-memory self-test."""
    testing = sys.argv[1:] == ["--self-test"]
    if sys.argv[1:] and not testing:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = self_test() if testing else check_scope(Path(__file__).resolve().parent.parent)
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    label = "check_exact_numbers self-test" if testing else "check_exact_numbers"
    print(f"{label}: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
