"""Generate extremal-index references using exact rationals and independent loops."""

import argparse
import datetime as dt
import platform
from fractions import Fraction
from importlib import import_module
from pathlib import Path

mp, np, scipy = (import_module(name) for name in ("mpmath", "numpy", "scipy"))
ROOT = Path(__file__).resolve().parents[2]
FUNCTIONS = ("runs_cluster_count", "runs_extremal_index", "intervals_extremal_index")


def rational(data: list, threshold: float, run: int, function: str) -> Fraction | None:
    """Route O: exact integer gaps and rational evaluation on typed inputs."""
    positions = [i for i, value in enumerate(data) if value > threshold]
    gaps = [b - a for a, b in zip(positions, positions[1:], strict=False)]
    clusters = int(bool(positions)) + sum(gap > run for gap in gaps)
    if function == FUNCTIONS[0]:
        return Fraction(clusters)
    if function == FUNCTIONS[1]:
        return Fraction(clusters, len(positions)) if positions else None
    if not gaps:
        return None
    small = max(gaps) <= 2
    terms = gaps if small else [gap - 1 for gap in gaps]
    denominator = len(gaps) * sum(t * (t if small else t - 1) for t in terms)
    return min(Fraction(1), Fraction(2 * sum(terms)**2, denominator)) if denominator else None


def direct(data: list, threshold: float, run: int, function: str) -> float | None:
    """Route X: separately count clusters and interexceedance times in a loop."""
    clusters, count, quiet, previous = 0, 0, run, None
    total, squares, shifted, products, maximum = 0.0, 0.0, 0.0, 0.0, 0
    for i, value in enumerate(data):
        if value <= threshold:
            quiet += 1
            continue
        clusters += int(quiet >= run)
        quiet = 0
        count += 1
        if previous is not None:
            gap = i - previous
            maximum = max(maximum, gap)
            total += gap
            squares += gap * gap
            shifted += gap - 1
            products += (gap - 1) * (gap - 2)
        previous = i
    if function == FUNCTIONS[0]:
        return float(clusters)
    if function == FUNCTIONS[1]:
        return clusters / count if count else None
    denominator = (count - 1) * (squares if maximum <= 2 else products)
    numerator = 2 * (total if maximum <= 2 else shifted)**2
    return min(1.0, numerator / denominator) if count >= 2 and denominator else None


def generate(dtype: type, date: str) -> None:
    """Write typed samples and grouped cases, with fixed k=16 bounds."""
    rng = np.random.Generator(np.random.PCG64(20261201))
    iid = rng.random(96)
    # Stationary max-AR with Frechet innovations and coefficient a: theta=1-a.
    a, state = 0.6, 1.0
    dependent = []
    for _ in range(352):
        state = max(a * state, (1 - a) / -np.log(rng.random()))
        dependent.append(state)
    series = {"iid": iid, "max_ar_theta_0.4": dependent[-96:],
              "ties": rng.integers(0, 4, 96)}
    edges = {"empty": [], "short": [1], "nan": [1, float("nan")],
             "inf": [1, float("inf")], "none": [0, 0], "one": [0, 2],
             "adjacent": [2, 2, 2], "gap_two": [2, 0, 2, 0, 2],
             "mixed": [2, 2, 0, 2, 0, 0, 2], "zero_run": [0, 2],
             "bad_threshold": [0, 2]}
    header = [f"# generator: tools/oracle/gen_extremal_index.py 1.0; date {date}",
              (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; scipy {scipy.__version__}; precision exact fractions"),
              "# abs(y-o) <= k eps scale; k=16; scale=max(1,abs(o)); O rounded once to target",
              "# X: independent direct float64 loops on typed inputs; max-AR theta=0.4",
              "# Records separated by semicolons: function sample data [threshold run error o scale k x]..."]
    lines = []
    for function in FUNCTIONS:
        for name, values in (series | edges).items():
            data = [float(dtype(v)) for v in values]
            thresholds = ([0.2, 0.5, 0.8] if name != "max_ar_theta_0.4" else [1, 2, 4])
            if function == FUNCTIONS[2] and name in series:
                thresholds = [v * factor for v in thresholds for factor in (0.9, 1, 1.1)]
            cases = [(float(dtype(t)), r) for t in thresholds
                     for r in ((1,) if function == FUNCTIONS[2] else (1, 2, 5))]
            if name in edges:
                cases = [(float("nan") if name == "bad_threshold" else 1.0,
                          0 if name == "zero_run" else 1)]
            fields = [function, name, ",".join(map(repr, data))]
            for threshold, run in cases:
                error = ("InvalidInput:data" if len(data) < 2 or not all(np.isfinite(data))
                         else "InvalidInput:threshold" if not np.isfinite(threshold)
                         else "InvalidInput:run" if run == 0 and function != FUNCTIONS[2] else "-")
                oracle = rational(data, threshold, run, function) if error == "-" else None
                if oracle is None:
                    fields.extend([threshold, run, "NoValue" if error == "-" else error,
                                   "-", "-", "-", "-"])
                    continue
                # Convert the rational directly at sufficient precision before target rounding.
                with mp.workprec(200):
                    exact = mp.mpf(oracle.numerator) / oracle.denominator
                    rounded = float(dtype(str(exact)))
                x = direct(data, threshold, run, function)
                fields.extend([threshold, run, "-", repr(rounded), max(1, abs(rounded)), 16, x])
            lines.append("\t".join(map(str, fields)))
    suffix = "_f32" if dtype == np.float32 else ""
    grouped = [";".join(line for line in lines if line.startswith(f + "\t")) for f in FUNCTIONS]
    (ROOT / f"tests/data/extremal_index{suffix}.tsv").write_text("\n".join(header + grouped) + "\n")


def main() -> None:
    """Generate both precisions for an explicit date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    for dtype in (np.float64, np.float32):
        generate(dtype, args.date.isoformat())


if __name__ == "__main__":
    main()
