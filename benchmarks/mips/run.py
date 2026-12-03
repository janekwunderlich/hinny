"""Run one engine at a time. One Python/native call per query, separate runs for each k."""

import os

for name in (
    "OPENBLAS_NUM_THREADS",
    "VECLIB_MAXIMUM_THREADS",
    "OMP_NUM_THREADS",
    "MKL_NUM_THREADS",
    "BLIS_NUM_THREADS",
    "RAYON_NUM_THREADS",
):
    os.environ[name] = "1"

import argparse
import gc
import json
import platform
import subprocess
import tempfile
import time
from importlib.metadata import version
from pathlib import Path

import faiss
import hinny
import numpy as np
from paths import DATA, HERE, RESULTS, SCRATCH
from prepare import DATASETS, digest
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
from threadpoolctl import threadpool_info, threadpool_limits
from usearch.index import Index as USearch
from usearch.index import MetricKind

# ScaNN runs in an interpreter of its own (scann_engine.py has what each variant changes).
SCANN = ["scann", "scann-soar", "scann-generic", "scann-scaled", "scann-bf16"]
ENGINES = [
    "hinny",
    "rabitq-f16",
    "rabitq-f32",
    "pq-f32",
    "pq-f16",
    "pq-f16-rot",
    "ivfflat",
    "hnsw",
    "usearch",
    "flat",
    "rabitq-rot",
    "rabitq-budget",
    *SCANN,
]
BUILDER_THREADS = 1

# Graph searches get a grid as dense as the inverted files' (both raise it to k by themselves).
BEAMS = (16, 24, 32, 48, 64, 96, 128, 192, 256, 384, 512, 768, 1024, 2048)
FACTORS = (1, 4, 16, 64)
ROTATED = ("rabitq-rot", "rabitq-budget", "pq-f16-rot")
RERANK = {
    "hinny": "FP16",
    "usearch": "FP16 (graph vectors)",
    "ivfflat": "FP32 (lists)",
    "hnsw": "FP32 (graph vectors)",
    "flat": "FP32 (exhaustive)",
    "rabitq-f32": "FP32",
    "pq-f32": "FP32",
}


def faiss_index(kind, x, directory, nlist_override=None):
    n, d = x.shape
    nlist = nlist_override or round(np.sqrt(n))
    ip = faiss.METRIC_INNER_PRODUCT
    q = faiss.IndexFlatIP(d)
    owners = [q]
    details = {}
    if kind == "flat":
        index = q
        settings = [{}]
    elif kind == "hnsw":
        index = faiss.IndexHNSWFlat(d, 16, ip)
        index.hnsw.efConstruction = 80
        details = {"M": 16, "efConstruction": 80}
        settings = [{"efSearch": e} for e in BEAMS]
    else:
        if kind == "ivfflat":
            base = faiss.IndexIVFFlat(q, d, nlist, ip)
        elif kind.startswith("rabitq"):
            base = faiss.IndexIVFRaBitQFastScan(q, d, nlist, ip)
            details.update(qb=int(base.qb), bbs=int(base.bbs))
        else:
            base = faiss.IndexIVFPQFastScan(q, d, nlist, d // 4, 4, ip)
            details.update(M=d // 4, nbits=4, by_residual=bool(base.by_residual))
        owners.append(base)
        candidate = base
        if kind in ROTATED:
            rotation = faiss.RandomRotationMatrix(d, d)
            rotation.init(1234)
            candidate = faiss.IndexPreTransform(rotation, base)
            owners.extend([rotation, candidate])
            details["rotation_seed"] = 1234
        settings = [{"nprobe": p} for p in probe_grid(nlist)]
        details.update(nlist=nlist)
        if kind == "ivfflat":
            index = base
        else:
            if RERANK.get(kind, "FP16") == "FP16":
                refine = faiss.IndexScalarQuantizer(d, faiss.ScalarQuantizer.QT_fp16, ip)
                owners.append(refine)
                index = faiss.IndexRefine(candidate, refine)
            else:
                index = faiss.IndexRefineFlat(candidate)
            settings = [dict(**s, k_factor=f) for f in FACTORS for s in settings]
    if not index.is_trained:
        training = max(32768, 39 * nlist) if kind == "rabitq-budget" else 32768
        ids = np.random.default_rng(20261202).choice(n, min(training, n), replace=False)
        index.train(x[ids])
        details["training_rows"] = len(ids)
    index.add(x)
    assert index.ntotal == n
    faiss.write_index(index, str(directory / "index.faiss"))

    def configure(s):
        if "nprobe" in s:
            base.nprobe = s["nprobe"]
        if "k_factor" in s:
            index.k_factor = s["k_factor"]
        if "efSearch" in s:
            index.hnsw.efSearch = s["efSearch"]

    # Keep Python-owned subindexes alive throughout search.
    def search(v, k, _owners=owners):
        return index.search(v[None, :], k)[1][0]

    return settings, configure, search, details


def hinny_index(x, directory):
    db = hinny.Database(directory)
    ns = db.namespace("mips", vector=x.shape[1], metric="dot", store_text=False)
    ns.set_limits(flush_bytes=2**30)
    ns.upsert_many({"key": i, "vector": v} for i, v in enumerate(x))
    ns.optimize()
    ns.sync()
    stats = ns.stats()
    stats["ingestion"] = "single atomic batch"
    assert stats["documents"] == len(x) and stats["in_memory"] == 0
    assert stats["segments"] == 1 and stats["vector_generations"] == 1
    nprobe = 0

    def configure(s):
        nonlocal nprobe
        nprobe = s["nprobe"]

    def search(v, k):
        return [hit.key for hit in ns.query(vector=v, limit=k, nprobe=nprobe, with_text=False)]

    settings = [{"nprobe": p} for p in [0, *probe_grid(max(1, stats["vector_clusters"]))]]
    return settings, configure, search, stats


def usearch_index(x, directory):
    index = USearch(
        ndim=x.shape[1], metric=MetricKind.IP, dtype="f16", connectivity=16, expansion_add=80
    )
    index.add(np.arange(len(x), dtype=np.uint64), x, threads=BUILDER_THREADS)
    index.save(str(directory / "index.usearch"))
    return (
        [{"expansion_search": e} for e in BEAMS],
        lambda s: setattr(index, "expansion_search", s["expansion_search"]),
        lambda v, k: index.search(v, k, threads=1).keys,
        {"dtype": "f16", "connectivity": 16, "expansion_add": 80},
    )


def run(name, kind):
    src = DATA / name
    meta = json.loads((RESULTS / (name + "-data.json")).read_text())
    if "split" not in meta:
        raise ValueError(f"{name}: prepared before the tuning/test split; rerun prepare.py")
    inputs = meta["sha256"]
    for key in ("x", "q", "gt"):
        assert digest(src / (key + ".npy")) == inputs[key]
    x, qs, gt = [np.load(src / (key + ".npy")) for key in ("x", "q", "gt")]
    tune, test = split(qs, gt, meta["split"]["tune"])
    with tempfile.TemporaryDirectory(dir=SCRATCH) as tmp:
        directory = Path(tmp)
        faiss.omp_set_num_threads(BUILDER_THREADS)
        start = time.perf_counter()
        if kind == "hinny":
            settings, configure, search, details = hinny_index(x, directory)
        elif kind == "usearch":
            settings, configure, search, details = usearch_index(x, directory)
        else:
            nlist = None
            if kind == "rabitq-budget":
                budget = json.loads((RESULTS / f"{name}-budget.json").read_text())
                hinny_result = json.loads((RESULTS / f"{name}--hinny.json").read_text())
                if (
                    hinny_result["details"].get("ingestion") != "single atomic batch"
                    or budget["target_bytes"] != hinny_result["size_bytes"]
                ):
                    raise ValueError(
                        f"{name}: rerun Hinny and budget.py for the current ingestion protocol"
                    )
                nlist = budget["nlist"]
            settings, configure, search, details = faiss_index(kind, x, directory, nlist)
        elapsed = time.perf_counter() - start
        sizes = {
            str(f.relative_to(directory)): f.stat().st_size
            for f in directory.rglob("*")
            if f.is_file()
        }
        total = sum(sizes.values())
        if kind == "hinny":
            (segment,) = directory.rglob("*.swt")
            details["segment_sha256"] = digest(segment)
        faiss.omp_set_num_threads(1)
        gc.collect()
        # Only the bytes of the full vectors are known from outside. The rest is the other part.
        details["rerank"] = RERANK.get(kind, "FP16")
        vectors = x.size * (2 if details["rerank"].startswith("FP16") else 4)
        result = {
            "protocol": PROTOCOL,
            "memory": {"vectors": vectors, "codes_and_structure": total - vectors},
            "dataset": name,
            "engine": kind,
            "git": subprocess.check_output(
                ["git", "rev-parse", "HEAD"], cwd=HERE, text=True
            ).strip(),
            "data_sha256": inputs,
            "build_s": elapsed,
            "files": sizes,
            "size_bytes": total,
            "bytes_per_vector": total / len(x),
            "details": details,
            "n": len(x),
            "d": x.shape[1],
            "split": meta["split"],
            "timed_passes": PASSES,
            "environment": {
                "platform": platform.platform(),
                "python": platform.python_version(),
                "packages": {
                    p: version(p) for p in ("numpy", "scipy", "faiss-cpu", "usearch", "hinny")
                },
                "faiss_options": faiss.get_compile_options().strip(),
                "threadpools": threadpool_info(),
                "omp_threads": faiss.omp_get_max_threads(),
                "load_start": os.getloadavg(),
            },
            "rows": [],
        }

        def at(s, k):
            configure(s)
            return dict(setting=s, **measure(search, tune, k))

        def configured(s):
            configure(s)
            return search

        # The widest shortlist of k=100 only if a narrower one falls short (extend_shortlist).
        rows = [
            at(s, k)
            for s in settings
            for k in KS
            if not (k == 100 and s.get("k_factor") == max(FACTORS))
        ]
        if "k_factor" in settings[0]:
            extend_shortlist(
                rows,
                # Rounded up, so that a shortlist of every row is one for any k.
                lambda p, shortlist, k: at({"nprobe": p, "k_factor": -(-shortlist // k)}, k),
                lambda r: r["setting"]["nprobe"],
                {10: 1280, 100: 3200},
                len(x),
                details["nlist"],
            )
        result["rows"] = rows
        result["test_rows"] = test_frontier(rows, configured, test, always=({"nprobe": 0},))
        if kind == "flat":
            worst = min(r["recall"] for r in rows + result["test_rows"])
            if worst < 0.999:
                raise ValueError(f"flat IP disagrees with ground truth: {worst}")
        result["environment"]["load_end"] = os.getloadavg()
        if kind == "hinny":
            with tempfile.TemporaryDirectory(dir=SCRATCH) as check:
                check_dir = Path(check)
                hinny_index(x, check_dir)
                (second_segment,) = check_dir.rglob("*.swt")
                details["rebuild_segment_sha256"] = digest(second_segment)
                if details["segment_sha256"] != details["rebuild_segment_sha256"]:
                    raise ValueError(f"{name}: bulk-build segments differ between runs")
        path = RESULTS / f"{name}--{kind}.json"
        tmpfile = path.with_suffix(".tmp")
        tmpfile.write_text(json.dumps(result, separators=(",", ":")) + "\n")
        tmpfile.replace(path)
        print(
            f"{name} {kind}: {len(rows)} tuning and {len(result['test_rows'])} test measurements, "
            f"{elapsed:.2f} s build, "
            f"{total / len(x):.1f} B/vector",
            flush=True,
        )


def complete(path):
    """Whether a result is there, of this protocol."""
    return path.exists() and json.loads(path.read_text()).get("protocol") == PROTOCOL


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--datasets", nargs="+", choices=DATASETS, default=DATASETS)
    p.add_argument(
        "--engines",
        nargs="+",
        choices=ENGINES,
        default=[e for e in ENGINES if e not in ("rabitq-budget", *SCANN)],
    )
    p.add_argument("--resume", action="store_true", help="skip complete dataset/engine files")
    p.add_argument(
        "--scann-python",
        default=HERE / ".venv-scann/bin/python",
        help="interpreter with ScaNN installed",
    )
    args = p.parse_args()
    SCRATCH.mkdir(exist_ok=True)
    with threadpool_limits(limits=1):
        for name in args.datasets:
            for kind in args.engines:
                if args.resume and complete(RESULTS / f"{name}--{kind}.json"):
                    continue
                if kind in SCANN:
                    command = [args.scann_python, HERE / "scann_engine.py", name, kind]
                    subprocess.run(command, check=True)
                else:
                    run(name, kind)
