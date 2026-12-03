import time

import numpy as np

PASSES = 2


def measure(search, qs, gt, k):
    correct = 0
    for v, truth in zip(qs, gt):
        ids = set(search(v, k))
        correct += len(ids.intersection(truth[:k]))
    durations = []
    for _ in range(PASSES):
        for v in qs:
            start = time.perf_counter_ns()
            search(v, k)
            durations.append(time.perf_counter_ns() - start)
    t = np.array(durations) / 1e6
    return {
        "k": k,
        "recall": correct / (len(qs) * k),
        "correct": correct,
        "qps": 1000 / t.mean(),
        "p50_ms": np.median(t),
        "p99_ms": np.percentile(t, 99),
        "latency_ns": durations,
    }
