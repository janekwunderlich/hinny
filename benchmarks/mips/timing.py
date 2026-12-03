"""The protocol every engine shares. Runs on ScaNN's Python 3.9 too: NumPy only."""

import time

import numpy as np

# 2: settings are chosen on the tuning queries and reported on the disjoint test queries.
PROTOCOL = 2
PASSES = 2
KS = (10, 100)
TARGET = 0.99


def probe_grid(nlist):
    """One grid for every inverted-file engine, so that none meets a cliff others don't."""
    steps = (1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256, 320, 384)
    steps += (512, 768, 1024, 1536, 2048)
    return sorted({p for p in steps if p < nlist} | {nlist})


def split(qs, gt, tune):
    """(tuning queries, their truth), (test queries, their truth). Disjoint rows."""
    assert 0 < tune < len(qs)
    return (qs[:tune], gt[:tune]), (qs[tune:], gt[tune:])


def measure(search, queries, k, keep=False):
    """Recall and latency. `keep` retains per-query hits and timings, for intervals."""
    qs, gt = queries
    hits = [len(set(search(v, k)).intersection(truth[:k])) for v, truth in zip(qs, gt)]
    durations = []
    for _ in range(PASSES):
        for v in qs:
            start = time.perf_counter_ns()
            search(v, k)
            durations.append(time.perf_counter_ns() - start)
    t = np.array(durations) / 1e6
    row = {
        "k": k,
        "recall": sum(hits) / (len(qs) * k),
        "correct": sum(hits),
        "qps": 1000 / t.mean(),
        "p50_ms": np.median(t),
        "p99_ms": np.percentile(t, 99),
    }
    return dict(row, hits=hits, latency_ns=durations) if keep else row


def pareto(rows):
    """The rows no other row matches in both recall and throughput, by ascending recall."""
    frontier = []
    for r in sorted(rows, key=lambda r: (-r["recall"], -r["qps"])):
        if not frontier or r["qps"] > frontier[-1]["qps"]:
            frontier.append(r)
    return frontier[::-1]


def fastest(rows, floor):
    """The fastest row reaching the recall floor, or None."""
    return max((r for r in rows if r["recall"] >= floor), key=lambda r: r["qps"], default=None)


def extend_shortlist(rows, at, probes_of, start, n, nlist):
    """Double the refinement shortlist until each k reaches TARGET or every row is refined.

    `at(probes, shortlist, k)` measures one setting, `start` is the first shortlist by k.
    """
    for k in KS:
        shortlist = start[k]
        while True:
            best = max((r for r in rows if r["k"] == k), key=lambda r: (r["recall"], r["qps"]))
            if best["recall"] >= TARGET:
                break
            shortlist = min(shortlist, n)
            probes = probes_of(best)
            for p in sorted({probes, min(2 * probes, nlist), nlist}):
                rows.append(at(p, shortlist, k))
            if shortlist == n:
                break
            shortlist *= 2


def test_frontier(rows, configure_and_search, test, always=()):
    """Measure on the test queries the settings on the tuning frontier (and those in `always`).

    The fastest setting reaching any recall floor is on the frontier, so choosing on the tuning
    rows never needs a test row that wasn't measured.
    """
    out = []
    for k in KS:
        mine = [r for r in rows if r["k"] == k]
        keep = pareto(mine)
        keep += [r for r in mine if r["setting"] in always and r not in keep]
        for r in keep:
            search = configure_and_search(r["setting"])
            out.append(dict(setting=r["setting"], **measure(search, test, k, keep=True)))
    return out
