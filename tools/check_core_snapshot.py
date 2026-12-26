#!/usr/bin/env python3
"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)
Each `file <sha256> <path>` line of SNAPSHOT is checked. A missing, extra, changed or linked file fails.
Standard library only.
"""
import hashlib
import os
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def check(folder):
    """Returns a list of problem lines (empty when the folder matches)."""
    problems = []
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap):
        return ["SNAPSHOT: missing"]
    expected = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                digest, path = parts[1].split(" ")[0], parts[2]
                expected[path] = digest
    actual = set()
    for base, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(base, name)
            if os.path.islink(full):
                problems.append(os.path.relpath(full, folder) + ": linked")
        for name in files:
            rel = os.path.relpath(os.path.join(base, name), folder).replace(os.sep, "/")
            if rel != "SNAPSHOT":
                actual.add(rel)
    for path, digest in sorted(expected.items()):
        full = os.path.join(folder, path)
        if os.path.islink(full):
            continue
        if not os.path.isfile(full):
            problems.append(path + ": missing")
            continue
        with open(full, "rb") as fh:
            got = hashlib.sha256(fh.read()).hexdigest()
        if got != digest:
            problems.append(path + ": changed")
    for path in sorted(actual - set(expected)):
        if not os.path.islink(os.path.join(folder, path)):
            problems.append(path + ": extra")
    return problems


def self_test():
    """Copies the folder below target/ and checks that each kind of damage is found."""
    work = os.path.join(ROOT, "target", "core-snapshot-selftest")
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)
    try:
        def fresh(name):
            dst = os.path.join(work, name)
            shutil.copytree(DEFAULT, dst, symlinks=True)
            return dst

        assert check(fresh("ok")) == [], "clean copy must pass"
        d = fresh("changed")
        with open(os.path.join(d, "src", "rules.rs"), "ab") as fh:
            fh.write(b" ")
        assert check(d) == ["src/rules.rs: changed"], check(d)
        d = fresh("missing")
        os.remove(os.path.join(d, "src", "rules.rs"))
        assert check(d) == ["src/rules.rs: missing"], check(d)
        d = fresh("extra")
        with open(os.path.join(d, "src", "more.rs"), "w", encoding="utf-8") as fh:
            fh.write("//\n")
        assert check(d) == ["src/more.rs: extra"], check(d)
        d = fresh("linked")
        os.remove(os.path.join(d, "src", "rules.rs"))
        os.symlink(os.path.join(d, "src", "lib.rs"), os.path.join(d, "src", "rules.rs"))
        assert check(d) == ["src/rules.rs: linked"], check(d)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print("check_core_snapshot self-test: ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for p in problems:
        print("check_core_snapshot: " + p, file=sys.stderr)
    if problems:
        return 1
    print("check_core_snapshot: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
