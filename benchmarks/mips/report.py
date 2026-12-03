"""Validate the serialized runs, render both k tables and plot the measured Pareto fronts."""

import json
import os
from pathlib import Path

os.environ.setdefault(
    "MPLCONFIGDIR", str(Path(__file__).resolve().parent / "scratch" / "matplotlib")
)
import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np
from prepare import DATASETS, HERE, RESULTS
from run import ENGINES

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
    "scann": "ScaNN tree-AH",
    "hinny": "Hinny",
    "rabitq-f16": "RaBitQ FP16",
    "rabitq-f32": "RaBitQ FP32",
    "rabitq-budget": "RaBitQ FP16, matched bytes",
    "rabitq-rot": "RaBitQ FP16, rotated",
    "pq-f32": "PQ FP32",
    "ivfflat": "IVFFlat",
    "hnsw": "HNSWFlat",
    "usearch": "USearch FP16",
    "flat": "FlatIP",
}
COLORS = {
    "scann": "#008b91",
    "hinny": "#15141b",
    "rabitq-budget": "#b33232",
    "rabitq-f16": "#d87424",
    "rabitq-f32": "#bc8294",
    "rabitq-rot": "#bd820a",
    "pq-f32": "#8c56a4",
    "ivfflat": "#287956",
    "hnsw": "#297da8",
    "usearch": "#687221",
    "flat": "#656565",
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


def summaries(rows, target):
    eligible = [r for r in rows if r["recall"] >= target]
    return max(eligible, key=lambda r: r["qps"]) if eligible else None


def pareto(rows):
    frontier = []
    best = 0
    for r in sorted(rows, key=lambda r: (-r["recall"], -r["qps"])):
        if r["qps"] > best and (not frontier or r["recall"] < frontier[-1]["recall"]):
            frontier.append(r)
            best = r["qps"]
    return frontier[::-1]


def metrics(row):
    if row is None:
        return ["—"] * 4
    return [
        f"{row['recall']:.4f}",
        f"{row['qps']:,.0f}",
        f"{row['p50_ms']:.4f}",
        f"{row['p99_ms']:.4f}",
    ]


def plot(runs):
    fig, axes = plt.subplots(2, 4, figsize=(15.4, 7.3), sharex=True, layout="constrained")
    for ds, ax in zip(DATASETS, axes.flat):
        for engine in ENGINES:
            points = pareto([r for r in runs[ds, engine]["rows"] if r["k"] == 10])
            ax.plot(
                [-np.log10(max(1 - r["recall"], 0.00025)) for r in points],
                [r["qps"] for r in points],
                color=COLORS[engine],
                label=LABELS[engine],
                marker="o",
                markersize=2.6,
                linewidth=1.8 if engine in ("hinny", "rabitq-budget") else 1,
            )
        auto = next(
            r for r in runs[ds, "hinny"]["rows"] if r["k"] == 10 and r["setting"] == {"nprobe": 0}
        )
        ax.scatter(
            [-np.log10(max(1 - auto["recall"], 0.00025))],
            [auto["qps"]],
            marker="*",
            s=64,
            color=COLORS["hinny"],
            zorder=5,
        )
        ax.set(title=NAMES[ds], yscale="log", xlim=(-0.05, 3.72))
        ax.set_xticks([0, 1, 2, 3, -np.log10(0.00025)], ["0", ".9", ".99", ".999", "1"])
        ax.tick_params(axis="x", labelbottom=True)
        ax.grid(True, which="major", alpha=0.22)
        ax.spines[["top", "right"]].set_visible(False)
    axes.flat[-1].axis("off")
    hs, ls = axes.flat[0].get_legend_handles_labels()
    from matplotlib.lines import Line2D

    hs.append(Line2D([], [], color=COLORS["hinny"], linestyle="", marker="*"))
    axes.flat[-1].legend(hs, [*ls, "Hinny calibrated default"], loc="center left", frameon=False)
    fig.supylabel("Queries per second · logarithmic scale")
    fig.supxlabel("Recall@10 · ticks spaced by log miss rate, perfect recall at the right endpoint")
    fig.savefig(HERE / "pareto.png", dpi=170)
    plt.close(fig)


def report():
    runs, dataset_stats = {}, {}
    for ds in DATASETS:
        meta = read(f"{ds}-data.json")
        dataset_stats[ds] = meta
        for kind in ENGINES:
            a = read(f"{ds}--{kind}.json")
            assert a["dataset"] == ds and a["engine"] == kind and a["data_sha256"] == meta["sha256"]
            assert (a["n"], a["d"]) == (meta["database"]["N"], meta["database"]["D"])
            assert a["nq"] == meta["queries"]["N"]
            assert a["size_bytes"] == sum(a["files"].values())
            assert {r["k"] for r in a["rows"]} == {10, 100}
            assert np.isclose(a["bytes_per_vector"] * a["n"], a["size_bytes"])
            assert a["environment"]["omp_threads"] == 1
            assert len({(r["k"], setting(r)) for r in a["rows"]}) == len(a["rows"])
            for r in a["rows"]:
                ns = np.array(r["latency_ns"])
                assert len(ns) == a["nq"] * a["timed_passes"] and np.all(ns > 0)
                assert 0 <= r["recall"] <= 1
                assert r["recall"] == r["correct"] / (a["nq"] * r["k"])
                assert np.isclose(r["qps"], 1e9 / ns.mean())
                assert np.isclose(
                    [r["p50_ms"], r["p99_ms"]], np.percentile(ns, [50, 99]) / 1e6
                ).all()
            runs[ds, kind] = a
        h, f = runs[ds, "hinny"], runs[ds, "rabitq-budget"]
        assert h["details"]["segments"] == h["details"]["vector_generations"] == 1
        assert h["details"]["segment_sha256"] == h["details"]["rebuild_segment_sha256"]
        assert 0.995 <= f["size_bytes"] / h["size_bytes"] <= 1
        budget = read(f"{ds}-budget.json")
        assert f["size_bytes"] == budget["size_bytes"] and h["size_bytes"] == budget["target_bytes"]
        assert f["details"]["nlist"] == budget["nlist"] and f["details"]["rotation_seed"] == 1234
        assert min(r["recall"] for r in runs[ds, "flat"]["rows"]) >= 0.999

    load = [a["environment"][when][0] for a in runs.values() for when in ("load_start", "load_end")]
    vector, topic = [
        next(r for r in runs[ds, "hinny"]["rows"] if r["k"] == 10 and r["setting"] == {"nprobe": 0})
        for ds in ("vector100", "topic100")
    ]
    flat_min = min(r["recall"] for ds in DATASETS for r in runs[ds, "flat"]["rows"])
    summary = [
        "# Unnormalized inner product search",
        (
            "Seven distributions, 200 query vectors distinct from the indexed rows "
            "per distribution and two timed passes per setting. All thresholds select among measured "
            "points on these queries. See [protocol and limitations](README.md) and "
            "[all operating points](CURVES.md)."
        ),
        (
            f"The independent FAISS FP32 exhaustive search achieved a minimum recall of {flat_min:.4f} "
            "across both k values and all seven float64 reference rankings. Every Hinny index "
            "was independently rebuilt and its segment hash verified."
        ),
        (
            f"At 100× per-vector scaling, the Hinny default returned Recall@10 of {vector['recall']:.4f} "
            f"at {vector['qps']:,.0f} QPS. Giving a whole topic the same multiplier produced "
            f"{topic['recall']:.4f} at {topic['qps']:,.0f} QPS. Both runs indexed 200,000 documents "
            "with the same topic and noise draws."
        ),
        (
            f"The reference host was a 10-core Apple M1 Max with 31 GiB running Arch Linux ARM. One-minute system load "
            f"at timing boundaries ranged from {min(load):.1f} to {max(load):.1f}. "
            "Small throughput differences on this shared host warrant replication."
        ),
        "![Recall and throughput Pareto curves](pareto.png)",
        "## Hinny and FAISS RaBitQ at matched storage",
        (
            "Each row uses the fastest measured "
            "setting that reaches the specified Recall@10. FAISS uses native inner product, "
            "FP16 refinement and a complete serialized index within 0.5% below Hinny’s size. "
            "A dash means the measured sweep missed the threshold. The ratio divides Hinny QPS by FAISS QPS."
        ),
    ]
    select = []
    for ds in DATASETS:
        for target in (0.90, 0.95, 0.99):
            h, f = [
                summaries([r for r in runs[ds, kind]["rows"] if r["k"] == 10], target)
                for kind in ("hinny", "rabitq-budget")
            ]

            def cell(r):
                return "—" if r is None else f"{r['recall']:.4f} / {r['qps']:,.0f}"

            hb, fb = (runs[ds, k]["bytes_per_vector"] for k in ("hinny", "rabitq-budget"))
            select.append(
                [
                    NAMES[ds],
                    f"{target:.2f}",
                    f"{hb:.2f} / {fb:.2f}",
                    cell(h),
                    cell(f),
                    f"{h['qps'] / f['qps']:.2f}×" if h and f else "—",
                ]
            )
    summary.append(
        table(
            [
                "Dataset",
                "Recall floor",
                "B/vector, Hinny / FAISS",
                "Hinny recall / QPS",
                "FAISS recall / QPS",
                "QPS ratio",
            ],
            select,
        )
    )
    summary += [
        "## Best native RaBitQ under the same byte ceiling",
        (
            "At the 0.95 recall floor, FAISS may use any measured RaBitQ index no larger than "
            "Hinny. This permits the smaller list count when it yields better throughput. "
            "Both rotated and direct-constructor indexes compete. The columns give measured k=10 results."
        ),
    ]
    same_cap = []
    cap_ratios = {}
    for ds in DATASETS:
        h = runs[ds, "hinny"]
        candidates = [
            (r, kind)
            for kind in ("rabitq-f16", "rabitq-rot", "rabitq-budget", "rabitq-f32")
            if runs[ds, kind]["size_bytes"] <= h["size_bytes"]
            for r in runs[ds, kind]["rows"]
            if r["k"] == 10 and r["recall"] >= 0.95
        ]
        best = max(candidates, key=lambda pair: pair[0]["qps"], default=None)
        hr = summaries([r for r in h["rows"] if r["k"] == 10], 0.95)
        if best:
            fr, kind = best
            if hr:
                cap_ratios[ds] = hr["qps"] / fr["qps"]
            same_cap.append(
                [
                    NAMES[ds],
                    f"{hr['qps']:,.0f}" if hr else "—",
                    LABELS[kind],
                    f"{runs[ds, kind]['bytes_per_vector']:.2f}",
                    setting(fr),
                    f"{fr['recall']:.4f}",
                    f"{fr['qps']:,.0f}",
                ]
            )
        else:
            same_cap.append([NAMES[ds], f"{hr['qps']:,.0f}" if hr else "—", *(["—"] * 5)])
    summary.append(
        table(
            [
                "Dataset",
                "Hinny QPS",
                "Fastest eligible FAISS",
                "FAISS B/vector",
                "FAISS setting",
                "FAISS R@10",
                "FAISS QPS",
            ],
            same_cap,
        )
    )
    if all(ds in cap_ratios for ds in ("movies", "glove", "vector100", "topic100")):
        summary.insert(
            2,
            "At Recall@10 ≥ 0.95, Hinny’s throughput relative to the fastest measured native "
            "FAISS RaBitQ index under the same byte ceiling was "
            f"{cap_ratios['movies']:.2f}× on MovieLens and {cap_ratios['glove']:.2f}× on GloVe. "
            f"The ratio was {cap_ratios['vector100']:.2f}× with 100× per-vector scaling "
            f"and {cap_ratios['topic100']:.2f}× with 100× whole-topic scaling.",
        )
    summary.extend(
        [
            "## Calibrated default",
            table(
                ["Dataset", "Requested k", "Recall", "QPS", "p50 ms", "p99 ms"],
                [
                    [NAMES[ds], r["k"], *metrics(r)]
                    for ds in DATASETS
                    for r in runs[ds, "hinny"]["rows"]
                    if r["setting"] == {"nprobe": 0}
                ],
            ),
        ]
    )
    summary.append("## Vector norms")
    for side in ("database", "queries"):
        rows = []
        for ds in DATASETS:
            s = dataset_stats[ds][side]
            rows.append(
                [
                    NAMES[ds],
                    f"{s['N']:,}",
                    s["D"],
                    s["clusters"],
                    *[
                        f"{s[k]:.7g}"
                        for k in (
                            "min",
                            "p50",
                            "p95",
                            "p99",
                            "max",
                            "max_over_p50",
                            "p99_over_p50",
                            "within",
                            "between",
                        )
                    ],
                ]
            )
        summary += [
            f"### {side.capitalize()}",
            table(
                [
                    "Dataset",
                    "N",
                    "D",
                    "Occupied clusters",
                    "Min",
                    "p50",
                    "p95",
                    "p99",
                    "Max",
                    "Max/p50",
                    "p99/p50",
                    "Within variance",
                    "Across variance",
                ],
                rows,
            ),
        ]
    summary += [
        "## Every engine at the 0.95 recall floor",
        (
            "The k=10 and k=100 searches are separate API calls. Each column group uses its "
            "fastest setting reaching 0.95 at that k. The complete table includes every setting "
            "and every latency percentile. MB are decimal. Build times include serialization."
        ),
    ]
    all_rows = [
        "# Complete search sweeps",
        (
            "Each row is one requested k at one setting, with 200 warm-up "
            "calls and 400 timed calls. See [measurement protocol](README.md) and [summary](SUMMARY.md)."
        ),
    ]
    for ds in DATASETS:
        rows = []
        all_rows.append("## " + NAMES[ds])
        detail = []
        for kind in ENGINES:
            a = runs[ds, kind]
            rows.append(
                [
                    LABELS[kind],
                    f"{a['size_bytes'] / 1e6:.2f}",
                    f"{a['bytes_per_vector']:.2f}",
                    f"{a['build_s']:.3f}",
                    *[
                        v
                        for k in (10, 100)
                        for v in metrics(summaries([r for r in a["rows"] if r["k"] == k], 0.95))
                    ],
                ]
            )
            for r in a["rows"]:
                detail.append([LABELS[kind], setting(r), r["k"], *metrics(r)])
        summary += [
            f"### {NAMES[ds]}",
            table(
                [
                    "Engine",
                    "MB",
                    "B/vector",
                    "Build s",
                    "R@10",
                    "QPS@10",
                    "p50@10 ms",
                    "p99@10 ms",
                    "R@100",
                    "QPS@100",
                    "p50@100 ms",
                    "p99@100 ms",
                ],
                rows,
            ),
        ]
        summary.append("Recall@10 ≥ 0.99")
        summary.append(table(["Engine", "B/vector", "R@10", "QPS", "p50 ms", "p99 ms"], [
            [LABELS[kind], format(runs[ds, kind]["bytes_per_vector"], ".2f"),
             *metrics(summaries([r for r in runs[ds, kind]["rows"] if r["k"] == 10], 0.99))]
            for kind in ENGINES
        ]))
        all_rows.append(
            table(["Engine", "Setting", "k", "Recall", "QPS", "p50 ms", "p99 ms"], detail)
        )
    summary.append("## Full-precision norm statistics")
    keys = ("min", "p50", "p95", "p99", "max", "max_over_p50", "p99_over_p50", "clusters", "within", "between", "total")
    summary.append(table(["Dataset", "Population", *keys], [
        [NAMES[ds], pop, *(dataset_stats[ds][pop][key] for key in keys)]
        for ds in DATASETS for pop in ("database", "queries")
    ]))
    (HERE / "SUMMARY.md").write_text("\n\n".join(summary) + "\n")
    (HERE / "CURVES.md").write_text("\n\n".join(all_rows) + "\n")
    plot(runs)
    print(
        f"Validated {len(runs)} dataset/engine runs, "
        f"{sum(len(a['rows']) for a in runs.values()):,} operating points.",
        flush=True,
    )


if __name__ == "__main__":
    report()
