"""Check the rustdoc sections of each public function.

Use: python3 -I tools/lint/check_fn_docs.py [ROOT]. Standard library only. Reads ROOT/src/**/*.rs
(ROOT defaults to this repository). Each `pub fn` needs the
headings `# Usage`, `# Examples` and `# See also` in the `///` block above it, and `# Errors` when
it returns a `Result`. A heading inside a code fence does not count. Prints `file:line` and the
missing sections; exit 1 when a section is missing or when no public function is found.
"""

import pathlib
import re
import sys

PUB_FN = re.compile(r'^\s*pub\s+(?:(?:const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*fn\s+(\w+)')
REQUIRED = ("Usage", "Examples", "See also")


def doc_block(lines: list[str], index: int) -> list[str]:
    """Return the `///` lines above line `index`, without the marker; skip attributes."""
    docs: list[str] = []
    i = index - 1
    while i >= 0:
        line = lines[i].strip()
        if line.startswith("///"):
            docs.append(line[3:].strip())
        elif line.endswith("]") and not line.startswith("//"):
            while i > 0 and not lines[i].strip().startswith("#["):
                i -= 1
            if not lines[i].strip().startswith("#["):
                break
        elif not line.startswith("//") or line.startswith("//!"):
            break
        i -= 1
    return docs[::-1]


def headings(docs: list[str]) -> set[str]:
    """Return the level-1 headings of a doc block that are outside code fences."""
    found, fenced = set(), False
    for line in docs:
        if line.startswith(("```", "~~~")):
            fenced = not fenced
        elif not fenced and line.startswith("# "):
            found.add(line[2:].strip())
    return found


def returns_result(signature: str) -> bool:
    """Tell whether the type after the parameter list of a signature is a `Result`."""
    # `->` is removed from the depth count: its `>` does not close a generic list.
    text = signature.replace("->", "\0\0")
    angle = paren = 0
    for i, char in enumerate(text):
        angle += {"<": 1, ">": -1}.get(char, 0)
        if angle == 0 or paren:
            paren += {"(": 1, ")": -1}.get(char, 0)
            if char == ")" and paren == 0:
                tail = signature[i + 1:]
                return re.match(r"\s*->\s*(?:\w+::)*\w*Result\b", tail) is not None
    return False


def check_file(path: pathlib.Path, name: str) -> tuple[int, list[str]]:
    """Return the count of public functions of a file and one line for each fault."""
    lines = path.read_text(encoding="utf-8").splitlines()
    count, faults = 0, []
    for index, line in enumerate(lines):
        match = PUB_FN.match(line)
        if not match:
            continue
        count += 1
        signature = "\n".join(lines[index:]).split("{", 1)[0]
        needed: list[str] = list(REQUIRED)
        if returns_result(signature):
            needed.append("Errors")
        found = headings(doc_block(lines, index))
        missing = [f"# {section}" for section in needed if section not in found]
        if missing:
            faults.append(f"{name}:{index + 1}: {match[1]}: missing {', '.join(missing)}")
    return count, faults


def main() -> None:
    """Check each source file; exit 1 on a fault."""
    here = pathlib.Path(__file__).resolve().parents[2]
    root = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else here
    total, faults = 0, []
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated forms inherit documentation from the checked handwritten function.
        if "generated" in path.relative_to(root / "src").parts:
            continue
        count, found = check_file(path, path.relative_to(root).as_posix())
        total += count
        faults += found
    for fault in faults:
        print(fault)
    if faults or not total:
        print(f"check_fn_docs: {len(faults)} of {total} public functions fail", file=sys.stderr)
        sys.exit(1)
    print(f"check_fn_docs: {total} public functions have their sections")


if __name__ == "__main__":
    main()
