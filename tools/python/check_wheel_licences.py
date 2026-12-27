"""Check that every wheel carries the repository licence files."""

import sys
import zipfile
from pathlib import Path

LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    """Compare text independently of platform line endings."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check(folder: Path, root: Path) -> list[str]:
    """Return errors for missing wheels or missing/different wheel licence files."""
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        return [f"no .whl files in {folder}"]
    problems = []
    expected = {name: normalized((root / name).read_bytes()) for name in LICENCES}
    for path in wheels:
        with zipfile.ZipFile(path) as wheel:
            names = wheel.namelist()
            for licence, contents in expected.items():
                matches = [
                    name for name in names if name.endswith(f".dist-info/licenses/{licence}")
                ]
                if len(matches) != 1:
                    problems.append(
                        f"{path.name}: expected one dist-info licence {licence}, "
                        f"found {len(matches)}"
                    )
                elif normalized(wheel.read(matches[0])) != contents:
                    problems.append(f"{path.name}: {licence} differs from repository root")
    return problems


def main(argv: list[str]) -> int:
    """Check all wheels in argv[0], using the current directory as repository root."""
    if len(argv) != 1:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    problems = check(Path(argv[0]), Path.cwd())
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
