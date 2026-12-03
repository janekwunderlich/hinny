"""Choose a useful FAISS routing parameter using only serialized size, before query timing."""

import argparse
import json
import tempfile
import time
from pathlib import Path

from run import DATA, DATASETS, HERE, RESULTS, faiss, faiss_index, np, threadpool_limits


def calibrate(name):
    def load(engine):
        return json.loads((RESULTS / f"{name}--{engine}.json").read_text())

    baseline = load("rabitq-f16")
    target = load("hinny")["size_bytes"]
    x = np.load(DATA / name / "x.npy")
    # Block-padded FastScan codes, float32 centroid, per-list metadata.
    slope = 4 * x.shape[1] + 15.5 * (x.shape[1] / 8 + 8) + 24
    trials = [(baseline["details"]["nlist"], baseline["size_bytes"])]
    start = time.perf_counter()
    for _ in range(8):
        # Stay just under the cap; no padding or synthetic files.
        aim = target * 0.998
        previous, size = trials[-1]
        guess = max(1, min(len(x), round(previous + (aim - size) / slope)))
        if any(nlist == guess for nlist, _ in trials):
            break
        with tempfile.TemporaryDirectory(dir=HERE / "scratch") as tmp:
            folder = Path(tmp)
            faiss_index("rabitq-budget", x, folder, guess)
            size = (folder / "index.faiss").stat().st_size
        slope = max(1, (size - trials[-1][1]) / (guess - previous))
        trials.append((guess, size))
        if 0.995 * target <= size <= target:
            break
    eligible = [(size, nlist) for nlist, size in trials if size <= target]
    size, nlist = max(eligible)
    if size < 0.995 * target:
        raise RuntimeError(f"{name}: could not match index size within 0.5%: {trials}")
    data = {
        "target_bytes": target,
        "size_bytes": size,
        "nlist": nlist,
        "tuning_s": time.perf_counter() - start,
        "trials": [{"nlist": n, "size_bytes": b} for n, b in trials],
    }
    (RESULTS / f"{name}-budget.json").write_text(json.dumps(data, indent=2) + "\n")
    print(name, nlist, size / target, flush=True)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("datasets", nargs="*", default=DATASETS)
    args = p.parse_args()
    faiss.omp_set_num_threads(1)
    (HERE / "scratch").mkdir(exist_ok=True)
    with threadpool_limits(limits=1):
        for name in args.datasets:
            if name not in DATASETS:
                p.error(name)
            calibrate(name)
