"""Gate check: GitHub Actions pins in .github/workflows.

Fails when a workflow pins pypa/gh-action-pypi-publish to a commit that does not
exist upstream (the old pin that broke the first release), and when a
`uses: owner/repo@<ref>` line has a ref that is not a full 40-character lowercase
hex commit sha. No network: the check reads only files in the repository.

Usage: check_action_pins.py [--self-test]
"""

import re
import sys
from pathlib import Path

# The pin that does not exist in pypa/gh-action-pypi-publish. Never allowed again.
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
FULL_SHA_RE = re.compile(r"[0-9a-f]{40}")
WORKFLOW_DIR = Path(".github/workflows")


def check_text(name: str, text: str) -> list[str]:
    """Return 'name:line: message' errors for one workflow file's text."""
    errors: list[str] = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            errors.append(
                f"{name}:{number}: pins {BAD_PYPI_PIN}, a commit that does not exist; "
                f"use {GOOD_PYPI_PIN.split('@', 1)[1]} (v1.14.3)",
            )
        match = USES_RE.match(line)
        if not match:
            continue
        target = match.group(1)
        if target.startswith(("./", "docker://")) or "@" not in target:
            continue
        ref = target.rsplit("@", 1)[1]
        if not FULL_SHA_RE.fullmatch(ref):
            errors.append(
                f"{name}:{number}: uses {target}: ref must be a full "
                "40-character lowercase hex commit sha",
            )
    return errors


def check_repo() -> list[str]:
    """Check every workflow file under .github/workflows."""
    errors: list[str] = []
    paths = sorted(WORKFLOW_DIR.glob("*.yml")) + sorted(WORKFLOW_DIR.glob("*.yaml"))
    for path in paths:
        errors.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    return errors


def self_test() -> None:
    """Prove the bad pin, a short sha and a correct file."""
    good = f"steps:\n  - uses: {GOOD_PYPI_PIN} # v1.14.3\n"
    bad_pin = f"steps:\n  - uses: {BAD_PYPI_PIN} # v1.14.3\n"
    short_sha = "steps:\n  - uses: pypa/gh-action-pypi-publish@7245906 # v1.14.3\n"
    assert check_text("good.yml", good) == [], "a correct file must pass"
    bad = check_text("bad.yml", bad_pin)
    assert len(bad) == 1, "the bad pin must give one error"
    assert bad[0].startswith("bad.yml:2:"), "the bad pin must fail at its line"
    short = check_text("short.yml", short_sha)
    assert len(short) == 1, "a short sha must give one error"
    assert short[0].startswith("short.yml:2:"), "a short sha must fail at its line"
    print("check_action_pins: self-test ok")


def main(argv: list[str]) -> int:
    """Run the self-test or the repository check."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if len(argv) > 1:
        print("usage: check_action_pins.py [--self-test]", file=sys.stderr)
        return 2
    errors = check_repo()
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        print("check_action_pins: FAILED", file=sys.stderr)
        return 1
    print("check_action_pins: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
