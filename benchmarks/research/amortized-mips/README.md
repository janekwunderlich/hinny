# Amortized MIPS routing research

This branch is an **experimental research archive**, not a proposed change to the library's production router. All tests use the pinned Hinny source at `e2fae7be0fccc3f9533363e36a9f6213cecd4e24` unless marked otherwise. Apple `ml-amips` and OTT-JAX are separately pinned in the run notes. Results are local experiments, not replications of Apple's published training hardware or full-scale benchmark.

## Latest results (December 27, 2026)

On 50,000 normalized NYTimes projected document vectors, the native Hinny router was fastest. The models were fitted on 3,500 queries, tuned on 500, and evaluated on a separate 1,000. At budgets calibrated on development data to 99% mean recall@30:

| Router | Test recall@30 | Codes scanned | Median latency (two native runs) |
| --- | ---: | ---: | ---: |
| Hinny default | 99.30% | 80.95% | 655, 655 µs |
| Local SupportNet (score MSE) | 99.20% | 84.08% | 856, 838 µs |
| Local SupportNet (projected gradient + EMA) | 99.24% | 82.83% | 835, 826 µs |
| Compact Gaussian | 99.14% | 79.98% | 686, 693 µs |
| Four-component Gaussian | 99.19% | 77.80% | 740, 733 µs |
| Sixteen witnesses | 99.35% | 92.42% | 1160, 1113 µs |

Actual held-out recall differs slightly: the table is *near* matched, not exact matched recall. The compact router's earlier GloVe latency advantage over native Hinny did not transfer; witness routing did not transfer either. A stochastic directional-derivative estimator reduced one fixed-batch loss-and-parameter-gradient calculation from 16.96 to 2.02 ms compared with a full Jacobian. This is not whole-training speedup or a novelty claim. See [the full independent benchmark](2026-12-27-nytimes/README.md) and [the proof and prior art](2026-12-27-nytimes/theory.md).

## Experiment series

- [December 23 — threshold-aware and hinge/count routing](2026-12-23-threshold/README.md)
- [December 24 — projected Gaussian mixture routing and moment limits](2026-12-24-cdf/README.md)
- [December 25 — fast CDF/compact router](2026-12-25-fast/README.md)
- [December 26 — shared covariance and native SupportNet comparison](2026-12-26-apple-native/README.md)
- [December 27 — independent normalized dataset and stochastic derivative supervision](2026-12-27-nytimes/README.md)
- [December 11–13 — historical attention MIPS results and reproduction status](2026-12-11-attention-historical/README.md) (reported results only; original harness and timing logs not recovered)
- [Earlier theoretical observations and experiment context](theory-notes.md)

## Reproduction and archive layout

Each December 23–27 dated directory contains the research scripts, Rust harness snapshot, model/export code, selected summaries, frozen configurations, and compressed per-query scan/timing CSVs. The CSVs can be opened with `gzip -dk` before running the matching summary scripts. The native inference weights and compact router metadata are preserved separately where exported as raw numeric artifacts. These are not part of the library's runtime or release builds. **Original public corpora (including copied witness-key banks), complete intermediate matrices, and Python pickle checkpoints are not vendored.** Run the data-preparation/training scripts to regenerate them; the published source URLs, heldout-selection seeds, configurations, and original artifact SHA256 manifests identify the original inputs and outputs. The hashes in the original frozen configurations refer to the exact historical artifacts; regenerate the freeze when rerunning from the source snapshots. Do not load third-party pickles.

For the latest run, clone the pinned dependencies into a temporary directory as siblings `hinny`, `ml-amips`, `ott`, and `run`. Copy the dated archive's scripts into `run`; put the downloaded HDF5 at its parent; copy `harness.rs` to the isolated Hinny checkout as `crates/hinny/examples/nytimes.rs` and compile that example. See run-specific README for commands. Several earlier scripts expect artifacts from the preceding dated run; use `HINNY_RESEARCH_ARCHIVE` to point at the reconstructed dated archive root. The original experiments used isolated workspaces. No production code or default algorithm is changed here. 
