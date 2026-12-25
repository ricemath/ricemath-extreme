"""Bibliography register: check and write (standard library only).

Usage: python3 -I tools/bibliography.py (--check | --write) [--root DIR]

Reads docs/bibliography/{works.toml,functions.toml,first-gaps.txt,modules.txt},
docs/missing-citations.txt and docs/methods/*.md.
--write makes works.bib, docs/pages/bibliography.md, the "# References" part of each
rustdoc, the "Sources" line of each function in docs/pages/functions.md and the
counts line of README.md. --check fails when a rule is broken or a written file differs.
"""

import argparse
import re
import sys
import tomllib
from pathlib import Path

RANK = {"none": 0, "via": 1, "direct": 2}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READ_WORDS = {
    0: "Not read by the authors of this library. It is named as a source and no formula was "
    "taken from it.",
    1: "Read through another work (a cited summary), not in the original.",
    2: "Read in the original.",
}
REF_BEGIN = "/// # References"
REF_END = "/// <!-- end references -->"
METHOD_RE = re.compile(r"(docs/methods/[\w.-]+\.md)#([\w:-]+)")
STRIP = re.compile(
    r"^[ \t]*///\n[ \t]*/// # References\n(?:.*\n)*?[ \t]*/// <!-- end references -->\n",
    re.MULTILINE,
)
WRITE_HINT = "run python3 -I tools/bibliography.py --write"


def _lines(root: Path, rel: str) -> list[str]:
    """Return the lines of a text file that are not empty and not comments."""
    p = root / rel
    if not p.exists():
        return []
    text = p.read_text(encoding="utf-8").splitlines()
    return [x for x in text if x.strip() and not x.startswith("#")]


def _toml(root: Path, rel: str) -> dict:
    """Return a TOML file as a dict (empty when the file is missing)."""
    p = root / rel
    return tomllib.loads(p.read_text(encoding="utf-8")) if p.exists() else {}


def load(root: Path) -> dict:
    """Read the register files of a root folder."""
    gaps = {}
    for line in _lines(root, "docs/missing-citations.txt"):
        name, _, reason = line.partition("\t")
        gaps[name.strip()] = reason.strip()
    return {
        "works": _toml(root, "docs/bibliography/works.toml"),
        "funcs": _toml(root, "docs/bibliography/functions.toml"),
        "gaps": gaps,
        "first": {x.strip() for x in _lines(root, "docs/bibliography/first-gaps.txt")},
        "modules": [x.strip() for x in _lines(root, "docs/bibliography/modules.txt")],
    }


def scan(src: str) -> list[tuple[str, int]]:
    """Return (name, 0-based line) of each public function; methods are `Type::name`."""
    out = []
    cur = None
    for i, line in enumerate(src.splitlines()):
        m = re.match(r"impl(?:<[^>]*>)?\s+(\w+)", line)
        if m and " for " not in line:
            cur = m.group(1)
        elif line.startswith(("impl", "}")):
            cur = None
        m = re.match(r"(\s*)pub (?:const )?fn (\w+)", line)
        if not m:
            continue
        if m.group(1) == "":
            out.append((m.group(2), i))
        elif cur and m.group(1) == "    ":
            out.append((f"{cur}::{m.group(2)}", i))
    return out


def public_fns(root: Path, files: list[str]) -> dict[str, tuple[str, int]]:
    """Return name -> (file, line) for each public function of the listed files."""
    out = {}
    for rel in files:
        for n, i in scan((root / rel).read_text(encoding="utf-8")):
            out[n] = (rel, i)
    return out


def entry_for(funcs: dict, name: str) -> dict | None:
    """Return the entry of a function, or the `Type::*` entry that covers it."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::", maxsplit=1)[0] + "::*")
    return None


def method_error(root: Path, target: str) -> str:
    """Return a fault text for `docs/methods/<module>.md#<heading>`, or an empty text."""
    m = METHOD_RE.fullmatch(target)
    if not m:
        return f"method '{target}' must look like docs/methods/<module>.md#<heading>"
    p = root / m.group(1)
    if not p.exists():
        return f"method file {m.group(1)} is missing"
    head = rf"^#+ {re.escape(m.group(2))}\s*$"
    if not re.search(head, p.read_text(encoding="utf-8"), re.MULTILINE):
        return f"heading '{m.group(2)}' is missing in {m.group(1)}"
    return ""


def section(root: Path, target: str) -> str:
    """Return the text of one method section."""
    m = METHOD_RE.fullmatch(target)
    if not m or not (root / m.group(1)).exists():
        return ""
    t = (root / m.group(1)).read_text(encoding="utf-8")
    s = re.search(rf"^(#+) {re.escape(m.group(2))}\s*$", t, re.MULTILINE)
    if not s:
        return ""
    rest = t[s.end() :]
    e = re.search(rf"^#{{1,{len(s.group(1))}}} ", rest, re.MULTILINE)
    return rest[: e.start()] if e else rest


def is_complete(root: Path, funcs: dict, name: str, seen: tuple = ()) -> bool:
    """Say whether a function is complete (see docs/bibliography/README.md)."""
    e = entry_for(funcs, name)
    if not e:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        of = e.get("of", "")
        return of not in seen and is_complete(root, funcs, of, (*seen, name))
    if kind in ("definition", "derived"):
        body = section(root, e.get("method", ""))
        return bool(re.search(r"^(Definition|Derivation): \S", body, re.MULTILINE))
    return any(
        r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
        for r in e.get("refs", [])
    )


def check_works(works: dict) -> list[str]:
    """Return the faults of works.toml."""
    errs = []
    for key, w in works.items():
        if w.get("kind") not in WORK_KINDS:
            errs.append(f"works.toml [{key}]: kind must be one of {sorted(WORK_KINDS)}")
        errs.extend(
            f"works.toml [{key}]: add `{f}`"
            for f in ("authors", "title", "year", "checked")
            if f not in w
        )
    return errs


def exists_in_src(name: str, fns: dict) -> bool:
    """Say whether a register name (or a `Type::*` name) is a function of src/."""
    if name.endswith("::*"):
        return any(n.startswith(name[:-1]) for n in fns)
    return name in fns


def check_names(root: Path, d: dict, fns: dict) -> list[str]:
    """Return the faults of the lists: missing entries, gaps, unknown names."""
    funcs, gaps = d["funcs"], d["gaps"]
    errs = [
        f"{name}: no entry; add a table to docs/bibliography/functions.toml "
        "or a line to docs/missing-citations.txt"
        for name in fns
        if entry_for(funcs, name) is None and name not in gaps
    ]
    errs.extend(
        f"{name}: does not exist in src/; remove it"
        for name in (*funcs, *gaps)
        if not exists_in_src(name, fns)
    )
    for name in gaps:
        if name not in d["first"]:
            errs.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt "
                "(that list only gets shorter)"
            )
        if name in fns and is_complete(root, funcs, name):
            errs.append(f"{name}: complete but in docs/missing-citations.txt; remove the line")
    errs.extend(
        f"{name}: not complete; add `{name}<TAB>reason` to docs/missing-citations.txt"
        for name in fns
        if name not in gaps and entry_for(funcs, name) and not is_complete(root, funcs, name)
    )
    return errs


def check_ref(name: str, r: dict, works: dict) -> list[str]:
    """Return the faults of one ref."""
    errs = []
    if r.get("work") not in works:
        errs.append(f"{name}: ref names no work '{r.get('work')}'; add it to works.toml")
    if r.get("read") not in RANK:
        errs.append(f"{name}: ref read must be direct, via or none")
    if r.get("role") not in ROLES:
        errs.append(f"{name}: ref role must be one of {sorted(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in works:
        errs.append(f"{name}: read = via needs `via` = the key of the work that was read")
    if r.get("read") in ("direct", "via") and r.get("locator") in (None, "", "missing"):
        errs.append(f"{name}: a direct or via ref needs a locator (page, section or equation)")
    return errs


def check_entries(root: Path, d: dict, fns: dict) -> list[str]:
    """Return the faults of each entry of functions.toml."""
    errs = []
    for name, e in d["funcs"].items():
        if e.get("kind") not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
        elif e["kind"] == "same-as":
            if e.get("of") not in d["funcs"] and e.get("of") not in fns:
                errs.append(f"{name}: `of` must name a public function")
            if e.get("refs"):
                errs.append(f"{name}: same-as has no refs")
        else:
            err = method_error(root, e.get("method", ""))
            if err:
                errs.append(f"{name}: {err}")
            for r in e.get("refs", []):
                errs.extend(check_ref(name, r, d["works"]))
    return errs


def register_read(funcs: dict) -> dict[str, int]:
    """Return the strongest read rank of each work, over all refs."""
    best: dict[str, int] = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            w = r.get("work")
            best[w] = max(best.get(w, 0), RANK.get(r.get("read"), 0))
    return best


def check_specs(root: Path, works: dict, funcs: dict) -> list[str]:
    """Return the faults of the spec citations that carry a `work:` key."""
    errs = []
    best = register_read(funcs)
    specs = sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []
    for p in specs:
        text = p.read_text(encoding="utf-8")
        for blk in re.findall(r"^  - source:.*(?:\n    .*)*", text, re.MULTILINE):
            w = re.search(r"^    work: (\S+)", blk, re.MULTILINE)
            rd = re.search(r"^    read: (\S+)", blk, re.MULTILINE)
            if not w:
                continue
            if w.group(1) not in works:
                errs.append(f"{p.name}: citation work '{w.group(1)}' is not in works.toml")
            elif rd and RANK.get(rd.group(1), 0) > best.get(w.group(1), 0):
                errs.append(
                    f"{p.name}: read '{rd.group(1)}' for {w.group(1)} "
                    "is more than the register says"
                )
    return errs


def check(root: Path, d: dict, fns: dict) -> list[str]:
    """Return every fault of the register."""
    return [
        *check_works(d["works"]),
        *check_names(root, d, fns),
        *check_entries(root, d, fns),
        *check_specs(root, d["works"], d["funcs"]),
    ]


def cite(w: dict) -> str:
    """Return one citation line of a work."""
    s = "; ".join(w.get("authors", [])) + f" ({w.get('year')}). {w.get('title')}."
    for k in ("container", "volume", "issue", "pages", "publisher", "edition"):
        if w.get(k):
            s += f" {k} {w[k]}."
    if w.get("doi"):
        s += f" doi:{w['doi']}"
    return s


def render_bib(works: dict) -> str:
    """Return works.bib."""
    names = {"container": "journal", "issue": "number"}
    out = []
    for k, w in works.items():
        t = {"paper": "article", "book": "book"}.get(w.get("kind"), "misc")
        out.extend((f"@{t}{{{k},", "  author = {" + " and ".join(w.get("authors", [])) + "},"))
        out.extend(("  title = {" + w.get("title", "") + "},", f"  year = {{{w.get('year')}}},"))
        keys = ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url")
        out.extend(f"  {names.get(f, f)} = {{{w[f]}}}," for f in keys if w.get(f))
        out.append("}\n")
    return "\n".join(out)


def render_page(works: dict, funcs: dict) -> str:
    """Return docs/pages/bibliography.md."""
    best = register_read(funcs)
    use: dict[str, list[str]] = {}
    for n, e in funcs.items():
        for r in e.get("refs", []):
            use.setdefault(r.get("work"), []).append(n)
    out = [
        "# Bibliography\n",
        "Each work, the functions that use it and what was read.",
        (
            "Publication data were checked as the field `checked` says; "
            "that does not mean the work was read.\n"
        ),
    ]
    for k, w in works.items():
        names = ", ".join(f"`{n}`" for n in sorted(use.get(k, []))) or "none"
        out += [
            f"## {k}\n",
            cite(w) + "\n",
            f"Data checked: {w.get('checked')}\n",
            f"Read state: {READ_WORDS[best.get(k, 0)]}\n",
            f"Functions: {names}\n",
        ]
    return "\n".join(out)


def ref_lines(name: str, e: dict | None) -> list[str]:
    """Return the rustdoc lines of the `# References` part of a function."""
    if e is None:
        return [f"/// Sources: none registered for `{name}`."]
    if e.get("kind") == "same-as":
        return [f"/// Same method as `{e.get('of')}`."]
    out = []
    for r in e.get("refs", []):
        s = f"/// - `{r['work']}`: {r.get('role')}, locator {r.get('locator')}, "
        s += f"read {r.get('read')}"
        out.append(s + (f" (through {r['via']})" if r.get("via") else ""))
    if not out:
        out.append(f"/// - No outside source: kind {e.get('kind')}.")
    out.append(f"/// - Method: `{e.get('method')}`")
    return out


def plain_sources(name: str, e: dict | None, gaps: dict) -> str:
    """Return the text of the `Sources` line of a function page."""
    if e is None or e.get("kind") == "same-as":
        return f"Same method as `{(e or {}).get('of', name)}`."
    refs = ", ".join(f"{r['work']} (read: {r['read']})" for r in e.get("refs", []))
    tail = " The source is not checked yet." if name in gaps else ""
    return f"{refs or 'no outside source'}. Method: {e.get('method')}.{tail}"


def render_rust(src: str, funcs: dict) -> str:
    """Put the managed `# References` block into the rustdoc of each public function."""
    lines = STRIP.sub("", src).split("\n")
    for name, i in sorted(scan("\n".join(lines)), key=lambda x: -x[1]):
        j = i
        while j > 0 and lines[j - 1].lstrip().startswith("#["):
            j -= 1
        k = j
        while k > 0 and lines[k - 1].lstrip().startswith("///"):
            k -= 1
        stripped = [b.strip() for b in lines[k:j]]
        at = k + stripped.index("/// # See also") if "/// # See also" in stripped else j
        indent = lines[i][: len(lines[i]) - len(lines[i].lstrip())]
        body = [REF_BEGIN, *ref_lines(name, entry_for(funcs, name)), REF_END]
        lead = [] if lines[at - 1].strip() == "///" else [indent + "///"]
        lines[at:at] = lead + [indent + x for x in body]
    return "\n".join(lines)


def render_page_sources(text: str, fns: dict, funcs: dict, gaps: dict) -> str:
    """Return docs/pages/functions.md with one `Sources` line for each function."""
    text = re.sub(r"^\*\*Sources:\*\* .*\n\n", "", text, flags=re.MULTILINE)
    for n in fns:
        line = f"**Sources:** {plain_sources(n, entry_for(funcs, n), gaps)}"
        head = rf"(^### `?{re.escape(n)}`?\n(?:.*\n)*?)(\*\*Method:\*\* .*\n)"
        pat = re.compile(head, re.MULTILINE)
        text = pat.sub(lambda m, ln=line: f"{m.group(1)}{m.group(2)}\n{ln}\n", text, count=1)
    return text


def render_all(root: Path, d: dict, fns: dict) -> dict[str, str]:
    """Return the text of each written file, by path."""
    funcs, gaps = d["funcs"], d["gaps"]
    files = {
        "docs/bibliography/works.bib": render_bib(d["works"]),
        "docs/pages/bibliography.md": render_page(d["works"], funcs),
    }
    for f in sorted({f for f, _ in fns.values()}):
        files[f] = render_rust((root / f).read_text(encoding="utf-8"), funcs)
    page = root / "docs/pages/functions.md"
    if page.exists():
        files["docs/pages/functions.md"] = render_page_sources(
            page.read_text(encoding="utf-8"), fns, funcs, gaps
        )
    readme = root / "README.md"
    if readme.exists() and "<!-- bibliography -->" in readme.read_text(encoding="utf-8"):
        gap = len([n for n in gaps if n in fns])
        line = (
            f"<!-- bibliography -->Sources: {len(fns) - gap} of {len(fns)} listed functions "
            f"are complete and {gap} are in the gap list; "
            "see [the bibliography](https://github.com/ricemath/ricemath-extreme/"
            "blob/main/docs/pages/bibliography.md).<!-- /bibliography -->"
        )
        t = readme.read_text(encoding="utf-8")
        files["README.md"] = re.sub(
            r"<!-- bibliography -->.*?<!-- /bibliography -->", lambda _: line, t, flags=re.DOTALL
        )
    return files


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    a = ap.parse_args(argv)
    if a.check == a.write:
        sys.stderr.write("use exactly one of --check, --write\n")
        return 2
    root = Path(a.root)
    d = load(root)
    fns = public_fns(root, d["modules"])
    if a.write:
        for rel, text in render_all(root, d, fns).items():
            (root / rel).write_text(text, encoding="utf-8")
        return 0
    errs = check(root, d, fns)
    if not errs:
        for rel, text in render_all(root, d, fns).items():
            p = root / rel
            if not p.exists() or p.read_text(encoding="utf-8") != text:
                errs.append(f"{rel}: differs from what --write gives; {WRITE_HINT}")
    for e in errs:
        sys.stderr.write(f"bibliography: {e}\n")
    if not errs:
        sys.stdout.write(f"bibliography: ok ({len(fns)} public functions)\n")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
