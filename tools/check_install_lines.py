"""Refuse a version number on a pip or npm install line of the public pages.

An install line installs the newest release, so a version number on it is wrong
after the next release. Standard library only. Run with --self-test to check the rule.
"""

import pathlib
import re
import sys

INSTALL = re.compile(r"\b(?:pip|npm)\s+install\b")
VERSION = re.compile(r"\b\d+\.\d+\.\d+\b")
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "perl/README.md",
]


def bad_lines(path: str, text: str) -> list[str]:
    """Return one message per install line that names a three-part version."""
    found = []
    for number, line in enumerate(text.splitlines(), start=1):
        if INSTALL.search(line) and VERSION.search(line):
            found.append(f"{path}:{number}: install line names a version: {line.strip()}")
    return found


def scan(root: pathlib.Path) -> list[str]:
    """Scan the public pages and every Markdown file under docs/."""
    paths = [root / name for name in PAGES] + sorted((root / "docs").rglob("*.md"))
    errors = []
    for path in paths:
        if path.is_file():
            text = path.read_text(encoding="utf-8")
            errors.extend(bad_lines(str(path.relative_to(root)), text))
    return errors


def self_test() -> list[str]:
    """Check that a version on an install line fails and a bare install line passes."""
    failures = []
    if not bad_lines("x.md", "pip install pyrmathextreme==0.1.2\n"):
        failures.append("pip line with a version must fail")
    if not bad_lines("x.md", "npm install @ricemath/extreme@0.0.0\n"):
        failures.append("npm line with a version must fail")
    if bad_lines("x.md", "pip install pyrmathextreme\n"):
        failures.append("bare pip line must pass")
    if bad_lines("x.md", "npm install @ricemath/extreme\n"):
        failures.append("bare npm line must pass")
    if bad_lines("x.md", "go get ricemath.com/extreme@v0.1.2\n"):
        failures.append("a Go tag on a non-install line must pass")
    return failures


def main() -> int:
    """Check the repository, or run the self-test with --self-test."""
    if "--self-test" in sys.argv[1:]:
        failures = self_test()
        for failure in failures:
            print(f"check_install_lines self-test: {failure}", file=sys.stderr)
        if not failures:
            print("check_install_lines self-test: 5 cases ok")
        return 1 if failures else 0
    errors = scan(pathlib.Path("."))
    for error in errors:
        print(f"check_install_lines: {error}", file=sys.stderr)
    if errors:
        return 1
    print("check_install_lines: no install line names a version")
    return 0


if __name__ == "__main__":
    sys.exit(main())
