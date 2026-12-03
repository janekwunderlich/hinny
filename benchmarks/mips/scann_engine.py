"""Run ScaNN with the interpreter matching its wheel (Python 3.9 on ARM64).

ScaNN 1.4.2's builder takes `anisotropic_quantization_threshold` in `score_ah` (and `reorder`),
not in `tree`, whose own options are `spherical`, `avq` and `soar_lambda`.
"""

import argparse
import hashlib
import inspect
import json
import os
import platform
import subprocess
import tempfile
import time
from importlib.metadata import version
from pathlib import Path

import numpy as np
import scann
from paths import DATA, HERE, RESULTS, SCRATCH
from scann.scann_ops.py.scann_builder import ReorderType, ScannBuilder
from timing import (
    KS,
    PASSES,
    PROTOCOL,
    extend_shortlist,
    measure,
    probe_grid,
    split,
    test_frontier,
)

THRESHOLD = 0.2
SOAR_LAMBDA = 1.5
SHORTLISTS = (50, 100, 200, 400, 800, 1600, 3200)
# What each variant changes from "scann" (spherical partitions, threshold 0.2, FP32 reordering).
VARIANTS = {
    "scann": {},
    "scann-soar": {"soar": True},
    # Spherical partitions give unit-length centroids, which unnormalized residuals may not suit.
    "scann-generic": {"spherical": False},
    # 0.2 is customary for unit vectors. Here it is taken times the median vector length.
    "scann-scaled": {"scaled": True},
    # Two bytes a dimension for reordering, as FP16 has.
    "scann-bf16": {"bf16": True},
}
# Serialized file -> what it holds. Anything else is counted as metadata.
PARTS = {
    "ah_codebook.pb": "codebooks",
    "serialized_partitioner.pb": "partitioner",
    "datapoint_to_token.npy": "assignments",
    "hashed_dataset.npy": "codes",
    "hashed_dataset_soar.npy": "codes",
    "dataset.npy": "rerank_fp32",
    "bfloat16_dataset.npy": "rerank_bf16",
}


def load(name):
    meta = json.loads((RESULTS / f"{name}-data.json").read_text())
    arrays = []
    for key in ("x", "q", "gt"):
        path = DATA / name / (key + ".npy")
        sha = hashlib.sha256()
        with path.open("rb") as stream:
            for block in iter(lambda: stream.read(1048576), b""):
                sha.update(block)
        if sha.hexdigest() != meta["sha256"][key]:
            raise ValueError(f"{path} is not the array {name}-data.json describes")
        arrays.append(np.load(path))
    return meta, arrays


def build(x, leaves, soar=False, spherical=True, scaled=False, bf16=False):
    threshold = THRESHOLD
    if scaled:
        threshold *= float(np.median(np.linalg.norm(x, axis=1)))
    tree = dict(num_leaves=leaves, num_leaves_to_search=1, training_sample_size=len(x))
    tree.update(spherical=spherical)
    if soar:
        if "soar_lambda" not in inspect.signature(ScannBuilder.tree.proto_maker).parameters:
            raise RuntimeError(f"ScaNN {version('scann')} has no SOAR in tree()")
        tree.update(soar_lambda=SOAR_LAMBDA)
    ah = dict(dimensions_per_block=2, anisotropic_quantization_threshold=threshold)
    index = (
        scann.scann_ops_pybind.builder(x, max(KS), "dot_product")
        .set_n_training_threads(1)
        .tree(**tree)
        .score_ah(**ah)
        .reorder(100, quantize=ReorderType.BFLOAT16 if bf16 else ReorderType.FLOAT32)
        .build()
    )
    index.set_num_threads(1)
    return index, {"tree": tree, "score_ah": ah, "rerank": "BF16" if bf16 else "FP32"}


def run(name, kind):
    meta, (x, qs, gt) = load(name)
    tune, test = split(qs, gt, meta["split"]["tune"])
    leaves = round(np.sqrt(len(x)))
    start = time.perf_counter()
    index, details = build(x, leaves, **VARIANTS[kind])
    with tempfile.TemporaryDirectory(dir=SCRATCH) as tmp:
        index.serialize(tmp, relative_path=True)
        files = {p.name: p.stat().st_size for p in Path(tmp).iterdir() if p.is_file()}
    build_s = time.perf_counter() - start
    size = sum(files.values())
    memory = {}
    for file, count in files.items():
        part = PARTS.get(file, "metadata")
        memory[part] = memory.get(part, 0) + count
    env = dict(
        platform=platform.platform(),
        python=platform.python_version(),
        packages={p: version(p) for p in ("scann", "numpy")},
        omp_threads=int(os.environ["OMP_NUM_THREADS"]),
        load_start=os.getloadavg(),
    )

    def searcher(s):
        count, probes = s["pre_reorder_num_neighbors"], s["leaves_to_search"]
        return lambda v, k: index.search(v, k, count, probes)[0]

    def at(probes, shortlist, k):
        s = dict(leaves_to_search=probes, pre_reorder_num_neighbors=shortlist)
        return dict(setting=s, **measure(searcher(s), tune, k))

    shortlists = sorted({min(s, len(x)) for s in SHORTLISTS})
    rows = [
        at(probes, shortlist, k)
        for probes in probe_grid(leaves)
        for shortlist in shortlists
        for k in KS
        if shortlist >= k
    ]
    extend_shortlist(
        rows,
        at,
        lambda r: r["setting"]["leaves_to_search"],
        {k: 2 * shortlists[-1] for k in KS},
        len(x),
        leaves,
    )
    test_rows = test_frontier(rows, searcher, test)
    env["load_end"] = os.getloadavg()
    result = dict(
        protocol=PROTOCOL,
        dataset=name,
        engine=kind,
        git=subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=HERE, text=True).strip(),
        data_sha256=meta["sha256"],
        build_s=build_s,
        files=files,
        memory=memory,
        size_bytes=size,
        bytes_per_vector=size / len(x),
        details=dict(details, distance="dot_product"),
        n=len(x),
        d=x.shape[1],
        split=meta["split"],
        timed_passes=PASSES,
        environment=env,
        rows=rows,
        test_rows=test_rows,
    )
    out = RESULTS / f"{name}--{kind}.json"
    tmp = out.with_suffix(".tmp")
    tmp.write_text(json.dumps(result, separators=(",", ":")) + "\n")
    tmp.replace(out)
    parts = ", ".join(f"{part} {count / 1e6:.2f} MB" for part, count in sorted(memory.items()))
    print(f"{name} {kind}: {size / len(x):.1f} B/vector ({parts})", flush=True)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("dataset")
    p.add_argument("variant", nargs="?", choices=VARIANTS, default="scann")
    args = p.parse_args()
    run(args.dataset, args.variant)
