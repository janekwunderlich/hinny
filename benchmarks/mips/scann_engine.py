"""Run ScaNN with the interpreter matching its ARM64 wheel."""
import hashlib
import json
import os
import platform
import subprocess
import sys
import tempfile
import time
from importlib.metadata import version
from pathlib import Path

import numpy as np
import scann
from timing import PASSES, measure


def run(name):
    root = Path(__file__).resolve().parent
    results = root / "results"
    hashes = json.loads((results / f"{name}-data.json").read_text())["sha256"]
    arrays = []
    for key in ("x", "q", "gt"):
        path = root / "data" / name / (key + ".npy")
        with path.open("rb") as stream:
            digest = hashlib.sha256()
            for block in iter(lambda: stream.read(1048576), b""):
                digest.update(block)
        assert digest.hexdigest() == hashes[key]
        arrays.append(np.load(path))
    x, qs, gt = arrays
    leaves = round(np.sqrt(len(x)))
    start = time.perf_counter()
    index = (scann.scann_ops_pybind.builder(x, 100, "dot_product")
             .set_n_training_threads(1).tree(leaves, 1, training_sample_size=len(x))
             .score_ah(2).reorder(100).build())
    index.set_num_threads(1)
    with tempfile.TemporaryDirectory(dir=root / "scratch") as tmp:
        index.serialize(tmp, relative_path=True)
        files = {p.name: p.stat().st_size for p in Path(tmp).iterdir() if p.is_file()}
    build_s = time.perf_counter() - start
    size = sum(files.values())
    rows = []
    env = dict(platform=platform.platform(), python=platform.python_version(),
               packages={p: version(p) for p in ("scann", "numpy")},
               omp_threads=int(os.environ["OMP_NUM_THREADS"]), load_start=os.getloadavg())
    for probes in sorted({1, 4, 16, 64, leaves}):
        for k in (10, 100):
            for count in (k, 4*k, 16*k, 64*k):
                def search(v, k):
                    return index.search(v, k, count, probes)[0]
                rows.append(dict(setting=dict(leaves_to_search=probes, pre_reorder_num_neighbors=count),
                                 **measure(search, qs, gt, k)))
    env["load_end"] = os.getloadavg()
    result = dict(dataset=name, engine="scann", git=subprocess.check_output(
        ["git", "rev-parse", "HEAD"], cwd=root, text=True).strip(), data_sha256=hashes,
        build_s=build_s, files=files, size_bytes=size, bytes_per_vector=size/len(x),
        details=dict(num_leaves=leaves, dimensions_per_block=2, distance="dot_product"),
        n=len(x), d=x.shape[1], nq=len(qs), timed_passes=PASSES, environment=env, rows=rows)
    out = results / f"{name}--scann.json"
    tmp = out.with_suffix(".tmp")
    tmp.write_text(json.dumps(result, separators=(",", ":")) + "\n")
    tmp.replace(out)
    print(name, size, flush=True)


if __name__ == "__main__":
    run(sys.argv[1])
