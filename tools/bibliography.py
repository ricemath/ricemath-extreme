#!/usr/bin/env python3
"""Bibliography register: check and write.

Usage: python3 -I tools/bibliography.py (--check | --write) [--root DIR]

Reads docs/bibliography/{works.toml,functions.toml,first-gaps.txt,modules.txt},
docs/missing-citations.txt and docs/methods/*.md. Standard library only.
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
    0: "Not read by the authors of this library. It is named as a source and no formula was taken from it.",
    1: "Read through another work (a cited summary), not in the original.",
    2: "Read in the original.",
}
REF_BEGIN = "/// # References"
REF_END = "/// <!-- end references -->"


def split_gap_line(line):
    name, _, reason = line.partition("\t")
    return name.strip(), reason.strip()


def load(root):
    def toml(rel):
        p = root / rel
        return tomllib.loads(p.read_text(encoding="utf-8")) if p.exists() else {}

    def lines(rel):
        p = root / rel
        if not p.exists():
            return []
        return [x for x in p.read_text(encoding="utf-8").splitlines() if x.strip() and not x.startswith("#")]

    d = {
        "works": toml("docs/bibliography/works.toml"),
        "funcs": toml("docs/bibliography/functions.toml"),
        "gaps": dict(split_gap_line(x) for x in lines("docs/missing-citations.txt")),
        "first": {x.strip() for x in lines("docs/bibliography/first-gaps.txt")},
        "modules": [x.strip() for x in lines("docs/bibliography/modules.txt")],
    }
    return d


def public_fns(root, files):
    """name -> (file, 0-based line of `pub fn`). Methods are `Type::name`."""
    out = {}
    for rel in files:
        for n, i in scan((root / rel).read_text(encoding="utf-8")):
            out[n] = (rel, i)
    return out


def scan(src):
    out = []
    if True:
        cur = None
        text = src.splitlines()
        for i, line in enumerate(text):
            m = re.match(r"impl(?:<[^>]*>)?\s+(\w+)", line)
            if m and " for " not in line:
                cur = m.group(1)
            elif line.startswith("impl") or line.startswith("}"):
                cur = None
            m = re.match(r"(\s*)pub (?:const )?fn (\w+)", line)
            if not m:
                continue
            if m.group(1) == "":
                out.append((m.group(2), i))
            elif cur and m.group(1) == "    ":
                out.append((f"{cur}::{m.group(2)}", i))
    return out


def entry_for(funcs, name):
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::")[0] + "::*")
    return None


def headings(root, target):
    """Check `docs/methods/<module>.md#<heading>`; return an error text or ''."""
    m = re.fullmatch(r"(docs/methods/[\w.-]+\.md)#([\w:-]+)", target)
    if not m:
        return f"method '{target}' must look like docs/methods/<module>.md#<heading>"
    p = root / m.group(1)
    if not p.exists():
        return f"method file {m.group(1)} is missing"
    if not re.search(rf"^#+ {re.escape(m.group(2))}\s*$", p.read_text(encoding="utf-8"), re.M):
        return f"heading '{m.group(2)}' is missing in {m.group(1)}"
    return ""


def section(root, target):
    m = re.fullmatch(r"(docs/methods/[\w.-]+\.md)#([\w:-]+)", target)
    if not m or not (root / m.group(1)).exists():
        return ""
    t = (root / m.group(1)).read_text(encoding="utf-8")
    s = re.search(rf"^(#+) {re.escape(m.group(2))}\s*$", t, re.M)
    if not s:
        return ""
    rest = t[s.end():]
    e = re.search(rf"^#{{1,{len(s.group(1))}}} ", rest, re.M)
    return rest[: e.start()] if e else rest


def is_complete(root, funcs, name, seen=()):
    e = entry_for(funcs, name)
    if not e:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        of = e.get("of", "")
        return of not in seen and is_complete(root, funcs, of, seen + (name,))
    if kind in ("definition", "derived"):
        body = section(root, e.get("method", ""))
        return bool(re.search(r"^(Definition|Derivation): \S", body, re.M))
    return any(
        r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
        for r in e.get("refs", [])
    )


def check(root, d, fns):
    errs = []
    works, funcs, gaps, first = d["works"], d["funcs"], d["gaps"], d["first"]
    for key, w in works.items():
        if w.get("kind") not in WORK_KINDS:
            errs.append(f"works.toml [{key}]: kind must be one of {sorted(WORK_KINDS)}")
        for f in ("authors", "title", "year", "checked"):
            if f not in w:
                errs.append(f"works.toml [{key}]: add `{f}`")
    for name in fns:
        if entry_for(funcs, name) is None and name not in gaps:
            errs.append(f"{name}: no entry; add [\"{name}\"] to docs/bibliography/functions.toml or a line to docs/missing-citations.txt")
    for name in list(funcs) + list(gaps):
        base = name[:-3] if name.endswith("::*") else name
        known = any(n == base or n.startswith(base + "::") for n in fns) if name.endswith("::*") else name in fns
        if not known:
            errs.append(f"{name}: does not exist in src/; remove it")
    for name in gaps:
        if name not in first:
            errs.append(f"{name}: gap name is not in docs/bibliography/first-gaps.txt (that list only gets shorter)")
        if name in fns and is_complete(root, funcs, name):
            errs.append(f"{name}: complete but in docs/missing-citations.txt; remove the line")
    for name in fns:
        if name not in gaps and entry_for(funcs, name) and not is_complete(root, funcs, name):
            errs.append(f"{name}: not complete; add `{name}<TAB>reason` to docs/missing-citations.txt")
    for name, e in funcs.items():
        if e.get("kind") not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
            continue
        if e["kind"] == "same-as":
            if e.get("of") not in funcs and e.get("of") not in fns:
                errs.append(f"{name}: `of` must name a public function")
            if e.get("refs"):
                errs.append(f"{name}: same-as has no refs")
            continue
        err = headings(root, e.get("method", ""))
        if err:
            errs.append(f"{name}: {err}")
        for r in e.get("refs", []):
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
    errs += check_specs(root, works, funcs)
    return errs


def register_read(funcs):
    best = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            best[r.get("work")] = max(best.get(r.get("work"), 0), RANK.get(r.get("read"), 0))
    return best


def check_specs(root, works, funcs):
    errs = []
    best = register_read(funcs)
    for p in sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []:
        for blk in re.findall(r"^  - source:.*(?:\n    .*)*", p.read_text(encoding="utf-8"), re.M):
            w = re.search(r"^    work: (\S+)", blk, re.M)
            rd = re.search(r"^    read: (\S+)", blk, re.M)
            if not w:
                continue
            if w.group(1) not in works:
                errs.append(f"{p.name}: citation work '{w.group(1)}' is not in works.toml")
            elif rd and RANK.get(rd.group(1), 0) > best.get(w.group(1), 0):
                errs.append(f"{p.name}: read '{rd.group(1)}' for {w.group(1)} is more than the register says")
    return errs


def cite(w):
    au = w.get("authors", [])
    s = "; ".join(au) + f" ({w.get('year')}). {w.get('title')}."
    for k in ("container", "volume", "issue", "pages", "publisher", "edition"):
        if w.get(k):
            s += f" {k} {w[k]}."
    if w.get("doi"):
        s += f" doi:{w['doi']}"
    return s


def users(funcs):
    u = {}
    for n, e in funcs.items():
        for r in e.get("refs", []):
            u.setdefault(r.get("work"), []).append(n)
    return u


def render_bib(works):
    out = []
    for k, w in works.items():
        t = {"paper": "article", "book": "book"}.get(w.get("kind"), "misc")
        out.append(f"@{t}{{{k},")
        out.append("  author = {" + " and ".join(w.get("authors", [])) + "},")
        out.append("  title = {" + w.get("title", "") + "},")
        out.append(f"  year = {{{w.get('year')}}},")
        for f in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
            if w.get(f):
                out.append(f"  {'journal' if f == 'container' else 'number' if f == 'issue' else f} = {{{w[f]}}},")
        out.append("}\n")
    return "\n".join(out)


def render_page(works, funcs):
    best, use = register_read(funcs), users(funcs)
    out = ["# Bibliography\n", "Each work, the functions that use it and what was read.",
           "Publication data were checked as the field `checked` says; that does not mean the work was read.\n"]
    for k, w in works.items():
        out.append(f"## {k}\n")
        out.append(cite(w) + "\n")
        out.append(f"Data checked: {w.get('checked')}\n")
        out.append(f"Read state: {READ_WORDS[best.get(k, 0)]}\n")
        names = ", ".join(f"`{n}`" for n in sorted(use.get(k, []))) or "none"
        out.append(f"Functions: {names}\n")
    return "\n".join(out)


def ref_lines(name, e):
    if e is None:
        return [f"/// Sources: none registered for `{name}`."]
    if e.get("kind") == "same-as":
        return [f"/// Same method as `{e.get('of')}`."]
    out = []
    for r in e.get("refs", []):
        s = f"/// - {r['work']}: {r.get('role')}, locator {r.get('locator')}, read {r.get('read')}"
        out.append(s + (f" (through {r['via']})" if r.get("via") else ""))
    if not out:
        out.append(f"/// - No outside source: kind {e.get('kind')}.")
    out.append(f"/// - Method: {e.get('method')}")
    return out


def plain_sources(name, e, gaps):
    if e is None or e.get("kind") == "same-as":
        return f"Same method as `{(e or {}).get('of', name)}`."
    refs = ", ".join(f"{r['work']} (read: {r['read']})" for r in e.get("refs", [])) or "no outside source"
    tail = " The source is not checked yet." if name in gaps else ""
    return f"{refs}. Method: {e.get('method')}.{tail}"


STRIP = re.compile(r"^[ \t]*///\n[ \t]*/// # References\n(?:.*\n)*?[ \t]*/// <!-- end references -->\n", re.M)


def render_rust(src, funcs):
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
        indent = re.match(r"\s*", lines[i]).group(0)
        body = [REF_BEGIN] + ref_lines(name, entry_for(funcs, name)) + [REF_END]
        lead = [] if lines[at - 1].strip() == "///" else [indent + "///"]
        lines[at:at] = lead + [indent + x for x in body]
    return "\n".join(lines)


def render_all(root, d, fns):
    files = {}
    funcs, gaps = d["funcs"], d["gaps"]
    files["docs/bibliography/works.bib"] = render_bib(d["works"])
    files["docs/pages/bibliography.md"] = render_page(d["works"], funcs)
    for f in sorted({f for f, _ in fns.values()}):
        files[f] = render_rust((root / f).read_text(encoding="utf-8"), funcs)
    page = root / "docs/pages/functions.md"
    if page.exists():
        t = page.read_text(encoding="utf-8")
        t = re.sub(r"^\*\*Sources:\*\* .*\n\n", "", t, flags=re.M)
        for n in fns:
            e = entry_for(funcs, n)
            pat = re.compile(rf"(^### `?{re.escape(n)}`?\n(?:.*\n)*?)(\*\*Method:\*\* .*\n)", re.M)
            t = pat.sub(lambda m: m.group(1) + m.group(2) + f"\n**Sources:** {plain_sources(n, e, gaps)}\n", t, count=1)
        files["docs/pages/functions.md"] = t
    readme = root / "README.md"
    if readme.exists():
        t = readme.read_text(encoding="utf-8")
        total = len(fns)
        gap = len([n for n in gaps if n in fns])
        line = (f"<!-- bibliography -->Sources: {total - gap} of {total} listed functions are complete "
                f"and {gap} are in the gap list; see [the bibliography](docs/pages/bibliography.md).<!-- /bibliography -->")
        if "<!-- bibliography -->" in t:
            t = re.sub(r"<!-- bibliography -->.*?<!-- /bibliography -->", lambda m: line, t, flags=re.S)
            files["README.md"] = t
    return files


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    a = ap.parse_args(argv)
    if a.check == a.write:
        print("use exactly one of --check, --write", file=sys.stderr)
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
                errs.append(f"{rel}: differs from what --write gives; run python3 -I tools/bibliography.py --write")
    for e in errs:
        print(f"bibliography: {e}", file=sys.stderr)
    if errs:
        return 1
    print(f"bibliography: ok ({len(fns)} public functions)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
