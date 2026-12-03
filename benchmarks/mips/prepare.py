"""Prepare canonical float32 inputs, norm diagnostics and exhaustive float64 top-100."""

import argparse
import gzip
import hashlib
import io
import json
import os
import subprocess
import tempfile
import zipfile
from pathlib import Path
from urllib.request import urlretrieve

import faiss
import numpy as np
from paths import DATA, HERE, RESULTS
from scipy import sparse
from threadpoolctl import threadpool_limits

SEED = 20261202
# The queries of protocol 1. They stay the first of the tuning queries, so nothing is tested on them.
FIRST = 200
CONTROL = ["base", "vector10", "vector100", "topic10", "topic100"]
DATASETS = ["movies", "glove", *CONTROL]
SOURCES = {
    "ml-20m.zip": (
        "https://files.grouplens.org/datasets/movielens/ml-20m.zip",
        "96f243c338a8665f6bcc89c53edf6ee39162a846940de6b7c8c48aeada765ff3",
    ),
    "glove-wiki-gigaword-200.gz": (
        "https://github.com/piskvorky/gensim-data/releases/download/glove-wiki-gigaword-200/glove-wiki-gigaword-200.gz",
        "05a24fc412ff2b79bc15f67765fb561182619eef3bfba98bf3f739f33935f07a",
    ),
}


def source(name):
    path = DATA / name
    url, expected = SOURCES[name]
    if not path.exists():
        with tempfile.TemporaryDirectory(dir=DATA) as tmp:
            download = Path(tmp) / name
            urlretrieve(url, download)
            if digest(download) != expected:
                raise ValueError(f"checksum mismatch: {url}")
            download.replace(path)
    if digest(path) != expected:
        raise ValueError(f"checksum mismatch: {path}")
    return path


def digest(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def extend_choice(first, population, total, taken=()):
    """`first`, then further distinct rows up to `total`, from a generator of their own: how many
    queries there are changes neither the indexed rows nor the queries before."""
    if total <= len(first):
        return first[:total]
    used = np.zeros(population, bool)
    used[first] = True
    used[np.asarray(taken, dtype=np.int64)] = True
    rest = np.flatnonzero(~used)
    more = total - len(first)
    if more > len(rest):
        raise ValueError(f"{total} queries asked for, {len(first) + len(rest)} rows available")
    extra = np.random.default_rng(SEED + 1).choice(rest, more, replace=False)
    return np.concatenate([first, extra])


def movies(nq):
    # Only observed item and user IDs become rows. Missing ratings enter SVD as zeros.
    with zipfile.ZipFile(source("ml-20m.zip")) as z, z.open("ml-20m/ratings.csv") as f:
        next(f)
        from itertools import islice

        chunks = []
        while lines := list(islice(f, 100_000)):
            chunks.append(
                np.loadtxt(
                    io.BytesIO(b"".join(lines)), delimiter=",", usecols=(0, 1, 2), dtype=np.float32
                )
            )
    entries = np.concatenate(chunks)
    del chunks
    _, users = np.unique(entries[:, 0].astype(np.int32), return_inverse=True)
    _, items = np.unique(entries[:, 1].astype(np.int32), return_inverse=True)
    a = sparse.csr_matrix((entries[:, 2], (users, items)))
    del entries, users, items
    rng = np.random.default_rng(SEED)
    projection = rng.standard_normal((a.shape[1], 144), dtype=np.float32)
    basis, _ = np.linalg.qr(a @ projection, mode="reduced")
    for _ in range(3):
        v, _ = np.linalg.qr(a.T @ basis, mode="reduced")
        basis, _ = np.linalg.qr(a @ v, mode="reduced")
    u, s, vt = np.linalg.svd((a.T @ basis).T, full_matrices=False)
    scale = np.sqrt(s[:128])
    user_ids = extend_choice(rng.choice(a.shape[0], FIRST, replace=False), a.shape[0], nq)
    return vt[:128].T * scale, (basis[user_ids] @ u[:, :128]) * scale, None, None


def glove(nq):
    with gzip.open(source("glove-wiki-gigaword-200.gz"), "rb") as f:
        count, dims = map(int, next(f).split())
        rng = np.random.default_rng(SEED)
        chosen = rng.choice(count, 100_000 + FIRST, replace=False)
        documents, first = chosen[:100_000], chosen[100_000:]
        chosen = np.concatenate([documents, extend_choice(first, count, nq, documents)])
        ids = {int(source_id): i for i, source_id in enumerate(chosen)}
        data = np.empty((len(chosen), dims), np.float32)
        found = 0
        for source_id, line in enumerate(f):
            if source_id in ids:
                data[ids[source_id]] = np.fromstring(
                    line.split(maxsplit=1)[1].decode(), sep=" ", dtype=np.float32
                )
                found += 1
        assert found == len(chosen)
    return data[:-nq], data[-nq:], None, None


def controlled(name, documents, nq):
    scale = 1 if name == "base" else int(name.removeprefix("topic").removeprefix("vector"))
    env = {**os.environ, "SPREAD_BY": "topic" if name.startswith("topic") else "vector"}
    with tempfile.TemporaryDirectory(dir=DATA) as tmp:
        rows = str(documents + nq)
        subprocess.run([DATA / "export", tmp, str(scale), rows], env=env, check=True)
        data = np.fromfile(Path(tmp) / "vectors.f32", "<f4").reshape(-1, 256)
        topics = np.fromfile(Path(tmp) / "topics.u32", "<u4")
    return data[:-nq], data[-nq:], topics[:-nq], topics[-nq:]


def assign_clusters(x, q):
    # Independent descriptive partition using directions only. Never an engine input.
    def unit(v):
        return v / np.maximum(np.linalg.norm(v, axis=1, keepdims=True), 1e-30)

    model = faiss.Kmeans(
        x.shape[1],
        round(np.sqrt(len(x))),
        niter=20,
        seed=SEED,
        spherical=True,
        gpu=False,
        max_points_per_centroid=128,
    )
    model.train(unit(x))
    return tuple(model.index.search(unit(a), 1)[1].ravel() for a in (x, q))


def norm_stats(x, group):
    norms = np.linalg.norm(x.astype(np.float64), axis=1)
    _, codes = np.unique(group, return_inverse=True)
    count = np.bincount(codes)
    means = np.bincount(codes, weights=norms) / count
    within = np.mean((norms - means[codes]) ** 2)
    between = np.average((means - norms.mean()) ** 2, weights=count)
    assert np.isclose(within + between, norms.var())
    median, p95, p99 = np.percentile(norms, (50, 95, 99))
    return {
        "N": len(x),
        "D": x.shape[1],
        "min": norms.min(),
        "p50": median,
        "p95": p95,
        "p99": p99,
        "max": norms.max(),
        "max_over_p50": norms.max() / median,
        "p99_over_p50": p99 / median,
        "clusters": len(count),
        "within": within,
        "between": between,
        "total": norms.var(),
    }


def prepare(name, tune, test, documents):
    dest = DATA / name
    dest.mkdir(exist_ok=True)
    nq = tune + test
    x, q, group, query_group = (
        movies(nq)
        if name == "movies"
        else glove(nq)
        if name == "glove"
        else controlled(name, documents, nq)
    )
    x, q = (np.ascontiguousarray(a, dtype=np.float32) for a in (x, q))
    if group is None:
        group, query_group = assign_clusters(x, q)
    # Full enumeration in double precision, descending score, ascending ID for equal scores.
    xd = x.astype(np.float64)
    gt = []
    ties = {10: 0, 100: 0}
    for batch in np.array_split(q, 10):
        for scores in batch.astype(np.float64) @ xd.T:
            top = np.argsort(-scores, kind="stable")[:101]
            for k in ties:
                ties[k] += int(scores[top[k - 1]] == scores[top[k]])
            gt.append(top[:100])
    meta = {
        "dataset": name,
        "database": norm_stats(x, group),
        "queries": norm_stats(q, query_group),
        "partition": "generator topics" if name in CONTROL else "database spherical k-means",
        "boundary_ties": ties,
        # The first rows of q are the tuning queries, the rest the test queries.
        "split": {"tune": tune, "test": test},
        "sha256": {},
    }
    for key, array in {
        "x": x,
        "q": q,
        "gt": np.array(gt),
        "group": group,
        "query_group": query_group,
    }.items():
        path = dest / (key + ".npy")
        np.save(path, array)
        meta["sha256"][key] = digest(path)
    (RESULTS / (name + "-data.json")).write_text(json.dumps(meta, indent=2) + "\n")
    print(name, meta["database"], flush=True)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("datasets", nargs="*", default=DATASETS)
    p.add_argument("--queries", type=int, default=1000, help="held-out test queries")
    p.add_argument("--tune-queries", type=int, default=1000, help="disjoint tuning queries")
    p.add_argument(
        "--documents", type=int, default=200_000, help="indexed rows of each controlled dataset"
    )
    args = p.parse_args()
    if min(args.queries, args.tune_queries) < 1 or args.documents < 101:
        p.error("at least one query of each kind and 101 documents")
    DATA.mkdir(parents=True, exist_ok=True)
    RESULTS.mkdir(exist_ok=True)
    if set(args.datasets) & set(CONTROL):
        subprocess.run(
            ["rustc", "--edition=2024", "-O", HERE / "export.rs", "-o", DATA / "export"], check=True
        )
    faiss.omp_set_num_threads(1)
    with threadpool_limits(limits=1):
        for ds in args.datasets:
            if ds not in DATASETS:
                p.error(ds)
            prepare(ds, args.tune_queries, args.queries, args.documents)
