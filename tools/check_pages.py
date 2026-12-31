"""Check the user pages: python3 -I tools/check_pages.py [--self-test]. One copy of LANGS."""

import pathlib
import re
import sys
import tempfile

BASE = "https://github.com/ricemath/ricemath-extreme/blob/main"
ITEMS = [
    ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
    ("R", "r/README.md"), ("Perl", "docs/perl.md"),
    ("Java", "java/README.md"), ("Ada", "docs/ada.md"),
    ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"), ("COBOL", "cobol/README.md"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"), ("Excel", "docs/excel.md"),
    ("PHP", "php/README.md"), ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"),
]
LANGS = "**Languages:** " + " | ".join(f"[{label}]({BASE}/{path})" for label, path in ITEMS)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}/LICENSE-MIT) or the [Apache Licence 2.0]({BASE}/LICENSE-APACHE), "
    "at your option."
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
         "fortran/README.md", "cobol/README.md", "java/README.md", "csharp/README.md",
         "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"]
PREP = "<!-- package: in preparation -->"
NO_NOTES = ("functions.md", "under-construction.md")
PLAIN = re.compile(r"\*\*In plain words:\*\*[^\n]*(?:\n(?!\s*\n)[^\n]*)*")


def norm(name: str) -> str:
    """Return a name without case, without `_` and without backticks."""
    return name.replace("_", "").replace("`", "").strip().lower()


def public_names(root: pathlib.Path) -> list[str]:
    """Return the names that the crate root re-exports with `pub use module::{a, b};`."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    # Generated forms inherit their plain function's page; handwritten exports stay checked.
    generated = {
        name for path in (root / "src/generated").rglob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    names: list[str] = []
    for body in re.findall(r"^pub use [\w:]+::\{?([^;}]*)\}?;", text, re.MULTILINE):
        names.extend(n.strip() for n in body.split(",") if re.fullmatch(r"[a-z]\w*", n.strip()))
    return [name for name in names if name not in generated]


def sections(text: str) -> dict[str, str]:
    """Map the normalised header text to the text below it, up to the next header."""
    out: dict[str, str] = {}
    key, buf = None, []
    for line in [*text.splitlines(), "# end"]:
        match = re.match(r"#{1,6}\s+(.*)", line)
        if match:
            if key is not None:
                out.setdefault(key, "\n".join(buf))
            key, buf = norm(match.group(1)), []
        else:
            buf.append(line)
    return out


def plain_words(body: str) -> str | None:
    """Return the 'In plain words' paragraph of a section body, or None."""
    match = PLAIN.search(body)
    return match.group(0).strip() if match else None


def reference(root: pathlib.Path) -> dict[str, str]:
    """Return the plain-words paragraph of each ### section of functions.md."""
    text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    found = ((k, plain_words(v)) for k, v in sections(text).items())
    return {k: v for k, v in found if v}


def check_reference(root: pathlib.Path) -> list[str]:
    """Return a fault for each public function without a header or a plain-words paragraph."""
    text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    headers = {norm(h) for h in re.findall(r"^###\s+(.*)$", text, re.MULTILINE)}
    words = reference(root)
    f = "docs/pages/functions.md"
    names = public_names(root)
    return [f"{f}: no ### header for {n}" for n in names if norm(n) not in headers] + [
        f"{f}: no 'In plain words' paragraph for {n}"
        for n in names if norm(n) in headers and norm(n) not in words
    ]


def check_frame(rel: str, text: str) -> list[str]:
    """Return the faults of the Languages line, footer, release notes and banned text."""
    errs = [f"{rel}: the {n} is missing or changed" for n, t in
            (("Languages line", LANGS), ("footer text", FOOTER)) if t not in text]
    if not rel.endswith(NO_NOTES) and "\n## Release notes" not in "\n" + text:
        errs.append(f"{rel}: no '## Release notes' section")
    cut = text.rfind("\n## Technical notes")
    body = text if cut < 0 else text[:cut]
    errs.extend(
        f"{rel}: banned text '{w}' outside '## Technical notes'" for w in BANNED if w in body
    )
    return errs


def check_functions(rel: str, text: str, ref: dict[str, str]) -> list[str]:
    """Return the faults of the function sections of one page."""
    secs = sections(text)
    skipped: set[str] = set()
    for match in re.finditer(r"^Not in this language:\s*(.*)$", text, re.MULTILINE):
        skipped |= {norm(n) for n in re.split(r"[,\s]+", match.group(1)) if n}
    errs = []
    for key, words in ref.items():
        hit = next((k for k in (key, "new" + key) if k in secs), None)
        if hit is None and key not in skipped:
            errs.append(f"{rel}: function {key} is not documented, not in 'Not in this language'")
        elif hit is not None and words not in secs[hit]:
            errs.append(f"{rel}: the 'In plain words' paragraph of {key} differs from functions.md")
    return errs


def check_page(rel: str, text: str, ref: dict[str, str]) -> list[str]:
    """Return the faults of one page. A page without the user-page line is not checked."""
    if MARK not in text:
        return []
    more = [] if rel.endswith(NO_NOTES) or PREP in text else check_functions(rel, text, ref)
    return check_frame(rel, text) + more


def page_files(root: pathlib.Path) -> list[str]:
    """Return the page paths that exist, relative to the root."""
    files = [*PAGES]
    for folder in ("docs", "docs/pages"):
        files.extend(f"{folder}/{p.name}" for p in sorted((root / folder).glob("*.md")))
    return [f for f in files if (root / f).is_file()]


GUIDE = "docs/guide/numbers-with-an-uncertainty.md"


def check_guide(root: pathlib.Path) -> list[str]:
    """Return the faults of the uncertainty guide page, when it exists."""
    path = root / GUIDE
    if not path.is_file():
        return []
    text = path.read_text(encoding="utf-8")
    heads = [h for h in text.splitlines() if h.startswith("## ")]
    errs = [f"{GUIDE}: banned text '{w}'" for w in BANNED if w in text]
    if len(heads) < 2 or heads[1] != "## Without uncertainty nothing changes":
        errs.append(f"{GUIDE}: the second section is not 'Without uncertainty nothing changes'")
    index = root / "docs/guide/index.md"
    text = index.read_text(encoding="utf-8") if index.is_file() else None
    if text is not None and "numbers-with-an-uncertainty.md" not in text:
        errs.append("docs/guide/index.md: no link to the uncertainty guide")
    return errs


def run(root: pathlib.Path) -> list[str]:
    """Return all faults of the repository at `root`."""
    errs, ref = check_reference(root) + check_guide(root), reference(root)
    for rel in page_files(root):
        errs += check_page(rel, (root / rel).read_text(encoding="utf-8"), ref)
    return errs


def build(page: str, ref: str, where: str = "go/README.md") -> list[str]:
    """Make a small repository in a temporary folder and return its faults."""
    root = pathlib.Path(tempfile.mkdtemp())
    for rel, text in (("src/lib.rs", "pub use roof::{rafter_length, pitch};\n"),
                      ("docs/pages/functions.md", ref), (where, page)):
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text, encoding="utf-8")
    return run(root)


def expect(label: str, errs: list[str], needle: str) -> None:
    """Fail the self-test when no fault holds `needle` (or when any fault exists for '')."""
    if (needle and not any(needle in e for e in errs)) or (not needle and errs):
        message = f"self-test {label}: expected '{needle}' in {errs}"
        raise SystemExit(message)


def self_test() -> None:
    """Run each fault case on a small repository."""
    para = "**In plain words:** Tells you how long to cut a rafter."
    ref1 = f"# x\n{LANGS}\n\n### rafter_length\n\n{para}\n\n**Inputs:** a\n\n{FOOTER}\n{MARK}\n"
    ref = ref1.replace(f"{FOOTER}\n", "### pitch\n\n**In plain words:** Tells you the slope.\n\n"
                       + FOOTER + "\n")
    good = f"# Go\n{LANGS}\n\n### NewRafterLength\n\n{para}\n\n## Release notes\n\n"
    good += f"{FOOTER}\n{MARK}\n"
    ok = good.replace("## Release notes", "Not in this language: pitch\n\n## Release notes")
    expect("reference", build(good, ref1), "no ### header for pitch")
    expect("good page", build(ok, ref), "")
    expect("left out", build(good, ref), "function pitch is not documented")
    expect("changed", build(ok.replace("rafter.", "beam."), ref), "differs from functions.md")
    for label, page, needle in (
        ("footer", ok.replace(FOOTER, ""), "footer"),
        ("languages", ok.replace(LANGS, ""), "Languages"),
        ("notes", ok.replace("## Release notes", "## Other"), "Release notes"),
        ("banned", ok + "\nSee PLAN.md.\n", "banned text 'PLAN.md'"),
    ):
        expect(label, build(page, ref), needle)
    prep = f"# Kotlin\n{LANGS}\n\n{PREP}\nThe Kotlin package is in preparation.\n\n"
    prep += f"## Release notes\n\nNo release yet.\n\n{FOOTER}\n{MARK}\n"
    expect("in preparation", build(prep, ref, "kotlin/README.md"), "")
    expect("prepared page", build(prep.replace(PREP, ""), ref, "kotlin/README.md"),
           "function pitch is not documented")
    tail = ok.replace(f"\n{FOOTER}", "") + f"\n## Technical notes\n\nSee PLAN.md.\n\n{FOOTER}\n"
    expect("technical notes", build(tail, ref), "")
    sys.stdout.write("self-test ok\n")


def main() -> int:
    """Run the self-test or the check of the repository in the current folder."""
    if "--self-test" in sys.argv:
        return self_test() or 0
    errs = run(pathlib.Path())
    sys.stdout.write("".join(f"check_pages: {e}\n" for e in errs) or "check_pages: ok\n")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
