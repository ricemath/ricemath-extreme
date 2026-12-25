"""Check the files of the source package: Rust sources of three crates, lock file, licences, no built library."""

import pathlib
import sys
import tarfile

FORBIDDEN = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
REQUIRED_DIRS = ("src/", "capi/src/", "python/pyo3/src/")
REQUIRED_FILES = ("Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "python/pyo3/Cargo.lock")


def problems(names: list[str]) -> list[str]:
    """Return the messages for a package whose names break a rule (names without the top folder)."""
    found = [f"built file in the source package: {n}" for n in names if n.endswith(FORBIDDEN)]
    for folder in REQUIRED_DIRS:
        if not any(n.startswith(folder) and n.endswith(".rs") for n in names):
            found.append(f"no Rust source under {folder}")
    found += [f"missing file: {f}" for f in REQUIRED_FILES if f not in names]
    return found


def main(argv: list[str]) -> int:
    """Open the one .tar.gz in the folder of argv[0] and report the problems."""
    archives = sorted(pathlib.Path(argv[0]).glob("*.tar.gz"))
    if len(archives) != 1:
        print(f"expected one .tar.gz in {argv[0]}", file=sys.stderr)
        return 1
    with tarfile.open(archives[0]) as archive:
        names = [n.split("/", 1)[1] for n in archive.getnames() if "/" in n]
    found = problems(names)
    for message in found:
        print(message, file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        assert problems(["x.so"]), "a built file must fail"
        assert not problems([*REQUIRED_FILES, "src/a.rs", "capi/src/a.rs", "python/pyo3/src/a.rs"])
        sys.exit(0)
    sys.exit(main(sys.argv[1:]))
