"""Check the documents that the PyPI page links: files, links, wording and examples."""

from __future__ import annotations

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
EXAMPLES = ("python-install.md", "python-notes.md")
URL = "https://github.com/ricemath/ricemath-extreme/blob/main/"


def python_blocks(name: str) -> list[str]:
    """Return the Python blocks of a document, without those marked `# not run`."""
    text = (ROOT / "docs" / name).read_text(encoding="utf-8")
    blocks = re.findall(r"^```python\n(.*?)^```", text, re.MULTILINE | re.DOTALL)
    return [block for block in blocks if block.partition("\n")[0] != "# not run"]


@pytest.mark.parametrize("name", NAMES)
def test_document(name: str) -> None:
    """Given a document, when read, then its title, links and wording are correct."""
    path = ROOT / "docs" / name
    text = path.read_text(encoding="utf-8")
    assert text.startswith("# ")
    for link in re.findall(r"\]\(([^)]+)\)", text):
        target = link.partition("#")[0]
        if target and not target.startswith("https://"):
            assert (path.parent / target).is_file(), link
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in text


def test_links_to_documents() -> None:
    """Given the metadata and readme, when read, then they link the documents by https."""
    text = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    urls = tomllib.loads(text)["project"]["urls"]
    readme = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
    for key, name in zip(("Install", "Wheels", "Python notes"), NAMES, strict=True):
        assert urls[key] == f"{URL}docs/{name}"
        assert f"({URL}docs/{name})" in readme
    assert urls["Changelog"] == f"{URL}CHANGELOG.md"
    assert (ROOT / "CHANGELOG.md").is_file()


@pytest.mark.parametrize("name", EXAMPLES)
def test_python_blocks_run(name: str) -> None:
    """Given the Python blocks of a document, when each runs, then it ends without an error."""
    blocks = python_blocks(name)
    assert blocks
    for block in blocks:
        subprocess.run([sys.executable, "-"], input=block, check=True, text=True, timeout=10)
