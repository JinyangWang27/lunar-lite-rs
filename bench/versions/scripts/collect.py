"""Collects raw measurements into summary CSVs under results/.

Usage: python3 -I scripts/collect.py <bench/versions dir> [--skip-criterion]
Reads target/criterion/**/new/{estimates,benchmark}.json and
results/coldstart_raw.csv; writes results/criterion.csv and
results/coldstart_summary.csv.
"""

import csv
import json
import statistics
import sys
from pathlib import Path

ORDER = [
    "0.1.0",
    "0.2.0",
    "0.3.0",
    "0.3.1",
    "0.3.2",
    "0.3.3",
    "1.0.0",
    "1.1.0",
    "1.2.0",
    "1.2.1",
    "1.3.0",
    "2.0.0",
    "2.0.0-table",
    "tyme4rs-1.5.0",
]


def criterion(root: Path) -> None:
    rows: list[dict[str, object]] = []
    for bench in (root / "target" / "criterion").glob("*/*/new/benchmark.json"):
        meta = json.loads(bench.read_text())
        est = json.loads((bench.parent / "estimates.json").read_text())
        elements = (meta.get("throughput") or {}).get("Elements", 1)
        mean, median = est["mean"], est["median"]

        def per(v: float, n: int = elements) -> float:
            return v / n

        rows.append(
            {
                "group": meta["group_id"],
                "backend": meta["function_id"],
                "elements_per_iter": elements,
                "mean_ns_per_call": round(per(mean["point_estimate"]), 3),
                "mean_ci95_lo": round(per(mean["confidence_interval"]["lower_bound"]), 3),
                "mean_ci95_hi": round(per(mean["confidence_interval"]["upper_bound"]), 3),
                "median_ns_per_call": round(per(median["point_estimate"]), 3),
                "std_dev_ns_per_call": round(per(est["std_dev"]["point_estimate"]), 3),
                "throughput_calls_per_s": round(1e9 * elements / mean["point_estimate"]),
            }
        )
    rows.sort(key=lambda r: (str(r["group"]), ORDER.index(str(r["backend"]))))
    with open(root / "results" / "criterion.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)


def coldstart(root: Path) -> None:
    samples: dict[tuple[str, str], dict[str, list[float]]] = {}
    with open(root / "results" / "coldstart_raw.csv") as f:
        for r in csv.DictReader(f):
            d = samples.setdefault((r["backend"], r["op"]), {"cold": [], "second": [], "steady": []})
            d["cold"].append(float(r["cold_ns"]))
            d["second"].append(float(r["second_ns"]))
            d["steady"].append(float(r["steady_ns"]))

    def q(v: list[float], p: float) -> float:
        return statistics.quantiles(v, n=100, method="inclusive")[int(p) - 1]

    out: list[dict[str, object]] = []
    for (backend, op), d in sorted(samples.items(), key=lambda kv: (kv[0][1], ORDER.index(kv[0][0]))):
        cold = d["cold"]
        out.append(
            {
                "op": op,
                "backend": backend,
                "processes": len(cold),
                "cold_median_ns": round(statistics.median(cold)),
                "cold_p10_ns": round(q(cold, 10)),
                "cold_p90_ns": round(q(cold, 90)),
                "second_median_ns": round(statistics.median(d["second"])),
                "steady_median_ns": round(statistics.median(d["steady"]), 2),
                "cold_over_steady": round(statistics.median(cold) / statistics.median(d["steady"]), 1),
            }
        )
    with open(root / "results" / "coldstart_summary.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(out[0]))
        w.writeheader()
        w.writerows(out)


if __name__ == "__main__":
    base = Path(sys.argv[1])
    if "--skip-criterion" in sys.argv[2:]:
        # Criterion did not run in this pipeline: never summarise older timings.
        (base / "results" / "criterion.csv").unlink(missing_ok=True)
        print("Criterion skipped; results/criterion.csv removed")
    elif any((base / "target" / "criterion").glob("*/*/new/benchmark.json")):
        criterion(base)
    else:
        print("no Criterion results found; skipping results/criterion.csv")
    coldstart(base)
