"""Check the action pins of the workflow files (standard library only, no network).

A workflow line `uses: owner/repo@<sha>` must pin a 40-character lowercase hex commit.
The publish action pin that has no commit in pypa/gh-action-pypi-publish is refused.

Usage:
  python3 -I tools/check_action_pins.py [DIR]   check every *.yml file in DIR
                                               (default .github/workflows)
  python3 -I tools/check_action_pins.py --self-test
"""

import pathlib
import re
import sys
import tempfile

# The pin of pypa/gh-action-pypi-publish that names no commit of that repository.
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
CHECKOUT_PIN = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1"
PUBLISH_FIX = "use 7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
LOCAL_PREFIXES = ("./", "docker://")


ONE_LINE_VALUE = re.compile(r"^\s*(?:-\s+)?(run|name):[ \t]+(\S.*)$")
STEP_START = re.compile(r"^(\s*)-\s+([A-Za-z_][\w-]*):")
KEY = re.compile(r"^\s*([A-Za-z_][\w-]*):")


def check_value_lines(name: str, lines: list[str]) -> list[str]:
    """Refuse a one-line run: or name: value that YAML would read as a mapping.

    The value must not start with a quote, | or >, and must not hold a colon and a
    space or end with a colon. A trailing comment is not part of the value.
    """
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        match = ONE_LINE_VALUE.match(line)
        if not match:
            continue
        value = match.group(2)
        if value[0] in "\"'|>":
            continue
        value = re.split(r"\s#", value, maxsplit=1)[0].rstrip()
        if ": " in value or value.endswith(":"):
            key = match.group(1)
            errors.append(
                f"{name}:{number}: one-line {key}: value holds a colon; "
                "quote it or write it as a block (run: |)"
            )
    return errors


def check_step_keys(name: str, lines: list[str]) -> list[str]:
    """Refuse a step that has uses: and also shell: or run:."""
    errors: list[str] = []
    step: dict | None = None

    def finish() -> None:
        if step is not None and "uses" in step["keys"] and step["keys"] & {"shell", "run"}:
            errors.append(
                f"{name}:{step['line']}: step has uses: and also shell: or run:; "
                "an action step takes only with:"
            )

    for number, line in enumerate(lines, 1):
        start = STEP_START.match(line)
        if start:
            finish()
            step = {"col": len(start.group(1)) + 2, "line": number, "keys": {start.group(2)}}
            continue
        if step is None or not line.strip():
            continue
        indent = len(line) - len(line.lstrip(" "))
        if indent < step["col"]:
            finish()
            step = None
            continue
        key = KEY.match(line)
        if key and indent == step["col"]:
            step["keys"].add(key.group(1))
    finish()
    return errors


def check_text(name: str, text: str) -> list[str]:
    """Return the error strings for the text of one workflow file."""
    errors: list[str] = check_value_lines(name, text.splitlines())
    errors.extend(check_step_keys(name, text.splitlines()))
    for number, line in enumerate(text.splitlines(), 1):
        match = USES.match(line)
        if not match:
            continue
        action = match.group(1)
        if action.startswith(LOCAL_PREFIXES) or "@" not in action:
            continue
        ref = action.split("@", 1)[1]
        if action == BAD_PYPI_PIN:
            message = f"{name}:{number}: publish action names no commit; {PUBLISH_FIX}"
            errors.append(message)
        elif not FULL_SHA.match(ref):
            message = f"{name}:{number}: {action} is not a 40-character lowercase sha"
            errors.append(message)
    return errors


def check_dir(directory: str) -> list[str]:
    """Return the error strings for every *.yml file in a folder."""
    errors: list[str] = []
    for path in sorted(pathlib.Path(directory).glob("*.yml")):
        errors.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    return errors


def self_test() -> int:
    """Check the three cases: the bad pin, a short sha and a correct file."""
    bad_body = f"      - uses: {BAD_PYPI_PIN} # v1.14.3\n"
    short_body = "      - uses: actions/checkout@3d3c42e # v7\n"
    good_publish = f"      - uses: {GOOD_PYPI_PIN} # v1.14.3\n"
    good_checkout = f"      - uses: {CHECKOUT_PIN}\n"
    cases = [
        ("bad pin", bad_body, True),
        ("short sha", short_body, True),
        ("correct file", good_publish + good_checkout, False),
        ("run colon", "      - name: x\n        run: echo a: b\n", True),
        ("uses with run", "      - uses: actions/checkout@" + "3" * 40 + "\n"
         "        run: ls\n", True),
        ("block run", "      - name: x\n        run: |\n          echo a: b\n", False),
    ]
    failures: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        for label, body, expect_fail in cases:
            path = pathlib.Path(tmp) / ("case-" + label.replace(" ", "-") + ".yml")
            path.write_text("jobs:\n  x:\n    steps:\n" + body, encoding="utf-8")
            errors = check_text(path.name, path.read_text(encoding="utf-8"))
            if bool(errors) != expect_fail:
                expected = "failure" if expect_fail else "pass"
                failures.append(f"{label}: expected {expected}, got {errors!r}")
    for failure in failures:
        print("check_action_pins: self-test: " + failure, file=sys.stderr)
    return 1 if failures else 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check a folder of workflows."""
    if argv[1:2] == ["--self-test"]:
        return self_test()
    directory = argv[1] if len(argv) > 1 else ".github/workflows"
    errors = check_dir(directory)
    for error in errors:
        print("check_action_pins: ERROR: " + error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
