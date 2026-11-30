"""Compare two release-mode query_bench binaries on the same machine."""

import argparse
import itertools
import json
import math
import os
from pathlib import Path
from statistics import median
import subprocess

CASES = set(itertools.product(("all", "1%", "0.01%"), ("key", "date desc"), (10, 1000)))


def measure(binary):
    result = subprocess.run(
        [binary, "--docs", "200000", "--seed", "1"],
        stdout=subprocess.PIPE, text=True, check=True,
    )
    rows = [json.loads(line) for line in result.stdout.splitlines()]
    times = {(r["filter"], r["order"], r["limit"]): r["p50_ms"] for r in rows}
    if len(rows) != len(CASES) or times.keys() != CASES:
        raise ValueError(f"{binary} returned unexpected benchmark cases")
    if any(not math.isfinite(t) or t < 0 for t in times.values()):
        raise ValueError(f"{binary} reported invalid latency")
    return times


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline")
    parser.add_argument("candidate")
    args = parser.parse_args()
    binaries = {"baseline": args.baseline, "candidate": args.candidate}
    runs = {name: [] for name in binaries}
    # Alternate execution order to reduce bias from runner warm-up.
    for round_number in range(3):
        for name in (reversed(binaries) if round_number % 2 else binaries):
            runs[name].append(measure(binaries[name]))

    report = ["| Filter | Order | Limit | Baseline p50 (ms) | Candidate p50 (ms) | Result |",
              "|---|---|---:|---:|---:|---|"]
    failed = False
    for case in sorted(CASES):
        before, after = (median(run[case] for run in runs[name]) for name in binaries)
        # A relative threshold alone overreacts to noise in microsecond-scale cases.
        slower = after - before > max(0.05, 0.20 * before)
        failed |= slower
        selectivity, order, limit = case
        report.append(f"| {selectivity} | {order} | {limit} | {before:.3f} | {after:.3f} | {'regressed' if slower else 'pass'} |")
    table = "\n".join(report) + "\n"
    print(table)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with Path(summary).open("a") as stream:
            stream.write(table)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
