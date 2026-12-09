#!/usr/bin/env python3
"""Check .github/workflows/npm.yml. Standard library only.

A real npm publish runs only from a tag npm-v* in the GitHub environment npm.
A manual run (workflow_dispatch) only dry-runs. Every uses: line has a full commit sha.

Usage: check_npm_workflow.py FILE
       check_npm_workflow.py --self-test
"""

import re
import sys

PUBLISH = re.compile(r"\bnpm publish\b")
JOB = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
USES = re.compile(r"^\s*-?\s*uses:")
PIN = re.compile(r"@[0-9a-f]{40}\s+#\s+\S")
ENV_LINE = re.compile(r"^\s+environment:\s*npm\s*$")
TAG_GUARD = "github.ref_type == 'tag'"
TAG_START = "startsWith(github.ref_name, 'npm-v')"


def job_spans(lines):
    """Return {job name: (first line, last line)}, 1-based, for the jobs: block."""
    spans = {}
    current = None
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if line == "jobs:":
            in_jobs = True
            continue
        if not in_jobs:
            continue
        match = JOB.match(line)
        if match:
            if current:
                spans[current[0]] = (current[1], number - 1)
            current = (match.group(1), number)
    if current:
        spans[current[0]] = (current[1], len(lines))
    return spans


def job_of(spans, number):
    for name, (first, last) in spans.items():
        if first <= number <= last:
            return name
    return None


def guard_text(lines, spans, number):
    """Return (job, text of the job-level and step-level if: lines that guard line number)."""
    job = job_of(spans, number)
    if job is None:
        return None, ""
    first, last = spans[job]
    start = first
    for n in range(number, first - 1, -1):
        if lines[n - 1].startswith("      - "):
            start = n
            break
    found = []
    for n in range(first, last + 1):
        text = lines[n - 1]
        if text.startswith("    if:") or (start <= n <= number and text.startswith("        if:")):
            found.append(text)
    return job, " ".join(found)


def check(name, text):
    """Return a list of 'file:line: rule' messages. An empty list means the file passes."""
    lines = text.splitlines()
    errors = []

    def fail(number, rule):
        errors.append(f"{name}:{number}: {rule}")

    if "  workflow_dispatch:" not in lines:
        fail(1, "workflow_dispatch trigger is missing")

    tag_lines = [n for n, line in enumerate(lines, 1) if line.lstrip().startswith("tags:")]
    if not tag_lines or any("npm-v*" not in lines[n - 1] for n in tag_lines):
        fail(tag_lines[0] if tag_lines else 1, "tag pattern is not npm-v*")

    spans = job_spans(lines)
    publish_jobs = set()
    for number, line in enumerate(lines, 1):
        if not PUBLISH.search(line) or "--dry-run" in line:
            continue
        job, guard = guard_text(lines, spans, number)
        if job is not None:
            publish_jobs.add(job)
        if TAG_GUARD not in guard:
            fail(number, "npm publish without --dry-run can run on workflow_dispatch")
        elif TAG_START not in guard:
            fail(number, "npm publish is not limited to tags npm-v*")

    for job in sorted(publish_jobs):
        first, last = spans[job]
        if not any(ENV_LINE.match(line) for line in lines[first - 1:last]):
            fail(first, f"publish job {job} has no environment: npm")

    if not any("package.json" in line and "npm-v" in line for line in lines):
        fail(1, "tag/version check is missing (tag must be npm-v plus the package.json version)")

    for number, line in enumerate(lines, 1):
        if USES.match(line) and not PIN.search(line):
            fail(number, "action is not pinned by a 40-character commit sha with a version comment")
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check that the tag is npm-v plus the package version
        if: github.ref_type == 'tag'
        env:
          TAG_NAME: ${{ github.ref_name }}
        run: |
          expected="npm-v$(node -p "require('./wasm/js/package.json').version")"
          test "$TAG_NAME" = "$expected"
      - name: Dry run of the publish (manual run only)
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

PUBLISH_IF = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')"
PINNED_CHECKOUT = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2"

CASES = [
    (
        "publish can run on workflow_dispatch",
        GOOD.replace(PUBLISH_IF, "    if: always()"),
        "can run on workflow_dispatch",
    ),
    (
        "publish job without environment npm",
        GOOD.replace("    environment: npm\n", ""),
        "has no environment: npm",
    ),
    (
        "tag pattern is not npm-v*",
        GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
        "tag pattern is not npm-v*",
    ),
    (
        "tag/version check missing",
        "\n".join(line for line in GOOD.splitlines() if "package.json" not in line) + "\n",
        "tag/version check is missing",
    ),
    (
        "action not pinned by sha",
        GOOD.replace(PINNED_CHECKOUT, "actions/checkout@v4"),
        "not pinned by a 40-character commit sha",
    ),
]


def self_test():
    failures = []
    good_errors = check("good.yml", GOOD)
    if good_errors:
        failures.append(f"good file rejected: {good_errors}")
    for label, text, expected in CASES:
        errors = check("case.yml", text)
        matching = [e for e in errors if expected in e]
        if not matching:
            failures.append(f"{label}: expected '{expected}', got {errors}")
        elif not any(re.match(r"case\.yml:\d+: ", e) for e in matching):
            failures.append(f"{label}: no file and line in {matching}")
    for failure in failures:
        print(f"self-test FAILED: {failure}", file=sys.stderr)
    if failures:
        return 1
    print(f"self-test: {len(CASES)} failure cases fail and the good file passes")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    path = argv[0]
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    errors = check(path, text)
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print(f"{path}: npm workflow rules hold")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
