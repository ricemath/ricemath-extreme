#!/usr/bin/env python3
"""Check the user pages of the repository (standard library only).

Run `python3 -I tools/check_pages.py` from the repository root, or add `--self-test`.
Rules are in the task row EXTREME-PAGES-1; the Languages line and the footer below
are the single copy that every page must hold.
"""
import os
import re
import sys
import tempfile

LANGS = "**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-extreme/blob/main/docs/pages/under-construction.md#vb)"
FOOTER = "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option."
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
NO_RELEASE_NOTES = ("functions.md", "under-construction.md")


def norm(name):
    return name.replace("_", "").replace("`", "").strip().lower()


def public_names(root):
    """Names re-exported from the crate root (`pub use module::{a, b};`)."""
    text = open(os.path.join(root, "src/lib.rs"), encoding="utf-8").read()
    names = []
    for body in re.findall(r"^pub use [\w:]+::\{?([^;}]*)\}?;", text, re.M):
        names += [n.strip() for n in body.split(",") if re.fullmatch(r"[a-z][a-z0-9_]*", n.strip())]
    return names


def sections(text):
    """Map the normalised header text to the text below it, up to the next header."""
    out, key, buf = {}, None, []
    for line in text.splitlines():
        m = re.match(r"#{1,6}\s+(.*)", line)
        if m:
            if key is not None:
                out.setdefault(key, "\n".join(buf))
            key, buf = norm(m.group(1)), []
        elif key is not None:
            buf.append(line)
    if key is not None:
        out.setdefault(key, "\n".join(buf))
    return out


def plain_words(body):
    """The 'In plain words' paragraph at the start of a section body, or None."""
    m = re.search(r"\*\*In plain words:\*\*[^\n]*(?:\n(?!\s*\n)[^\n]*)*", body)
    return m.group(0).strip() if m else None


def check_reference(root):
    """Each public function has a ### header and a plain-words paragraph in functions.md."""
    path = os.path.join(root, "docs/pages/functions.md")
    text = open(path, encoding="utf-8").read()
    headers = {norm(h) for h in re.findall(r"^###\s+(.*)$", text, re.M)}
    secs = sections(text)
    errs = []
    for name in public_names(root):
        if norm(name) not in headers:
            errs.append(f"docs/pages/functions.md: no ### header for {name}")
        elif not plain_words(secs.get(norm(name), "")):
            errs.append(f"docs/pages/functions.md: no 'In plain words' paragraph for {name}")
    return errs


def reference_words(root):
    text = open(os.path.join(root, "docs/pages/functions.md"), encoding="utf-8").read()
    return {k: plain_words(v) for k, v in sections(text).items() if plain_words(v)}


def check_page(rel, text, ref):
    """Faults of one page. A page without the user-page line is not checked."""
    if MARK not in text:
        return []
    errs = []
    if LANGS not in text:
        errs.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{rel}: the footer text is missing or changed")
    base = os.path.basename(rel)
    if base not in NO_RELEASE_NOTES and "\n## Release notes" not in "\n" + text:
        errs.append(f"{rel}: no '## Release notes' section")
    cut = text.rfind("\n## Technical notes")
    body = text if cut < 0 else text[:cut]
    for word in BANNED:
        if word in body:
            errs.append(f"{rel}: banned text '{word}' outside '## Technical notes'")
    if base in NO_RELEASE_NOTES:
        return errs
    secs = sections(text)
    skipped = set()
    for m in re.finditer(r"^Not in this language:\s*(.*)$", text, re.M):
        skipped |= {norm(n) for n in re.split(r"[,\s]+", m.group(1)) if n}
    for key, words in ref.items():
        hit = key if key in secs else ("new" + key if "new" + key in secs else None)
        if hit is None:
            if key not in skipped:
                errs.append(f"{rel}: function {key} is neither documented nor in 'Not in this language'")
        elif words not in secs[hit]:
            errs.append(f"{rel}: the 'In plain words' paragraph of {key} differs from functions.md")
    return errs


def page_files(root):
    files = [p for p in PAGES]
    for d in ("docs", "docs/pages"):
        full = os.path.join(root, d)
        if os.path.isdir(full):
            files += [f"{d}/{f}" for f in sorted(os.listdir(full)) if f.endswith(".md")]
    return [f for f in files if os.path.isfile(os.path.join(root, f))]


def run(root):
    errs = check_reference(root)
    ref = reference_words(root)
    for rel in page_files(root):
        errs += check_page(rel, open(os.path.join(root, rel), encoding="utf-8").read(), ref)
    return errs


def write(root, rel, text):
    path = os.path.join(root, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def self_test():
    para = "**In plain words:** Tells you how long to cut a rafter."
    ref_page = f"# x\n{LANGS}\n\n### rafter_length\n\n{para}\n\n**Inputs:** a\n\n{FOOTER}\n{MARK}\n"
    good = f"# Go\n{LANGS}\n\n### NewRafterLength\n\n{para}\n\n## Release notes\n\nNone.\n\n{FOOTER}\n{MARK}\n"

    def build(page, ref=ref_page):
        root = tempfile.mkdtemp()
        write(root, "src/lib.rs", "pub use roof::{rafter_length, pitch};\n")
        write(root, "docs/pages/functions.md", ref)
        write(root, "go/README.md", page)
        return run(root)

    def fails(label, errs, needle):
        assert any(needle in e for e in errs), f"{label}: expected '{needle}' in {errs}"

    # The reference has no section for `pitch`.
    fails("missing reference", build(good), "no ### header for pitch")
    ref_ok = ref_page + f"\n### pitch\n\n**In plain words:** Tells you the slope.\n"
    ref_ok = ref_ok.replace(f"{FOOTER}\n{MARK}\n", "") + f"\n{FOOTER}\n{MARK}\n"
    page_ok = good.replace("## Release notes", "Not in this language: pitch\n\n## Release notes")
    assert build(page_ok, ref_ok) == [], build(page_ok, ref_ok)
    fails("function left out", build(good, ref_ok), "function pitch is neither documented")
    fails("changed words", build(page_ok.replace("rafter.", "beam."), ref_ok), "differs from functions.md")
    fails("no footer", build(page_ok.replace(FOOTER, ""), ref_ok), "footer")
    fails("no languages", build(page_ok.replace(LANGS, ""), ref_ok), "Languages")
    fails("no release notes", build(page_ok.replace("## Release notes", "## Other"), ref_ok), "Release notes")
    fails("banned text", build(page_ok + "\nSee PLAN.md.\n", ref_ok), "banned text 'PLAN.md'")
    tail = page_ok.replace(f"\n{FOOTER}", "") + "\n## Technical notes\n\nSee PLAN.md.\n"
    tail += f"\n{FOOTER}\n"
    assert not any("banned" in e for e in build(tail, ref_ok)), build(tail, ref_ok)
    assert check_page("x.md", "no marker, PLAN.md", {}) == []
    print("self-test ok")


def main():
    if "--self-test" in sys.argv:
        self_test()
        return 0
    errs = run(".")
    for e in errs:
        print(f"check_pages: {e}")
    if not errs:
        print("check_pages: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
