"""Generate tail-index references from mpmath definitions and numpy textbook forms."""

import argparse
import datetime as dt
import platform
from importlib import import_module
from pathlib import Path
from types import ModuleType

mp, np, scipy = (import_module(name) for name in ("mpmath", "numpy", "scipy"))

ROOT = Path(__file__).resolve().parents[2]
FUNCTIONS = ("hill_estimator", "moment_estimator", "pickands_estimator")


def evaluate(data: list, k: int, function: str, backend: ModuleType) -> tuple:
    """Evaluate the mathematical definition using the requested arithmetic."""
    log = backend.log
    if function == "pickands_estimator":
        terms = [log(data[-k] - data[-2 * k]), log(data[-2 * k] - data[-4 * k])]
        return (terms[0] - terms[1]) / log(2), terms
    terms = [log(x / data[-k - 1]) for x in data[-k:]]
    h = sum(terms) / k
    if function == "hill_estimator":
        return h, terms
    m2 = sum(t * t for t in terms) / k
    if not m2 or h * h == m2:
        return None, terms
    return h + 1 - 1 / (2 * (1 - h * h / m2)), terms


def mirror(data: list, k: int, function: str, dtype: type) -> float:
    """Mirror scalar target arithmetic, independently of the Rust implementation."""
    one, two = dtype(1), dtype(2)
    if function == "pickands_estimator":
        return float((np.log(data[-k] - data[-2*k]) - np.log(data[-2*k] - data[-4*k]))
                     / np.log(two))
    total, squares, count = dtype(0), dtype(0), dtype(0)
    for x in reversed(data[-k:]):
        term = np.log1p((x - data[-k-1]) / data[-k-1])
        total, squares, count = total + term, squares + term * term, count + one
    h, m2 = total / count, squares / count
    if function == "hill_estimator":
        return float(h)
    return float(h + one - dtype(0.5) / (one - h * h / m2))


def samples() -> dict:
    """Read existing generated samples without changing them."""
    result = {}
    for line in (ROOT / "tests/fixtures/samples.tsv").read_text().splitlines():
        if line.startswith(("#", "sample")):
            continue
        name, _, value = line.split("\t")
        result.setdefault(name, []).append(float(value))
    return {name: sorted(values) for name, values in result.items()
            if name in ("gev_a", "gev_b", "gev_c", "gpd_a", "gpd_b", "gpd_d")}


def generate(dtype: type, date: str) -> None:
    """Write references and per-row bounds calibrated from a typed float mirror."""
    eps = float(np.finfo(dtype).eps)
    rows = []
    for name, values in samples().items():
        data = [dtype(x) for x in values]
        exact = [mp.mpf(float(x)) for x in data]
        for function in FUNCTIONS:
            for k in sorted({1, 2, 5, 10, len(data) // 4}):
                if function == "pickands_estimator" and 4 * k > len(data):
                    continue
                if function != "pickands_estimator" and data[-k-1] <= 0:
                    rows.append([function, name, k, "NoValue", "-", "-", "-", "-"])
                    continue
                oracle, terms = evaluate(exact, k, function, mp)
                if oracle is None:
                    rows.append([function, name, k, "NoValue", "-", "-", "-", "-"])
                    continue
                scale = abs(oracle) + sum(abs(t) for t in terms) / k
                error = abs(mp.mpf(mirror(data, k, function, dtype)) - oracle) / (eps * scale)
                bound = 2 ** max(4, int(mp.ceil(mp.log(max(1, 4 * error), 2))))
                x, _ = evaluate([np.float64(v) for v in data], k, function, np)
                rows.append([function, name, k, "-", mp.nstr(oracle, 65),
                             mp.nstr(scale, 65), bound, repr(float(x))])
    for function in FUNCTIONS:
        for name, k, error in (("unsorted", 1, "InvalidInput:data"),
                               ("ties", 0, "InvalidInput:k"), ("zero", 1, "NoValue")):
            # Pickands allows negative observations; these cases instead have tied rank gaps.
            rows.append([function, name, k, error, "-", "-", "-", "-"])
        if function != "hill_estimator":
            rows.append([function, "ties", 1, "NoValue", "-", "-", "-", "-"])
    suffix = "_f32" if dtype == np.float32 else ""
    header = [f"# generator: tools/oracle/gen_tail_index.py 1.0; date {date}",
              (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; scipy {scipy.__version__}; precision 60 digits"),
              "# abs(y-o) <= bound eps scale; scale = abs(o) + sum(abs(log terms))/k",
              "# bound: power of two >= 16 and >= 4 times typed mirror error / (eps scale)",
              "# X: numpy float64 textbook formulas; inputs rounded separately per type",
              "# function sample [k error o scale bound x]... (one block per rank)"]
    path = ROOT / f"tests/data/tail_index{suffix}.tsv"
    path.parent.mkdir(exist_ok=True)
    grouped = {}
    for function, name, *fields in rows:
        grouped.setdefault((function, name), []).extend(fields)
    lines = ["\t".join(map(str, (*key, *fields))) for key, fields in grouped.items()]
    path.write_text("\n".join(header + lines) + "\n")


def main() -> None:
    """Generate both supported precisions with an explicit reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    with mp.workdps(60):
        for dtype in (np.float64, np.float32):
            generate(dtype, args.date.isoformat())


if __name__ == "__main__":
    main()
