"""Check the PyPI readme: its section order, its examples, its links and the package metadata."""

from __future__ import annotations

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
# A Python block, then the "Output:" line and the text block after it.
PATTERN = r"```python\n((?:(?!```).)+?)```\n\nOutput:\n\n```text\n(.*?)```"
PAIRS = re.findall(PATTERN, README, re.DOTALL)
SECTIONS = (
    "Install",
    "Quick start",
    "Functions",
    "Uncertain inputs",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
)


def test_readme_section_order() -> None:
    """Given the readme, when its headings are read, then the sections are in the planned order."""
    assert README.startswith("# pyrmathextreme\n")
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    assert tuple(headings) == SECTIONS
    assert "pip install pyrmathextreme" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_each_function_has_a_section() -> None:
    """Given the public functions, when compared with the readme, then each has a full section."""
    stub = (PACKAGE / "pyrmathextreme" / "__init__.pyi").read_text(encoding="utf-8")
    names = [n for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE) if not n.endswith("_f32")]
    assert names
    for name in names:
        match = re.search(rf"\n### `{name}`\n(.*?)(?=\n##+ |\Z)", README, re.DOTALL)
        assert match is not None, name
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in match[1], (name, label)


@pytest.mark.parametrize("index", range(len(PAIRS)))
def test_readme_example_output(index: int) -> None:
    """Given a readme example, when run, then stdout equals the output block after it."""
    code, expected = PAIRS[index]
    env = os.environ | {"PYTHONPATH": str(PACKAGE)}
    run = subprocess.run(
        [sys.executable, "-"],
        input=code,
        check=True,
        capture_output=True,
        text=True,
        timeout=20,
        env=env,
    )
    assert run.stdout == expected


def test_readme_has_examples() -> None:
    """Given the readme, when searched, then it holds many example and output pairs."""
    assert len(PAIRS) >= 40


def test_readme_links_and_text() -> None:
    """Given the readme, when read, then links are absolute or in-page, with no banned text."""
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)|<(\w+:[^>]*)>", README, re.MULTILINE)
    assert links
    for link in links:
        target = "".join(link)
        assert target.startswith(("https://", "#")), target
    for text in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert text not in README


def test_project_metadata() -> None:
    """Given pyproject.toml, when read, then it names the readme and has plain PyPI fields."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    base = "https://github.com/ricemath/ricemath-extreme"
    urls = project["urls"]
    assert {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} <= set(urls)
    assert all(url.startswith(base) for url in urls.values())
