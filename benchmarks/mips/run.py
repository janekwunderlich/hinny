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
from prepare import DATA, DATASETS, HERE, RESULTS, digest
from threadpoolctl import threadpool_info, threadpool_limits
from usearch.index import Index as USearch
from usearch.index import MetricKind

ENGINES = [
    "hinny",
    "rabitq-f16",
    "rabitq-f32",
    "pq-f32",
    "ivfflat",
    "hnsw",
    "usearch",
    "flat",
    "rabitq-rot",
    "rabitq-budget",
]
BUILDER_THREADS = 1
PASSES = 2


def grid(nlist):
    return sorted({p for p in (1, 2, 4, 8, 16, 32, 64, 128, nlist) if p <= nlist})


def paper_grid(nlist):
    # Intermediate probes narrow the large recall jump near saturation on real embeddings.
    extra = (3, 6, 12, 24, 48, 96, 192, 256, 320)
    return sorted(set(grid(nlist)) | {p for p in extra if p < nlist})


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
        settings = [{"efSearch": e} for e in (16, 64, 256, 1024)]
    else:
        if kind == "ivfflat":
            base = faiss.IndexIVFFlat(q, d, nlist, ip)
        elif kind.startswith("rabitq"):
            base = faiss.IndexIVFRaBitQFastScan(q, d, nlist, ip)
            details.update(qb=int(base.qb), bbs=int(base.bbs))
        else:
            base = faiss.IndexIVFPQFastScan(q, d, nlist, d // 4, 4, ip)
            details.update(M=d // 4, nbits=4)
        owners.append(base)
        candidate = base
        if kind in ("rabitq-rot", "rabitq-budget"):
            rotation = faiss.RandomRotationMatrix(d, d)
            rotation.init(1234)
            candidate = faiss.IndexPreTransform(rotation, base)
            owners.extend([rotation, candidate])
            details["rotation_seed"] = 1234
        probes = paper_grid(nlist) if kind in ("rabitq-rot", "rabitq-budget") else grid(nlist)
        if kind == "rabitq-budget":
            probes = sorted(set(probes + [p for p in (256, 512, 1024, 2048) if p < nlist]))
        settings = [{"nprobe": p} for p in probes]
        details.update(nlist=nlist)
        if kind == "ivfflat":
            index = base
        else:
            if kind in ("rabitq-f16", "rabitq-rot", "rabitq-budget"):
                refine = faiss.IndexScalarQuantizer(d, faiss.ScalarQuantizer.QT_fp16, ip)
                owners.append(refine)
                index = faiss.IndexRefine(candidate, refine)
            else:
                index = faiss.IndexRefineFlat(candidate)
            factors = (1, 4, 16, 64) if kind in ("rabitq-rot", "rabitq-budget") else (4, 16)
            settings = [dict(**s, k_factor=f) for f in factors for s in settings]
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

    settings = [{"nprobe": p} for p in [0, *paper_grid(max(1, stats["vector_clusters"]))]]
    return settings, configure, search, stats


def usearch_index(x, directory):
    index = USearch(
        ndim=x.shape[1], metric=MetricKind.IP, dtype="f16", connectivity=16, expansion_add=80
    )
    index.add(np.arange(len(x), dtype=np.uint64), x, threads=BUILDER_THREADS)
    index.save(str(directory / "index.usearch"))
    return (
        [{"expansion_search": e} for e in (16, 64, 256, 1024)],
        lambda s: setattr(index, "expansion_search", s["expansion_search"]),
        lambda v, k: index.search(v, k, threads=1).keys,
        {"dtype": "f16", "connectivity": 16, "expansion_add": 80},
    )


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


def extend_refinement(rows, configure, search, qs, gt, n, nlist):
    # On strongly skewed data the initial shortlist may miss even when all lists are scanned.
    # Extend the native baseline to a high-recall point before comparing throughput.
    for k, factor in ((10, 128), (100, 32)):
        limit = (n + k - 1) // k
        while True:
            best = max((r for r in rows if r["k"] == k), key=lambda r: (r["recall"], r["qps"]))
            if best["recall"] >= 0.99:
                break
            factor = min(factor, limit)
            probe = best["setting"]["nprobe"]
            for p in sorted({probe, min(2 * probe, nlist), nlist}):
                s = {"nprobe": p, "k_factor": factor}
                configure(s)
                rows.append(dict(setting=s, **measure(search, qs, gt, k)))
            if factor == limit:
                break
            factor *= 2


def run(name, kind):
    src = DATA / name
    inputs = json.loads((RESULTS / (name + "-data.json")).read_text())["sha256"]
    for key in ("x", "q", "gt"):
        assert digest(src / (key + ".npy")) == inputs[key]
    x, qs, gt = [np.load(src / (key + ".npy")) for key in ("x", "q", "gt")]
    with tempfile.TemporaryDirectory(dir=HERE / "scratch") as tmp:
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
        result = {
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
            "nq": len(qs),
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
        for s in settings:
            configure(s)
            for k in (10, 100):
                if k == 100 and s.get("k_factor") == 64 and kind in ("rabitq-rot", "rabitq-budget"):
                    continue
                row = dict(setting=s, **measure(search, qs, gt, k))
                if kind == "flat" and row["recall"] < 0.999:
                    raise ValueError(f"flat IP disagrees with ground truth: {row['recall']}")
                # FAISS returns -1 when a probed list has fewer than k candidates.
                result["rows"].append(row)
        if kind in ("rabitq-rot", "rabitq-budget"):
            extend_refinement(result["rows"], configure, search, qs, gt, len(x), details["nlist"])
        result["environment"]["load_end"] = os.getloadavg()
        if kind == "hinny":
            with tempfile.TemporaryDirectory(dir=HERE / "scratch") as check:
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
            f"{name} {kind}: {len(result['rows'])} (setting, k) measurements, {elapsed:.2f} s build, "
            f"{total / len(x):.1f} B/vector",
            flush=True,
        )


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--datasets", nargs="+", choices=DATASETS, default=DATASETS)
    p.add_argument(
        "--engines",
        nargs="+",
        choices=ENGINES,
        default=[e for e in ENGINES if e != "rabitq-budget"],
    )
    p.add_argument("--resume", action="store_true", help="skip complete dataset/engine files")
    args = p.parse_args()
    (HERE / "scratch").mkdir(exist_ok=True)
    with threadpool_limits(limits=1):
        for name in args.datasets:
            for kind in args.engines:
                if args.resume and (RESULTS / f"{name}--{kind}.json").exists():
                    continue
                run(name, kind)
