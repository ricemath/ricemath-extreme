"""Check the PyPI readme: its example, its links and the package metadata."""

from __future__ import annotations

import re
import subprocess
import sys
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")


def test_readme_example_output() -> None:
    """Given the readme example, when run, then stdout equals the output block after it."""
    match = re.search(r"```python\n(.+?)```.*?```text\n(.+?)```", README, re.DOTALL)
    assert match is not None
    run = subprocess.run(
        [sys.executable, "-"],
        input=match[1],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert run.stdout == match[2]


def test_readme_text() -> None:
    """Given the readme, when read, then headings, links and wording suit the PyPI page."""
    assert README.startswith("# pyrmathextreme\n")
    for section in ("Install", "Example", "Rust core", "Licence"):
        assert f"\n## {section}\n" in README
    assert "pip install pyrmathextreme" in README
    # Inline links, reference definitions and automatic links.
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)|<(\w+:[^>]*)>", README, re.MULTILINE)
    assert links
    assert all("".join(link).startswith("https://") for link in links)
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README


def test_project_metadata() -> None:
    """Given pyproject.toml, when read, then it names the readme file and the project links."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])
