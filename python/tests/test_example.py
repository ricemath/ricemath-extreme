"""Check the Python example, its documented output and the public API table."""

from __future__ import annotations

import os
import re
import subprocess
import sys

import ricemath_extreme as rx
from test_replay import ROOT


def output_block(document: str, example: str) -> str:
    """Read the nonempty text block following the example's output marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    following = document.split(marker, 1)[1]
    match = re.match(r"\s*```text\n(.+?)```", following, re.DOTALL)
    assert match is not None, f"missing nonempty output block for {example}"
    block = match[1]
    assert block.strip(), f"empty output block for {example}"
    return block


def test_example_output() -> None:
    """Given the example, when executed, then stdout equals both Python and C doc blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = output_block(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert expected == output_block(c_document, "capi/examples/example.c")
    env = {**os.environ, "PYTHONPATH": str(ROOT / "python")}
    run = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        env=env,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert run.stdout == expected
    assert not run.stderr


def test_document_sections_and_api() -> None:
    """Given the Python document, when inspected, then sections and every export are present."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"\n## {section}\n" in document
    api = document.split("\n## API\n", 1)[1].split("\n## Threads\n", 1)[0]
    rows = [line for line in api.splitlines() if line.startswith("| `")]
    names = {name for row in rows for name in re.findall(r"`(\w+)`", row.split("|")[1])}
    assert names == set(rx.__all__)
    for name in rx.__all__:
        if name.startswith(
            (
                "gev_",
                "gpd_",
                "sample_",
                "mean_",
                "runs_",
                "intervals_",
                "hill_",
                "moment_",
                "pickands_",
                "point_",
            )
        ):
            assert any(f"`{name}`" in row and f"`rm_extreme_{name}`" in row for row in rows)


def test_repository_python_entries() -> None:
    """Given repository indexes, when read, then Python appears in each requested section."""
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    start = readme.index("\n## JavaScript and WebAssembly\n")
    python = readme.index("\n## Python\n", start)
    licence = readme.index("\n## Citations and licence\n", python)
    section = readme[python:licence]
    for text in (
        "python/ricemath_extreme",
        "ctypes",
        "not published",
        "[docs/python.md](docs/python.md)",
    ):
        assert text in section
    changes = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    unreleased = changes.split("## Unreleased\n", 1)[1].split("\n## ", 1)[0]
    assert "Python ctypes package" in unreleased
    assert "docs/python.md" in unreleased
    plan = (ROOT / "PLAN.md").read_text(encoding="utf-8")
    rows = plan.split("## Rows\n", 1)[1].split("\n## ", 1)[0]
    assert "| PYTHON-1 to -4 |" in rows
    assert "docs/python.md" in rows
