"""Check that text a user can read has no work-planning words.

Standard library only. Reads README.md, CHANGELOG.md, */README.md, docs/*.md,
docs/pages/, docs/guide/, docs/validation/, the citation fields of spec/ and the
doc comments of src/. Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "EXTREME-" followed by at least three words in capitals
    (words joined by "-");
  - "Row " or "task " before a task name that starts with "EXTREME-".
Code blocks, cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/
and docs/sources/ are not read.

Usage: python3 -I tools/check_user_text.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/*.md that no page links to. Each one is listed with its reason.
UNLINKED_WORK_NOTES = {
    "docs/commit-msg-extreme-simd-1.txt": "commit message text, not a page (not .md)",
}

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "plan row"),
    (re.compile(r"\bEXTREME-[A-Z0-9]+(?:-[A-Z0-9]+){2,}\b"), "task name"),
    (re.compile(r"\b(?:Row|task) EXTREME-"), "Row or task before a task name"),
]

CITATION = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):")
DOC_COMMENT = re.compile(r"^\s*(?:///|//!)")
SKIP = ("cobol", "PROVENANCE.md", "PLAN.md", "docs/planning", "docs/expansion", "docs/sources")


def check_line(text: str) -> list[str]:
    """Return a list of reasons found in one line of text."""
    return [reason for pattern, reason in PATTERNS if pattern.search(text)]


def prose_lines(lines: list[str], markdown: bool) -> list[tuple[int, str]]:
    """Return (number, text) for lines that a user reads. Skip fenced code."""
    kept = []
    fenced = False
    for number, text in enumerate(lines, start=1):
        if markdown and text.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            kept.append((number, text))
    return kept


def scan_file(path: Path, rel: str, mode: str) -> list[tuple[str, int, str, str]]:
    """Return the problems found in one file, as (file, line, reason, text)."""
    lines = path.read_text(encoding="utf-8").splitlines()
    if mode == "markdown":
        selected = prose_lines(lines, markdown=True)
    elif mode == "spec":
        selected = [(n, t) for n, t in enumerate(lines, start=1) if CITATION.match(t)]
    else:
        selected = [(n, t) for n, t in enumerate(lines, start=1) if DOC_COMMENT.match(t)]
    problems = []
    for number, text in selected:
        for reason in check_line(text):
            problems.append((rel, number, reason, text.strip()))
    return problems


def is_skipped(rel: str) -> bool:
    """Return True when a file is outside the user text."""
    if rel in UNLINKED_WORK_NOTES:
        return True
    return any(rel == s or rel.startswith(s + "/") for s in SKIP)


def collect() -> list[tuple[Path, str, str]]:
    """Return (path, relative path, mode) for each file a user reads."""
    found: list[tuple[Path, str, str]] = []

    def add(pattern: str, mode: str) -> None:
        for path in sorted(ROOT.glob(pattern)):
            if path.is_file():
                found.append((path, path.relative_to(ROOT).as_posix(), mode))

    add("README.md", "markdown")
    add("CHANGELOG.md", "markdown")
    add("*/README.md", "markdown")
    add("docs/*.md", "markdown")
    add("docs/pages/**/*.md", "markdown")
    add("docs/guide/**/*.md", "markdown")
    add("docs/validation/**/*.md", "markdown")
    add("spec/*.yaml", "spec")
    add("src/**/*.rs", "rust")
    return [item for item in found if not is_skipped(item[1])]


def self_test() -> int:
    """Check that the rules fail on the bad words and pass on a COBOL name."""
    failures = []
    if not check_line("The plan row STAT-5 names the source."):
        failures.append("plan row was not found")
    if not check_line("Done in EXTREME-SIMD-1-BATCH-API."):
        failures.append("task name was not found")
    if not check_line("Row EXTREME-GEV-MLE-2 is done."):
        failures.append("Row before task name was not found")
    if check_line("Code RM-ABS-OK and RM-GAMMA-OK are COBOL names."):
        failures.append("COBOL name was found as a problem")
    if failures:
        for item in failures:
            print("self-test FAILED: " + item)
        return 1
    print("self-test OK: plan row and task name fail; COBOL name passes")
    return 0


def main(argv: list[str]) -> int:
    """Run the check over the user text, or the self-test with --self-test."""
    if "--self-test" in argv:
        return self_test()
    problems = []
    for path, rel, mode in collect():
        problems.extend(scan_file(path, rel, mode))
    for rel, number, reason, text in problems:
        print(rel + ":" + str(number) + ": " + reason + ": " + text)
    if problems:
        print("user text check FAILED: " + str(len(problems)) + " problem(s)")
        return 1
    print("user text check OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
