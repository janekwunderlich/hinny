# December 11–13 attention MIPS: historical result record

**Archive status:** This is a transcription of the contemporaneous research results, not the original run log or a rerun. The older working directory and native harness were not recovered from the current experiment workspace. The December 23–27 directories in this branch contain the later preserved scripts and raw measurements; the following older figures do not yet have equivalent reproduction artifacts in the branch.

## Yi attention keys (VIBE)

Data source: [Vector Index Benchmark (VIBE)](https://huggingface.co/datasets/vector-index-bench/vibe), [paper](https://arxiv.org/html/2505.17810v3). The experiment used the unnormalized Yi-6B-200K 128-dimensional inner-product dataset: 187,843 keys, 612 Hinny lists, 3,500 fit queries, 500 validation queries and 1,000 held-out test queries. These are distinct query vectors of the same attention family, not demonstrably held-out prompts or heads. List assignment and retrieval used the same Hinny Rust storage/search/rerank kernels for the router comparisons.

A witness router ranks list L by max(w in W_L) q·w, where W_L is a small bank of actual FP16 keys selected using support-gain on fit queries. This is an approximation to the list support function and a lower bound, not a certified upper bound. Probe budgets were calibrated on validation queries for 99% candidate coverage. Reported scan fraction is codes examined, and recall is final top-30 ID recall rather than candidate coverage.

| Router | Test Recall@30 | Codes scanned | p50 (µs) | p99 (µs) |
| --- | ---: | ---: | ---: | ---: |
| Hinny default | 98.9833% | 44.9866% | 1390.57 | 3329.74 |
| Witness16 | 99.0100% | 9.1412% | 497.07 | 1122.60 |
| Local SupportNet, 1,000 optimization steps | 98.6600% | 14.5402% | not measured | not measured |

The latency numbers are from the native repeat after concurrent Apple training ended, on a shared x86 cloud host. Routing, code scan and reranking are included. The measured median ratio is 2.80× against the original Hinny router on this dataset; it is not an Apple latency comparison. The SupportNet implementation and training budget are local, not a replication of the published Apple result. Recall levels are near-matched, not equal.

## SISAP Llama attention keys

The contemporaneous notes additionally record 256,921 unnormalized 128-dimensional keys, 716 lists and 1,000 held-out queries; 700 fit and 300 validation queries. The first witness16 run achieved 98.7133% final Recall@30, examining 3.4662% of codes, versus 98.6567% and 31.3794% for a local 500-step Apple SupportNet. This is a scan-fraction comparison, not a 9× latency improvement or a universal result. The later packed-witness variants need their original harness and audit traces to be reproducible. The [December 27 NYTimes run](../2026-12-27-nytimes/README.md) includes a different witness arm on normalized document vectors and shows why the attention result should not be generalized.

## Reproduction status and planned reconstruction

The historical record describes a native Rust example called `yi_native`, data-preparation and witness-selection scripts, a validation-budget replay and timing logs. No original artifacts, exact query-split seed or timing CSV are available in this archive. Reconstruct using the VIBE public inputs, pinned Hinny source named in the archive root, and an independently specified fit/validation/test split; record dataset SHA256, query/key IDs, list assignment parity, frozen budgets, per-query recall/scan/latency, CPU and build flags. A new run must be labeled separately: it cannot be represented as a byte-identical reproduction of the historical run without recovering the original inputs and harness. Source datasets and copied witness key banks should remain outside Git.
