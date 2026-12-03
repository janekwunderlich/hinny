"""Validate the serialized runs, render the summary and Pareto tables, and plot the fronts.

Settings are chosen on the tuning queries. Every number reported for them is from the disjoint
test queries.
"""

import argparse
import json
import os

from paths import RESULTS, ROOT, SCRATCH

os.environ.setdefault("MPLCONFIGDIR", str(SCRATCH / "matplotlib"))
import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np
from prepare import DATASETS
from run import ENGINES
from timing import KS, PROTOCOL, fastest, pareto

FLOORS = (0.90, 0.95, 0.99)
RESAMPLES = 2000
NAMES = {
    "movies": "MovieLens-20M",
    "glove": "GloVe-200",
    "base": "Clustered 1×",
    "vector10": "Per-vector 10×",
    "vector100": "Per-vector 100×",
    "topic10": "Per-topic 10×",
    "topic100": "Per-topic 100×",
}
LABELS = {
    "hinny": "Hinny",
    "rabitq-f16": "RaBitQ FP16",
    "rabitq-f32": "RaBitQ FP32",
    "rabitq-budget": "RaBitQ FP16, matched bytes",
    "rabitq-rot": "RaBitQ FP16, rotated",
    "pq-f32": "PQ FP32",
    "pq-f16": "PQ FP16",
    "pq-f16-rot": "PQ FP16, rotated",
    "ivfflat": "IVFFlat",
    "hnsw": "HNSWFlat",
    "usearch": "USearch FP16",
    "flat": "FlatIP",
    "scann": "ScaNN tree-AH",
    "scann-soar": "ScaNN SOAR",
    "scann-generic": "ScaNN, generic partitions",
    "scann-scaled": "ScaNN, scaled threshold",
    "scann-bf16": "ScaNN BF16",
}
# One line a family in the figure: the best of its variants, as the tuning queries rank them.
FAMILIES = {
    "Hinny": (["hinny"], "#257de0"),
    "FAISS RaBitQ": ([e for e in ENGINES if e.startswith("rabitq")], "#f47230"),
    "FAISS PQ": ([e for e in ENGINES if e.startswith("pq")], "#00b894"),
    "FAISS IVFFlat": (["ivfflat"], "#f2a600"),
    "FAISS HNSWFlat": (["hnsw"], "#ee7fac"),
    "USearch FP16": (["usearch"], "#008a17"),
    "ScaNN": ([e for e in ENGINES if e.startswith("scann")], "#6a4ce2"),
}


def read(path):
    return json.loads((RESULTS / path).read_text())


def table(headers, rows):
    return "\n".join(
        [
            "| " + " | ".join(headers) + " |",
            "|" + "|".join(["---"] * len(headers)) + "|",
            *["| " + " | ".join(map(str, row)) + " |" for row in rows],
        ]
    )


def setting(row):
    return (
        ", ".join(
            ("auto" if k == "nprobe" and v == 0 else f"{k}={v}") for k, v in row["setting"].items()
        )
        or "exhaustive"
    )


def interval(row):
    """The 95% percentile bootstrap interval of recall, resampling whole queries."""
    share = np.array(row["hits"]) / row["k"]
    rng = np.random.default_rng(20261202)
    draws = rng.integers(len(share), size=(RESAMPLES, len(share)))
    return np.percentile(share[draws].mean(axis=1), [2.5, 97.5])


def at_k(rows, k):
    return [r for r in rows if r["k"] == k]


def tested(a, tuned):
    """The test row of a setting chosen on the tuning rows."""
    return next(r for r in a["test_rows"] if r["k"] == tuned["k"] and r["setting"] == tuned["setting"])


def choose(a, floor, k=10):
    """The test row of the setting that was fastest on the tuning queries at a recall floor."""
    tuned = fastest(at_k(a["rows"], k), floor)
    return tested(a, tuned) if tuned else None


def recall_cell(row, floor=0):
    low, high = interval(row)
    missed = " †" if row["recall"] < floor else ""
    return f"{row['recall']:.4f} [{low:.4f}, {high:.4f}]{missed}"


def metrics(row, floor=0):
    if row is None:
        return ["—"] * 4
    return [
        recall_cell(row, floor),
        f"{row['qps']:,.0f}",
        f"{row['p50_ms']:.4f}",
        f"{row['p99_ms']:.4f}",
    ]


def rerank(a):
    return a["details"]["rerank"]


def validate(a, ds, kind, meta):
    if a.get("protocol") != PROTOCOL:
        raise SystemExit(
            f"{ds}--{kind}.json is from protocol {a.get('protocol', 1)}, without held-out test "
            "queries. Rerun it with run.py, or point MIPS_ROOT at a new run."
        )
    assert a["dataset"] == ds and a["engine"] == kind and a["data_sha256"] == meta["sha256"]
    assert (a["n"], a["d"]) == (meta["database"]["N"], meta["database"]["D"])
    assert a["split"] == meta["split"]
    assert sum(a["split"].values()) == meta["queries"]["N"]
    assert a["size_bytes"] == sum(a["files"].values()) == sum(a["memory"].values())
    assert a["environment"]["omp_threads"] == 1
    assert {r["k"] for r in a["rows"]} == {r["k"] for r in a["test_rows"]} == set(KS)
    for r in a["test_rows"]:
        ns = np.array(r["latency_ns"])
        assert len(ns) == a["split"]["test"] * a["timed_passes"] and np.all(ns > 0)
        assert len(r["hits"]) == a["split"]["test"] and sum(r["hits"]) == r["correct"]
        assert r["recall"] == r["correct"] / (a["split"]["test"] * r["k"])
        assert np.isclose(r["qps"], 1e9 / ns.mean())
        assert np.isclose([r["p50_ms"], r["p99_ms"]], np.percentile(ns, [50, 99]) / 1e6).all()
    if kind == "hinny":
        assert a["details"]["segments"] == a["details"]["vector_generations"] == 1
        assert a["details"]["segment_sha256"] == a["details"]["rebuild_segment_sha256"]
    if kind == "flat":
        assert min(r["recall"] for r in a["rows"] + a["test_rows"]) >= 0.999


def family_front(runs, ds, engines):
    """The test rows of the settings on the tuning frontier of several engines taken together."""
    pooled = [
        dict(r, engine=e) for e in engines if (ds, e) in runs for r in at_k(runs[ds, e]["rows"], 10)
    ]
    rows = [tested(runs[ds, r["engine"]], r) for r in pareto(pooled)]
    return sorted(rows, key=lambda r: r["recall"])


def plot(runs, datasets):
    # One cell more than there are datasets, for the legend.
    cells = len(datasets) + 1
    columns = min(4, cells)
    lines = -(-cells // columns)
    size = (max(7.7, 3.85 * columns), 3.65 * lines)
    fig, axes = plt.subplots(
        lines, columns, figsize=size, sharex=True, squeeze=False, layout="constrained"
    )
    # Recall 1 goes at the right end, one miss in twice the test results.
    least = 1 / (20 * max(a["split"]["test"] for a in runs.values()))

    def place(row):
        return -np.log10(max(1 - row["recall"], least))

    for ds, ax in zip(datasets, axes.flat):
        for name, (engines, color) in FAMILIES.items():
            points = family_front(runs, ds, engines)
            if not points:
                continue
            ax.plot(
                [place(r) for r in points],
                [r["qps"] for r in points],
                color=color,
                label=name,
                marker="o",
                markersize=4,
                markeredgecolor="white",
                markeredgewidth=0.5,
                linewidth=2,
                zorder=4 if name == "Hinny" else 3,
            )
        if (ds, "flat") in runs:
            (flat,) = at_k(runs[ds, "flat"]["test_rows"], 10)
            ax.axhline(flat["qps"], color="#656565", linestyle="--", linewidth=1.2, label="FlatIP")
        ax.set(title=NAMES[ds], yscale="log")
        ticks = [t for t in (0, 1, 2, 3) if t < -np.log10(least) - 0.3]
        ax.set_xticks(
            [*ticks, -np.log10(least)], [*["0", ".9", ".99", ".999"][: len(ticks)], "1"]
        )
        ax.tick_params(axis="x", labelbottom=True)
        ax.grid(True, which="major", alpha=0.22)
        ax.spines[["top", "right"]].set_visible(False)
    for ax in axes.flat[len(datasets) :]:
        ax.axis("off")
    legend = {}
    for ax in axes.flat:
        for handle, label in zip(*ax.get_legend_handles_labels()):
            legend.setdefault(label, handle)
    axes.flat[len(datasets)].legend(
        legend.values(), legend.keys(), loc="center left", frameon=False
    )
    fig.supylabel("Queries per second · logarithmic scale")
    fig.supxlabel("Recall@10 on test queries · ticks spaced by log miss rate")
    fig.savefig(ROOT / "pareto.png", dpi=170)
    plt.close(fig)


def slower_than_flat(runs, ds):
    """Engines whose chosen setting is slower than searching every vector, by floor."""
    rows = []
    if (ds, "flat") not in runs:
        return rows
    for kind in ENGINES:
        if kind == "flat" or (ds, kind) not in runs:
            continue
        for k in KS:
            for floor in FLOORS:
                r, flat = choose(runs[ds, kind], floor, k), choose(runs[ds, "flat"], floor, k)
                if r and r["qps"] < flat["qps"]:
                    ratio = f"{r['qps'] / flat['qps']:.2f}×"
                    values = [f"{r['qps']:,.0f}", f"{flat['qps']:,.0f}", ratio]
                    rows.append([NAMES[ds], k, f"{floor:.2f}", LABELS[kind], setting(r), *values])
    return rows


def under_ceiling(runs, ds):
    """Every engine no larger than Hinny's index: the fastest on the tuning queries, by floor."""
    h = runs[ds, "hinny"]
    rows = []
    for floor in FLOORS:
        fits = [
            (tuned, kind)
            for kind in ENGINES
            if kind != "hinny" and (ds, kind) in runs
            if runs[ds, kind]["size_bytes"] <= h["size_bytes"]
            if (tuned := fastest(at_k(runs[ds, kind]["rows"], 10), floor))
        ]
        best = max(fits, key=lambda pair: pair[0]["qps"], default=None)
        mine = choose(h, floor)
        cells = [NAMES[ds], f"{floor:.2f}"]
        cells += [recall_cell(mine, floor), f"{mine['qps']:,.0f}"] if mine else ["—"] * 2
        if best:
            other = runs[ds, best[1]]
            r = tested(other, best[0])
            cells += [LABELS[best[1]], f"{other['bytes_per_vector']:.2f}", setting(r)]
            cells += [recall_cell(r, floor), f"{r['qps']:,.0f}"]
            cells.append(f"{mine['qps'] / r['qps']:.2f}×" if mine else "—")
        else:
            cells += ["—"] * 6
        rows.append(cells)
    return rows


def norm_tables(stats):
    keys = ("min", "p50", "p95", "p99", "max", "max_over_p50", "p99_over_p50")
    keys += ("clusters", "within", "between", "total")
    return table(
        ["Dataset", "Population", "N", "D", *keys],
        [
            [NAMES[ds], side, meta[side]["N"], meta[side]["D"]]
            + [f"{meta[side][key]:.7g}" for key in keys]
            for ds, meta in stats.items()
            for side in ("database", "queries")
        ],
    )


def report(datasets):
    runs, stats = {}, {}
    for ds in datasets:
        if not (RESULTS / f"{ds}-data.json").exists():
            continue
        meta = read(f"{ds}-data.json")
        for kind in ENGINES:
            if (RESULTS / f"{ds}--{kind}.json").exists():
                a = read(f"{ds}--{kind}.json")
                validate(a, ds, kind, meta)
                runs[ds, kind] = a
                stats[ds] = meta
    if not runs:
        raise SystemExit(f"No results in {RESULTS}")
    datasets = list(stats)
    missing = [
        f"{NAMES[ds]}: {' · '.join(LABELS[k] for k in absent)}"
        for ds in datasets
        if (absent := [k for k in ENGINES if (ds, k) not in runs])
    ]
    splits = sorted({(a["split"]["tune"], a["split"]["test"]) for a in runs.values()})
    hosts = sorted({a["environment"]["platform"] for a in runs.values()})
    load = [a["environment"][when][0] for a in runs.values() for when in ("load_start", "load_end")]
    summary = [
        "# Unnormalized inner product search",
        (
            "Settings are chosen on tuning queries and reported on disjoint test queries ("
            + "; ".join(f"{t:,} tuning, {n:,} test" for t, n in splits)
            + "). Brackets are 95% percentile bootstrap intervals of recall over the test "
            f"queries ({RESAMPLES:,} resamples). They describe the choice of queries, and "
            "neither rebuilds of an index nor timing noise, and collapse to a point when every "
            "query is answered alike. † marks a setting that reached the floor on the tuning "
            "queries and fell short of it on the test queries. See [protocol and "
            "limitations](README.md) and [all Pareto points](CURVES.md)."
        ),
        (
            f"Hosts: {'; '.join(hosts)}. One-minute system load at timing boundaries ranged from "
            f"{min(load):.1f} to {max(load):.1f}."
        ),
    ]
    if missing:
        summary.append("Not measured in this run. " + ". ".join(missing) + ".")
    summary += [
        "![Recall and throughput Pareto curves](pareto.png)",
        "## Baselines slower than exhaustive search",
        (
            "FlatIP scores every FP32 vector and has exact recall. An engine slower than it at a "
            "recall floor is no meaningful baseline there, and a speedup over it says little. "
            "Such entries carry ⚠ in the tables below."
        ),
    ]
    flagged = [row for ds in datasets for row in slower_than_flat(runs, ds)]
    unchecked = [NAMES[ds] for ds in datasets if (ds, "flat") not in runs]
    if unchecked:
        summary.append("FlatIP was not measured, so nothing is flagged: " + ", ".join(unchecked))
    if flagged:
        headers = ["Dataset", "k", "Floor", "Engine", "Setting", "QPS", "FlatIP QPS", "Ratio"]
        summary.append(table(headers, flagged))
    elif len(unchecked) < len(datasets):
        summary.append("None in this run.")
    summary += [
        "## Fastest engine no larger than Hinny",
        (
            "Any other measured engine whose complete serialized index is no larger than Hinny’s "
            "competes. The tuning queries choose the engine and its setting. The ratio divides "
            "Hinny QPS by the other engine’s."
        ),
        table(
            [
                "Dataset",
                "Floor",
                "Hinny R@10",
                "Hinny QPS",
                "Engine",
                "B/vector",
                "Setting",
                "R@10",
                "QPS",
                "QPS ratio",
            ],
            [row for ds in datasets if (ds, "hinny") in runs for row in under_ceiling(runs, ds)],
        ),
        "## Storage and reranking precision",
        (
            "Reranking precision is not equal across engines. Hinny, RaBitQ FP16 and PQ FP16 "
            "rerank from two bytes a dimension. ScaNN tree-AH, RaBitQ FP32 and PQ FP32 rerank "
            "from four, which costs storage and gives exact scores. ScaNN BF16 takes two bytes a "
            "dimension with fewer mantissa bits than FP16. ScaNN’s parts are its serialized "
            "files. For the others, the full vectors are counted from N, D and their precision, "
            "and the rest of the index is one number."
        ),
        table(
            ["Dataset", "Engine", "Rerank", "MB", "B/vector", "Build s", "Parts, MB"],
            [
                [
                    NAMES[ds],
                    LABELS[kind],
                    rerank(a),
                    f"{a['size_bytes'] / 1e6:.2f}",
                    f"{a['bytes_per_vector']:.2f}",
                    f"{a['build_s']:.3f}",
                    ", ".join(f"{part} {size / 1e6:.3f}" for part, size in a["memory"].items()),
                ]
                for (ds, kind), a in runs.items()
            ],
        ),
        "## Every engine by recall floor",
        "The k=10 and k=100 searches are separate API calls, with a setting chosen for each.",
    ]
    for ds in datasets:
        slow = {tuple(row[1:4]) for row in flagged if row[0] == NAMES[ds]}
        summary.append("### " + NAMES[ds])
        for k in KS:
            rows = []
            for floor in FLOORS:
                for kind in ENGINES:
                    if (ds, kind) not in runs:
                        continue
                    mark = " ⚠" if (k, f"{floor:.2f}", LABELS[kind]) in slow else ""
                    r = choose(runs[ds, kind], floor, k)
                    cells = [f"{floor:.2f}", LABELS[kind] + mark, rerank(runs[ds, kind])]
                    rows.append([*cells, setting(r) if r else "—", *metrics(r, floor)])
            headers = ["Floor", "Engine", "Rerank", "Setting", f"R@{k} [95% CI]"]
            summary.append(table([*headers, "QPS", "p50 ms", "p99 ms"], rows))
    defaults = [
        [NAMES[ds], r["k"], *metrics(r)]
        for ds in datasets
        if (ds, "hinny") in runs
        for r in runs[ds, "hinny"]["test_rows"]
        if r["setting"] == {"nprobe": 0}
    ]
    summary += [
        "## Hinny’s calibrated default",
        table(["Dataset", "k", "Recall [95% CI]", "QPS", "p50 ms", "p99 ms"], defaults),
        "## Vector norms",
        norm_tables(stats),
    ]
    curves = [
        "# Pareto curves",
        (
            "For each engine and k, the settings no other setting of that engine matched in both "
            "recall and throughput on the tuning queries, with their measurements on the test "
            "queries. The sweeps they come from are in the JSON files’ `rows`. "
            "See [protocol](README.md) and [summary](SUMMARY.md)."
        ),
    ]
    for ds in datasets:
        curves.append("## " + NAMES[ds])
        for k in KS:
            rows = []
            for kind in ENGINES:
                if (ds, kind) not in runs:
                    continue
                a = runs[ds, kind]
                for tuned in pareto(at_k(a["rows"], k)):
                    r = tested(a, tuned)
                    rows.append([LABELS[kind], setting(r), f"{tuned['recall']:.4f}", *metrics(r)])
            headers = ["Engine", "Setting", "Tuning recall", f"R@{k} [95% CI]"]
            curves += [f"### Recall@{k}", table([*headers, "QPS", "p50 ms", "p99 ms"], rows)]
    (ROOT / "SUMMARY.md").write_text("\n\n".join(summary) + "\n")
    (ROOT / "CURVES.md").write_text("\n\n".join(curves) + "\n")
    plot(runs, datasets)
    print(
        f"Validated {len(runs)} dataset/engine runs, "
        f"{sum(len(a['rows']) for a in runs.values()):,} tuning and "
        f"{sum(len(a['test_rows']) for a in runs.values()):,} test measurements.",
        flush=True,
    )


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("datasets", nargs="*", default=DATASETS)
    args = p.parse_args()
    if unknown := set(args.datasets) - set(DATASETS):
        p.error(f"unknown datasets: {', '.join(sorted(unknown))}")
    report(args.datasets)
