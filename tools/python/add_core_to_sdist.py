"""Add the checked copy of ricemath-core to the source package.

The pyo3 crate patches ricemath-core to vendor/generated/num-core (python/pyo3/Cargo.toml).
Maturin follows path dependencies, not patch entries, and refuses ".." in include patterns, so
the folder is missing from the package. This tool copies each file of the folder listed in SNAPSHOT
(plus SNAPSHOT) into the one .tar.gz of the folder given. Remove it when ricemath-core is used from
the registry.

Usage: add_core_to_sdist.py <folder with the .tar.gz> [core folder]
"""

import io
import pathlib
import sys
import tarfile

CORE = "vendor/generated/num-core"


def _body(src: tarfile.TarFile, member: tarfile.TarInfo) -> bytes | None:
    """Return the bytes of a regular file member, or None for other members."""
    handle = src.extractfile(member) if member.isfile() else None
    return handle.read() if handle is not None else None


def main(argv: list[str]) -> int:
    """Rewrite the archive with the core files added; return the exit code."""
    archives = sorted(pathlib.Path(argv[0]).glob("*.tar.gz"))
    if len(archives) != 1:
        print(f"expected one .tar.gz in {argv[0]}", file=sys.stderr)
        return 1
    core = pathlib.Path(argv[1] if len(argv) > 1 else CORE)
    snapshot = core / "SNAPSHOT"
    if not snapshot.is_file():
        print(f"missing {snapshot}", file=sys.stderr)
        return 1
    rel = ["SNAPSHOT"]
    for line in snapshot.read_text().splitlines():
        parts = line.split()
        if len(parts) == 3 and parts[0] == "file":
            rel.append(parts[2])
    archive = archives[0]
    with tarfile.open(archive) as src:
        members = [(m, _body(src, m)) for m in src.getmembers()]
    top = members[0][0].name.split("/", 1)[0]
    have = {m.name for m, _ in members}
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz") as dst:
        for member, data in members:
            dst.addfile(member, io.BytesIO(data) if data is not None else None)
        for name in rel:
            path = pathlib.Path(name)
            if path.is_absolute() or ".." in path.parts:
                print(f"bad path in SNAPSHOT: {name}", file=sys.stderr)
                return 1
            arc = f"{top}/{CORE}/{name}"
            if arc in have:
                continue
            body = (core / name).read_bytes()
            info = tarfile.TarInfo(arc)
            # size and mode are read by tarfile.addfile, which vulture cannot see.
            for key, value in (("size", len(body)), ("mode", 0o644)):
                setattr(info, key, value)
            dst.addfile(info, io.BytesIO(body))
    archive.write_bytes(out.getvalue())
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
