# Exact decimals must be dyadic; use fractions, cited: sources, exact-ok: limits,
# cited-begin/end for measured data, or exact-ok-begin/end for formula constants.
"""Check scoped Rust literals without rounding their decimal values."""

import sys


def check_text(path: str, text: str) -> list[str]:
    """Return diagnostics for rounded decimal literals in Rust code."""
    return []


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
    ]
    errors = [f"passing case rejected: {case!r}" for case in passes if check_text("x.rs", case)]
    errors.extend(f"failing case accepted: {case!r}" for case in fails if not check_text("x.rs", case))
    expected = "x.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("x.rs", "\n0.3333333333333333") != [expected]:
        errors.append("literal diagnostic must name the path, line and original token")
    return errors


def main() -> int:
    """Run the in-memory regression cases."""
    errors = self_test()
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
