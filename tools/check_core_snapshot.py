"""Gate check of the shared number crate copy (standard library only).

Usage: python3 -I tools/check_core_snapshot.py [folder]
       python3 -I tools/check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT in the folder (default vendor/generated/num-core)
is checked. A missing, extra, changed or linked file fails and the output names the file.
`--self-test` works on copies below target/.
"""

import hashlib
import pathlib
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_snapshot(snap: pathlib.Path) -> dict[str, str]:
    """Return the path to sha256 map of the `file` lines."""
    expected = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            expected[parts[2]] = parts[1]
    return expected


def check(folder: pathlib.Path) -> list[str]:
    """Return the problem lines (empty when the folder matches its SNAPSHOT)."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file():
        return ["SNAPSHOT: missing"]
    expected = read_snapshot(snap)
    problems = [
        p.relative_to(folder).as_posix() + ": linked"
        for p in sorted(folder.rglob("*"))
        if p.is_symlink()
    ]
    actual = {
        p.relative_to(folder).as_posix()
        for p in folder.rglob("*")
        if p.is_file() and not p.is_symlink()
    }
    actual.discard("SNAPSHOT")
    for path, digest in sorted(expected.items()):
        full = folder / path
        if full.is_symlink():
            continue
        if not full.is_file():
            problems.append(path + ": missing")
        elif hashlib.sha256(full.read_bytes()).hexdigest() != digest:
            problems.append(path + ": changed")
    problems.extend(path + ": extra" for path in sorted(actual - set(expected)))
    return problems


def self_test() -> int:
    """Check that each kind of damage to a copy below target/ is found."""
    work = ROOT / "target" / "core-snapshot-selftest"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    try:
        cases = {}
        for name in ("ok", "changed", "missing", "extra", "linked"):
            cases[name] = work / name
            shutil.copytree(DEFAULT, cases[name], symlinks=True)
        rules = "src/rules.rs"
        with (cases["changed"] / rules).open("ab") as fh:
            fh.write(b" ")
        (cases["missing"] / rules).unlink()
        (cases["extra"] / "src" / "more.rs").write_text("//\n", encoding="utf-8")
        (cases["linked"] / rules).unlink()
        (cases["linked"] / rules).symlink_to(cases["linked"] / "src" / "lib.rs")
        want = {
            "ok": [],
            "changed": [rules + ": changed"],
            "missing": [rules + ": missing"],
            "extra": ["src/more.rs: extra"],
            "linked": [rules + ": linked"],
        }
        bad = [name for name, folder in cases.items() if check(folder) != want[name]]
    finally:
        shutil.rmtree(work, ignore_errors=True)
    if bad:
        sys.stderr.write("check_core_snapshot self-test failed: " + ", ".join(bad) + "\n")
        return 1
    sys.stdout.write("check_core_snapshot self-test: ok\n")
    return 0


def main() -> int:
    """Run the check or the self-test; return the exit code."""
    args = sys.argv[1:]
    if args == ["--self-test"]:
        return self_test()
    problems = check(pathlib.Path(args[0]) if args else DEFAULT)
    for problem in problems:
        sys.stderr.write("check_core_snapshot: " + problem + "\n")
    if problems:
        return 1
    sys.stdout.write("check_core_snapshot: ok\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
