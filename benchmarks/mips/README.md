# Benchmarking maximum inner product search

[Results and matched-storage comparisons](SUMMARY.md) · [complete operating points](CURVES.md) · [Pareto figure](pareto.png) · [raw measurements](results/)

This suite measures retrieval of the largest unnormalized inner products on two real vector distributions and five controlled norm distributions. All engines receive the same float32 documents, query rows and row IDs. Recall measures agreement with exhaustive ranking. Recommendation and semantic relevance are separate evaluation tasks.

## Reproduce

Run from the repository root with Rust, a C toolchain, uv and Python 3.12. ScaNN uses a separate Python 3.9 environment. Source archives, prepared arrays, temporary indexes and the venv are ignored by Git. Allow several GB of scratch storage. Serial HNSW builds dominate elapsed time on this host.

```sh
cd benchmarks/mips
uv venv --python 3.12 .venv
uv pip install --python .venv/bin/python -r requirements.txt
.venv/bin/maturin build --release --locked --manifest-path ../../bindings/python/Cargo.toml -i .venv/bin/python
uv pip install --python .venv/bin/python ../../target/wheels/hinny-*.whl

export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1
.venv/bin/python prepare.py
.venv/bin/python run.py
.venv/bin/python budget.py
.venv/bin/python run.py --engines rabitq-budget
uv venv --python 3.9 .venv-scann
uv pip install --python .venv-scann/bin/python scann==1.4.2 numpy==2.0.2
.venv/bin/python run.py --engines scann
.venv/bin/python report.py
```

On a compatible rerun, the saved `*-budget.json` files supply the measured list counts, so the size calibration step is optional. `run.py --resume` skips completed engine files. For changed inputs, settings, dependency versions or hardware, use a fresh output directory/checkout or rerun without `--resume`. Individual stages accept dataset names, for example `prepare.py movies`, `run.py --datasets movies --engines hinny rabitq-f16`, and `budget.py movies`. Dataset manifests contain SHA-256 hashes of every prepared array, including ground truth. Rebuilding the SVD with different linear algebra libraries can produce different coordinates.

## Data and exact answers

- **MovieLens-20M.** Use every observed rating in the stable release. Build the sparse user × movie matrix with original rating values and zero for unseen pairs. Fit a rank-128 randomized SVD with 16 oversampling dimensions, three power iterations and intermediate QR factorizations. Use balanced factors U√Σ for users and V√Σ for movies, so dot products approximate the rating matrix. Include all 26,744 rated movies, and sample 200 distinct users as queries. Those users participate in the fit. They are distinct from every indexed entity. This is a retrieval workload, with no held-out ratings or exclusion of already-rated items. Different allocations of singular values between factors preserve rankings but change item norms, so the factor convention matters. The runner verifies the source ZIP against the SHA-256 in TensorFlow Datasets. [GroupLens](https://grouplens.org/datasets/movielens/20m/) · [Checksum manifest](https://github.com/tensorflow/datasets/blob/master/tensorflow_datasets/url_checksums/movielens.txt)
- **GloVe-200.** Sample 100,200 distinct rows uniformly without replacement from the original 400,000-word Wikipedia 2014 + Gigaword 5 GloVe embeddings. Index the first 100,000 sampled words and query with the other 200. Preserve the supplied 200-dimensional values and their lengths. This workload covers the vocabulary, including rare words. [Stanford GloVe](https://nlp.stanford.edu/projects/glove/) · [Gensim distribution](https://github.com/piskvorky/gensim-data/releases/tag/glove-wiki-gigaword-200)
- **Controlled.** The Rust exporter imports the same generator as the native `vector_bench` example used by `DESIGN.md`. Generate 200,200 rows of dimension 256 and keep the last 200 as queries, leaving exactly 200,000 documents. Each row draws one of 1,000 topic centers and adds 0.8 times independent noise. The base vectors retain their original lengths. At spread S, the multiplier is `S^(u − ½)`, with u uniform on the generator’s discrete grid. Share one multiplier per topic or draw one per vector. Queries follow the same rule. Paired conditions share the underlying coordinates, topic IDs, and random draws. The stated 10× and 100× refer to the multiplier range. Measured extrema also include natural length variation.
- **Norm statistics.** Compute every row’s L2 norm in float64. Report population variance within groups as the average squared deviation from the group mean, and across groups as the size-weighted variance of group means. Their sum equals total population variance. For the two real datasets, fit seeded spherical k-means to **database directions only** with `round(√N)` clusters, then assign documents and queries to their nearest direction. Normalization here only defines the diagnostic groups. The controlled datasets use the generator’s known topics. The JSON includes unrounded statistics, occupied group counts and total variance for each population.
- **Ground truth.** Enumerate all document/query products in float64 using the original float32 inputs, sort by descending score, break exact ties by ascending row ID, and retain the top 100. Each result reports the fraction of the first k exact IDs found in the k-result API call. The manifests count boundary ties for each k. FAISS FlatIP independently searches the entire database in FP32. The older native example computes its reference ranking over Hinny’s stored FP16 vectors and calls the lower-level nearest-neighbor API. Its absolute timings and recalls therefore use a different protocol.

## Engines and measurements

| Engine | Configuration |
|---|---|
| Hinny | Release-built PyO3 wheel from this checkout. One dot-product field, integer keys, no stored text. Insert the whole corpus in one atomic batch, optimize and sync. A preliminary 4,096-row batching protocol yielded different cluster counts across rebuilds because background flush boundaries could vary. The final protocol verifies identical segment SHA-256 across two independent builds of every dataset. Only the first build is timed. Every measured namespace has one on-disk segment and one vector generation, so a vector-only search uses the single-segment serial path. The calibrated default is `nprobe=0`. Explicit probes include powers of two, intermediate settings to resolve high-recall tradeoffs, and all clusters. |
| FAISS RaBitQ FP16 / FP32 | Direct `IndexIVFRaBitQFastScan` constructor with `IndexFlatIP` coarse quantizer, native inner product, eight query bits, and 32-row scan blocks. The FP16 reranker is `IndexScalarQuantizer(QT_fp16, METRIC_INNER_PRODUCT)` inside `IndexRefine`. FP32 uses `IndexRefineFlat`. These two direct-constructor sweeps follow the existing engine benchmark. |
| FAISS RaBitQ FP16, rotated | Use the square orthogonal rotation at the ordinary list count, FP16 refinement, and the same refinement-factor grid as the matched-byte index. This provides a rotation-enabled option under the same byte ceiling. |
| FAISS RaBitQ FP16, matched bytes | Wrap the FastScan candidate index in FAISS’s recommended orthogonal random rotation (seed 1234), and refine on original-coordinate FP16 vectors. Change the number of real IVF lists until the **entire serialized index**, rotation included, falls within 0.5% below Hinny’s total byte count. Choose list counts using size alone. Try refinement factors 1, 4, 16, and also 64 for k=10. Candidate counts are k times the factor. If either k misses 0.99 recall on the initial rotated-index grid, double the refinement factor at the best observed probe count, twice that count (capped at all lists), and all lists until reaching 0.99 or exhaustive refinement. Each budget JSON records all trial sizes and elapsed tuning time. [FAISS RaBitQ guidance](https://github.com/facebookresearch/faiss/wiki/Guidelines-to-choose-an-index) |
| FAISS PQ FP32 | `IndexIVFPQFastScan`, four bits per subquantizer and D/4 subquantizers, followed by `IndexRefineFlat`. This gives one code bit per input dimension. |
| FAISS IVFFlat / HNSWFlat / FlatIP | FP32 vectors. IVFFlat sweeps nprobe. HNSW uses M=16, efConstruction=80, efSearch ∈ {16,64,256,1024}. FlatIP searches every vector. |
| USearch | Inner product, FP16 vectors, connectivity 16, expansion_add 80, expansion_search ∈ {16,64,256,1024}, one build and search thread. |
| ScaNN | Dot product, square-root leaf count, two dimensions per AH block and exact reordering. Sweep 1, 4, 16, 64 and all leaves, with shortlists of k, 4k, 16k and 64k. |

All IVF variants score inner products directly. FAISS’s native IP RaBitQ includes its centroid contribution for the translated residual x − c. The primary comparison retains that correction. No MIPS-to-L2 augmentation was applied. Ordinary IVF builds use `round(sqrt(N))` lists, a seeded sample of at most 32,768 training documents, and refinement factors 4 and 16 where applicable. The larger matched-budget index trains on up to `max(32768, 39*nlist)` documents, capped by the corpus size. MovieLens and GloVe exhaust their training sets below FAISS’s suggested 39 points per centroid at the matched size. The JSON records actual training counts. The rotated coordinates, training sample and list count differ from the direct constructors. The under-ceiling comparison selects among the measured list counts and refinement settings. Other feasible list counts could give different throughput. The curves measure complete engines and cannot isolate the causal contribution of the direction/magnitude decomposition. [FAISS 1.16.0 residual encoding and native IP centroid term](https://github.com/facebookresearch/faiss/blob/v1.16.0/faiss/IndexIVFRaBitQFastScan.cpp#L380-L401)

For every setting and each requested k, first warm and score all 200 queries, then time two passes in the same order, one query per call. QPS is the reciprocal of mean per-call wall time. Percentiles use NumPy’s linear quantiles over 400 timings. The raw arrays are in nanoseconds. The timer includes the Python wrapper, allocation and release of returned hits, and Hinny key extraction. Binding and output materialization costs matter at microsecond latencies and at k=100. Repetition warms pages and revisits the same queries. The 200 distinct queries limit the precision of recall and tail estimates.

Each FAISS search and build uses one OpenMP thread. BLAS/Accelerate and global Rayon thread limits are one. Hinny’s flush and merge pools each take half the 18 available cores (nine workers per pool). The single-segment bulk build uses the flush pool and includes ingestion and durability. The build-time column therefore compares each measured build configuration; only query CPU parallelism is held equal across all engines. FAISS and USearch build times include training, insertion and writing the index. Budget calibration time is reported separately from the selected index build. Some size-calibration trials and verification ran while an external graph index was building on this shared machine. MB use 10⁶ bytes. Sizes sum serialized files, including all vectors used for refinement, metadata and Hinny’s small WAL/manifest. They exclude process RSS, the external input arrays, scratch training allocations and filesystem allocation rounding. HNSW insertion order follows database row order.

## Reference machine

Apple M1 Max with 2 Icestorm and 8 Firestorm cores, 31 GiB RAM, Arch Linux ARM, kernel 7.2.11-14-1-ARCH aarch64. Rust 1.100.1, CPython 3.12.16, FAISS 1.16.0 and USearch 2.26.6. Hinny 0.4.0 was built from b58c15dc860c63754d49c5bb49900f1a8e7028d9. ScaNN 1.4.2 ran on CPython 3.9.25 with NumPy 2.0.2. Its Python 3.12 import failed with the following error.

```text
ImportError: Python version mismatch: module was compiled for Python 3.9, but the interpreter version is incompatible: 3.12.16 (main, Nov 11 2026, 00:17:04) [Clang 23.1.3 ].
```

| Phase | Starting one-minute load | Ending one-minute load |
|---|---:|---:|
| Rust ablation | 1.44 | 3.81 |
| Default engine sweep | 1.43 | 1.53 |
| Byte calibration | 1.30 | 1.42 |
| Matched-byte RaBitQ | 1.40 | 1.41 |
| ScaNN | 1.34 | 1.56 |

Each phase started after a host-wide process check. These observations sample the phase boundaries. The raw engine files also record load at the boundaries of their query sweeps.
