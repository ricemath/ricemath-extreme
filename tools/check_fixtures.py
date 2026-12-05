"""Gate check of the fixtures (standard library only): python3 -I tools/check_fixtures.py.

tests/fixtures/MANIFEST lists the sha256 of each fixture file, of the generated method
constants (src/generated/consts.rs) and of the generator sources (tools/oracle/formulas.py,
tools/oracle/gen_fixtures.py), and the number of data rows of each fixture file. A hand edit
of a fixture or of the method constants, or a change of a generator source without a new run
of the generator, changes a sha256 and fails this check. Every file in tests/fixtures/ and
in src/generated/ must be listed, and each fixture file must include the generator header
in its leading comment block. Density metadata may precede that header.
Absent density metadata means the original grid (density one); an explicit density
must be a single positive integer, matching the generator's --density option.
"""

import hashlib
import pathlib
import sys
from itertools import takewhile

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIX = ROOT / "tests" / "fixtures"
GENERATED = ROOT / "src" / "generated"
NEEDED = ["src/generated/consts.rs", "tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"]
HEADER = "# generator: tools/oracle/gen_fixtures.py "


def fixture_density(lines: list[str]) -> int:
    """Read the declared grid density from leading comments, defaulting to one.

    Consumers of fixture inputs must select the declared grid rather than require
    every dense input to belong to the original grid. Reject ambiguous metadata.
    """
    values = [line.partition(":")[2].strip()
              for line in takewhile(lambda line: line.startswith("#"), lines)
              if line.startswith("# density:")]
    if not values:
        return 1
    if len(values) != 1:
        msg = "density must be declared once"
        raise ValueError(msg)
    try:
        density = int(values[0])
    except ValueError as error:
        msg = "density must be a positive integer"
        raise ValueError(msg) from error
    if density < 1:
        msg = "density must be a positive integer"
        raise ValueError(msg)
    return density


def check_file(rel: str, digest: str, rows: str) -> list[str]:
    """Return the faults of one MANIFEST line."""
    path = ROOT / rel
    if not path.is_file():
        return [f"{rel}: listed in MANIFEST but missing"]
    data = path.read_bytes()
    errors = []
    if hashlib.sha256(data).hexdigest() != digest:
        errors.append(f"{rel}: sha256 differs from MANIFEST (hand edit, or generator not run)")
    if path.parent == FIX:
        text = data.decode("utf-8").splitlines()
        try:
            fixture_density(text)
        except ValueError as error:
            errors.append(f"{rel}: {error}")
        comments = takewhile(lambda line: line.startswith("#"), text)
        if not any(line.startswith(HEADER) for line in comments):
            errors.append(f"{rel}: leading comments lack the generator header")
        body = [t for t in text if not t.startswith("#")]
        if len(body) - 1 != int(rows):
            errors.append(f"{rel}: {len(body) - 1} data rows, MANIFEST says {rows}")
    return errors


def main() -> None:
    """Compare every listed file with MANIFEST; exit 1 on a fault."""
    errors, listed = [], set()
    lines = (FIX / "MANIFEST").read_text(encoding="utf-8").splitlines()
    for line in lines:
        if line.startswith("#") or not line.strip():
            continue
        digest, rows, rel = line.split(None, 2)
        listed.add(ROOT / rel)
        errors += check_file(rel, digest, rows)
    for path in sorted(FIX.iterdir()) + sorted(GENERATED.iterdir()):
        if path.name != "MANIFEST" and path not in listed:
            errors.append(f"{path.relative_to(ROOT)}: not listed in tests/fixtures/MANIFEST")
    errors += [
        f"{rel}: must be listed in tests/fixtures/MANIFEST"
        for rel in NEEDED
        if ROOT / rel not in listed
    ]
    for e in errors:
        print(f"check_fixtures: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_fixtures: {len(listed)} files match tests/fixtures/MANIFEST")


if __name__ == "__main__":
    main()
