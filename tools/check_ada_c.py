"""Check what the Ada pages say about the C library.

Usage: python3 -I tools/check_ada_c.py [--self-test]

The check reads the C imports of ada/src/ (a source file with an Import aspect or pragma).
If there is one, the Ada page must name the C library, the link line of the gate, and every
package that needs the C library (a package that imports C, or whose with-closure includes one).
No page may say that the library needs no C library while a call needs it.
With no C import, the pages may say that no C library is needed.
"""

import pathlib
import re
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
ADA_PAGE = "docs/ada.md"
PAGES = ["docs/ada.md", "ada/README.md", "README.md", "docs/pages/functions.md"]
LINK = "target/release/libricemath_extreme_capi.a -ldl -lpthread -lm"
WITH_RE = re.compile(
    r"^\s*with\s+(Ricemath_Extreme\.[A-Za-z_0-9.]+)\s*;", re.MULTILINE | re.IGNORECASE
)
IMPORT_RE = re.compile(r"\bImport\b", re.IGNORECASE)
FALSE_RE = re.compile(
    r"no C library|without (?:the|a) C library|does not need (?:the|a) C library|"
    r"needs no C|no C library is needed",
    re.IGNORECASE,
)


def package_name(stem: str) -> str:
    """Map a file stem to its package (ricemath_extreme-c_uncertain gives Ricemath_Extreme.C_Uncertain)."""
    _, _, part = stem.partition("-")
    if not part:
        return "Ricemath_Extreme"
    return "Ricemath_Extreme." + "_".join(p.capitalize() for p in part.split("_"))


def c_needing(root: pathlib.Path) -> tuple[set[str], set[str]]:
    """Return (C-importing packages, every package that needs the C library)."""
    src = root / "ada" / "src"
    files: dict[str, str] = {}
    for path in sorted(src.glob("*.ad[sb]")):
        files.setdefault(path.stem, path.read_text(encoding="utf-8"))
    imports = {stem for stem, text in files.items() if IMPORT_RE.search(text)}
    needs = {package_name(s) for s in imports}
    withs: dict[str, set[str]] = {}
    for stem, text in files.items():
        withs.setdefault(package_name(stem), set()).update(
            m.group(1) for m in WITH_RE.finditer(text)
        )
    changed = True
    while changed:
        changed = False
        for pkg, deps in withs.items():
            if pkg not in needs and deps & needs:
                needs.add(pkg)
                changed = True
    return needs & {package_name(s) for s in imports}, needs


def problems(root: pathlib.Path) -> list[str]:
    """Return the list of problems found under root (empty when the pages are right)."""
    found: list[str] = []
    direct, needs = c_needing(root)
    if not direct:
        return found
    page = (root / ADA_PAGE).read_text(encoding="utf-8")
    if "C library" not in page:
        found.append(f"{ADA_PAGE}: does not name the C library")
    if LINK not in page:
        found.append(f"{ADA_PAGE}: missing the link line '{LINK}'")
    for pkg in sorted(needs):
        if pkg not in page:
            found.append(f"{ADA_PAGE}: does not name the package {pkg}")
    for rel in PAGES:
        path = root / rel
        if not path.exists():
            continue
        lines = path.read_text(encoding="utf-8").splitlines()
        found.extend(
            f"{rel}:{lineno}: says no C library is needed"
            for lineno, line in enumerate(lines, 1)
            if FALSE_RE.search(line)
        )
    return found


def self_test() -> int:
    """Check that a false page fails and a right page passes."""
    with tempfile.TemporaryDirectory() as tmp:
        base = pathlib.Path(tmp)
        (base / "ada" / "src").mkdir(parents=True)
        (base / "docs").mkdir()
        (base / "ada" / "src" / "ricemath_extreme-c_uncertain.ads").write_text(
            'package X is pragma Import (C, F, "f"); end X;\n', encoding="utf-8"
        )
        (base / "ada" / "src" / "ricemath_extreme-gev.adb").write_text(
            "with Ricemath_Extreme.C_Uncertain;\npackage body Y is end Y;\n", encoding="utf-8"
        )
        false_page = "Native Ada 2022. No C library is needed.\n"
        for rel in PAGES:
            (base / rel).parent.mkdir(parents=True, exist_ok=True)
            (base / rel).write_text(false_page, encoding="utf-8")
        if not problems(base):
            print("check_ada_c self-test: a false page passed", file=sys.stderr)
            return 1
        good = (
            "A paragraph. Native: Ricemath_Extreme.Special. Needs the C library "
            "(libricemath_extreme_capi): Ricemath_Extreme.Gev, Ricemath_Extreme.C_Uncertain.\n"
            f"`{LINK}`\n"
        )
        for rel in PAGES:
            (base / rel).write_text(good, encoding="utf-8")
        left = problems(base)
        if left:
            print("check_ada_c self-test: a right page failed: " + "; ".join(left), file=sys.stderr)
            return 1
    print("check_ada_c self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test with --self-test, otherwise check the repository pages."""
    if "--self-test" in argv:
        return self_test()
    found = problems(ROOT)
    if found:
        for line in found:
            print("check_ada_c: " + line, file=sys.stderr)
        return 1
    print("check_ada_c: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
