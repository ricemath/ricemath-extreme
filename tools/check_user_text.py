#!/usr/bin/env python3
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

import glob
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))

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


def check_line(text):
    """Return a list of reasons found in one line of text."""
    found = []
    for pattern, reason in PATTERNS:
        if pattern.search(text):
            found.append(reason)
    return found


def prose_lines(lines, markdown):
    """Yield (number, text) for lines that a user reads. Skip fenced code."""
    fenced = False
    for number, text in enumerate(lines, start=1):
        if markdown and text.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if fenced:
            continue
        yield number, text


def scan_file(path, rel, mode):
    with open(path, encoding="utf-8") as handle:
        lines = handle.read().splitlines()
    if mode == "markdown":
        selected = prose_lines(lines, True)
    elif mode == "spec":
        selected = ((n, t) for n, t in enumerate(lines, start=1) if CITATION.match(t))
    else:
        selected = ((n, t) for n, t in enumerate(lines, start=1) if DOC_COMMENT.match(t))
    problems = []
    for number, text in selected:
        for reason in check_line(text):
            problems.append((rel, number, reason, text.strip()))
    return problems


def collect():
    """Return (path, relative path, mode) for each file a user reads."""
    found = []

    def add(pattern, mode, recursive=False):
        for path in sorted(glob.glob(os.path.join(ROOT, pattern), recursive=recursive)):
            if os.path.isfile(path):
                found.append((path, os.path.relpath(path, ROOT), mode))

    add("README.md", "markdown")
    add("CHANGELOG.md", "markdown")
    add("*/README.md", "markdown")
    add("docs/*.md", "markdown")
    add("docs/pages/**/*.md", "markdown", recursive=True)
    add("docs/guide/**/*.md", "markdown", recursive=True)
    add("docs/validation/**/*.md", "markdown", recursive=True)
    add("spec/*.yaml", "spec")
    for path in sorted(glob.glob(os.path.join(ROOT, "src", "**", "*.rs"), recursive=True)):
        found.append((path, os.path.relpath(path, ROOT), "rust"))

    skip = {"cobol", "PROVENANCE.md", "PLAN.md", "docs/planning", "docs/expansion", "docs/sources"}
    kept = []
    for path, rel, mode in found:
        parts = rel.replace(os.sep, "/").split("/")
        if parts[0] in skip or rel.replace(os.sep, "/") in skip:
            continue
        if any(rel.replace(os.sep, "/").startswith(s + "/") for s in skip):
            continue
        if rel.replace(os.sep, "/") in UNLINKED_WORK_NOTES:
            continue
        kept.append((path, rel, mode))
    return kept


def self_test():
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


def main(argv):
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
