"""Print the per-component O/X/S/P route map rows from the generated SVERIF tables."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def rows(name: str) -> list[list[str]]:
    """Return the data rows of one generated table."""
    text = (ROOT / "tests/sverif/generated" / name).read_text()
    return [s.split("\t") for s in text.splitlines()[2:]]


def main() -> None:
    """Print one markdown row per function and returned component."""
    count, external = {}, {}
    for f in rows("fresh_points.tsv"):
        xs = f[11].split(",")
        count[f[1]] = len(xs)
        seen = external.setdefault(f[1], [False] * len(xs))
        for i, x in enumerate(xs):
            seen[i] |= x != "-"
    s_route = {f[2] for f in rows("edge_points.tsv") if f[1] == "os"}
    s_route.update(f[2] for f in rows("protocol_points.tsv"))
    for name in sorted(count):
        for i in range(count[name]):
            routes = "O" + ("X" if external[name][i] else "") + ("S" if name in s_route else "")
            print(f"| route | {name} | {i} | {routes}P |")


if __name__ == "__main__":
    main()
