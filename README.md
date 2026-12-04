<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/hinny-mark-dark.svg">
    <img src="brand/hinny-mark-light.svg" alt="Hinny" width="88">
  </picture>
</p>

<h1 align="center">Hinny</h1>

<p align="center">
  <strong>An embedded hybrid search engine and MIPS research testbed written in Rust.</strong>
</p>

<p align="center">
  <a href="https://hinny.dev">Website</a> ·
  <a href="https://hinny.dev/docs">Docs</a> ·
  <a href="https://hinny.dev/benchmarks">Benchmarks</a> ·
  <a href="DESIGN.md">Design</a>
</p>

---

Hinny runs inside your process on memory-mapped local files—no server to deploy, no network hop between your application and your index. In a single pass, it fuses full-text search (BM25), 1-bit quantized dense vectors (RaBitQ), learned sparse terms, and typed attribute filters. Every write is searchable the moment the call returns.

It is built for two overlapping worlds: **local-first software** (AI agents, RAG pipelines, desktop and CLI tools) where search belongs in-process, and **retrieval research**, where you need a fast, inspectable engine to test inverted-index maximum inner product search (MIPS) under realistic data geometry.

> **Note:** The development branch following `0.4.0` uses a new database format. To upgrade from `0.4.0` or earlier, reindex from source data into a fresh directory. Prebuilt releases are on [GitHub](https://github.com/janekwunderlich/hinny/releases).

## Quick start

```bash
pip install hinny
```

A filtered hybrid query in ten lines of Python:

```python
import hinny
from hinny import attr

db = hinny.Database("hinny-demo")
docs = db.namespace("leases", text="body", ints=["year"], vector=3)

docs.upsert(1, text="Apartment lease renewal", attrs={"year": 2025}, vector=[1, 0, 0])
docs.upsert(2, text="Apartment lease archive", attrs={"year": 2023}, vector=[0.9, 0.1, 0])

hits = docs.query(
    text="apartment lease",
    vector=[1, 0, 0],
    filter=attr("year") >= 2025,
)
print([hit.key for hit in hits])  # [1]
```

<details>
<summary>Rust, Node.js, and C examples</summary>

**Rust** (`cargo run --release -p hinny --example quickstart`)

```rust
use hinny::{Database, Document, Schema, attr};

let db = Database::open("data")?;
let docs = db.namespace("docs", Schema::new()
    .text("title", 2.0).text("body", 1.0)
    .int("year").string("kind")
    .vector(384))?;

docs.upsert(Document::new(1)
    .text("title", "Lease agreement").text("body", "The apartment on Elm Street")
    .int("year", 2025).string("kind", "pdf")
    .vector(embedding))?;
docs.sync()?;

let hits = docs.query()
    .text("apartment lease")
    .vector(query_embedding)
    .filter(attr("year").gte(2025) & attr("kind").eq("pdf"))
    .limit(10)
    .run()?;
```

**Node.js** ([`bindings/node`](bindings/node))

```js
const { Database, attr } = require('hinny')

const docs = new Database('data').namespace('docs', {
  text: { title: 2, body: 1 }, ints: ['year'], strings: ['kind'], vector: 384,
})
docs.upsert({
  key: 1,
  text: { title: 'Lease agreement', body: 'The apartment on Elm Street' },
  attrs: { year: 2025, kind: 'pdf' },
  vector: embedding,
})
const hits = docs.query({
  text: 'apartment lease',
  vector: queryEmbedding,
  filter: attr('year').gte(2025).and(attr('kind').eq('pdf')),
  limit: 10,
})
```

**C** ([`crates/hinny-c`](crates/hinny-c) — single header `hinny.h`, JSON in/out + `float*` vectors)

```c
hinny_db *db = hinny_open("data", &err);
hinny_namespace *docs = hinny_namespace_open(db, "docs",
    "{\"text\": [{\"name\": \"body\"}], \"ints\": [\"year\"], \"vector\": 384}", &err);
hinny_upsert(docs, "{\"key\": 1, \"text\": {\"body\": \"The apartment on Elm Street\"}, "
                   "\"ints\": {\"year\": 2025}}", embedding, 384, &err);
char *hits = hinny_query(docs, "{\"text\": \"apartment lease\", "
                   "\"filter\": {\"range\": [\"year\", 2025, null]}}", query, 384, &err);
```

</details>

## Architecture & Engine Design

Hinny stores data in immutable, memory-mapped segments backed by a checksummed WAL and lock-free MVCC reads. Rather than bolting a vector library onto a text engine, all modalities share one document ID space, one filter evaluator, and one fusion pass:

* **Full-text (BM25):** SIMD block-max MaxScore, Snowball stemming across 18 languages (English and German stopwords dropped by default), search-as-you-type (`typing`), and highlighted snippets.
* **Dense vectors:** Inverted lists with 1-bit RaBitQ quantization, FastScan SIMD, and self-calibrated probe budgets (~0.997 recall@10 while reranking <0.5% of candidates in FP16). Supports cosine, Euclidean, and dot-product metrics.
* **Learned sparse:** SPLADE and inference-free sparse term weights scored by dot product on shared posting lists.
* **In-search filters & fusion:** Equality, ranges, sets, prefix, contains, `glob`/`iglob`, tag membership (`has`, `has_any`, `has_all`), and columnar `count()`/`count_by()`. Signals fuse via 50/50 min-max scaling (default) or RRF.
* **Transactions & forks:** Atomic batches, conditional writes (`upsert_if`, `patch_if`, `delete_if`), `patch_where`/`delete_where`, point-in-time `snapshot()`, and millisecond copy-on-write `fork()` via hard links—ideal for agent sandboxes and safe migrations.

## Research Focus: Inverted-Index MIPS

When item norms vary widely, standard approximate nearest neighbor heuristics break down. Hinny is instrumented to study how geometry, quantization, and routing interact in inverted-index MIPS:

* **Orthogonal residual quantization:** Each vector is decomposed about its list centroid $c$ as $x = \lambda_x c + r_x$ ($r_x \perp c$). The signed axial coefficient $\lambda_x$ is kept in FP32, while the orthogonal residual $r_x$ is encoded with 1-bit RaBitQ sign codes.
* **Axial block ordering & skipping:** Sorting list entries by $\lambda_x$ allows the scanner to skip 32-code blocks using per-block bounds, tightened at the list level by adaptive summaries of up to four residual axes.
* **Norm-weighted list allocation:** Controlled comparisons between equal-weight directional clustering and squared-norm weighting ($w_i = \|x_i\|^2$) across different norm-direction correlations.
* **Support-function routing & geometric bounds:** Comparing norm-scaled angular routing against direct estimates of each list's maximum attainable inner product, paired with separate conservative bounds on axial and residual terms for deterministic pruning.

### MIPS Ablation

On 200,000 synthetic 256-d vectors (632 lists, 16 Lloyd iterations, Recall@10 $\ge 0.997$), how length multipliers are distributed across directions reverses the effect of squared-norm weighting:

| Length Assignment ($100\times$ spread) | Router | Equal Weights (Codes Scanned) | Norm$^2$ Weights (Codes Scanned) |
| :--- | :--- | :---: | :---: |
| **Per-topic scaling** | Original | 13.57% | **5.89%** |
| **Per-vector scaling** | Original | **0.22%** | 1.79% |
| **Per-topic scaling** | Score-based | 11.58% | **10.36%** |
| **Per-vector scaling** | Score-based | **0.22%** | 1.53% |

Archived tables and raw JSON live in [`results.md`](benchmarks/mips_ablation/list_bounds/results.md) and [`results.json`](benchmarks/mips_ablation/list_bounds/results.json) (reference revision `fa5fcd1b44a2`). To reproduce:

```bash
ONLY=bounds cargo run --release -p hinny --example mips_ablation \
  -- /tmp/hinny-bounds-results
```

## Benchmarks

*Apple M5 Pro, single-threaded, warm cache. Full methodology and charts at [hinny.dev/benchmarks](https://hinny.dev/benchmarks) and [`benchmarks/beir`](benchmarks/beir).*

| Benchmark | Dataset | Hinny | Comparison |
| :--- | :--- | :--- | :--- |
| **Hybrid latency** | BEIR FiQA (57,638 docs) | **0.29 ms** p50 | 11–21$\times$ faster than LanceDB across all 5 BEIR datasets |
| **Hybrid quality** | 5 BEIR datasets (English) | **#1 on all 5** | Tested vs. LanceDB, SQLite FTS5 + sqlite-vec, Chroma, Qdrant local |
| **Vector latency** | 1M $\times$ 256-d (synthetic) | **0.13 ms** p50 | **0.997** recall@10 (0.04% reranked at half precision) |
| **Full-text p99** | ~1.1M passages | **7.8 ms** | Tantivy: 34.5 ms p99 (identical BM25 scores) |
| **Private mailbox**\* | 23,000 emails, 119 queries | **48.7%** R@1 | BM25 alone: 35.3%; RRF: 38.7% |

*\*Private dataset; not externally reproducible.*

<details>
<summary>Detailed benchmark tables (BEIR, vector recall, full-text, file names)</summary>

### BEIR (EmbeddingGemma 2, 256-d, protocol `beir-v2` from Python)

| Hybrid (nDCG@10, p50) | SciFact | NFCorpus | ArguAna | SciDocs | FiQA |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Hinny, sparse + vectors** | **0.824**, 0.12 ms | 0.373, **0.10 ms** | **0.611**, 0.28 ms | 0.186, **0.20 ms** | **0.370**, 0.35 ms |
| **Hinny, English + sparse + vectors** | **0.824**, 0.12 ms | **0.381**, **0.10 ms** | 0.606, 0.46 ms | **0.188**, 0.23 ms | 0.365, 0.39 ms |
| Hinny, English + vectors | 0.817, **0.11 ms** | 0.377, **0.10 ms** | 0.603, **0.24 ms** | 0.183, **0.20 ms** | 0.336, **0.29 ms** |
| Hinny, plain text + vectors | 0.815, **0.11 ms** | 0.364, **0.10 ms** | 0.595, 0.42 ms | 0.182, **0.20 ms** | 0.337, 0.39 ms |
| LanceDB | 0.807, 1.9 ms | 0.369, 1.6 ms | 0.579, 2.7 ms | 0.177, 3.7 ms | 0.319, 6.2 ms |
| SQLite (FTS5 + sqlite-vec) | 0.768, 5.3 ms | 0.364, 1.1 ms | 0.573, 248 ms | 0.173, 22 ms | 0.322, 57 ms |

| Vector (nDCG@10, p50) | SciFact | NFCorpus | ArguAna | SciDocs | FiQA |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Hinny** (approximate) | **0.833**, **0.03 ms** | **0.352**, **0.05 ms** | **0.574**, **0.03 ms** | **0.167**, **0.08 ms** | 0.290, **0.12 ms** |
| Chroma (HNSW) | **0.833**, 0.31 ms | 0.348, 0.31 ms | **0.574**, 0.39 ms | **0.167**, 0.42 ms | 0.286, 0.58 ms |
| Exact (LanceDB, sqlite-vec, Qdrant local) | **0.833**, 0.9–1.4 ms | 0.351–**0.352**, 0.6–1.1 ms | 0.572–**0.574**, 1.5–2.1 ms | **0.167**, 3.3–6.2 ms | **0.292**, 5.5–14 ms |

### Vector recall (calibrated default vs. exact scan)

| Collection | Default | Exact | Reranked | Index |
| :--- | :--- | :--- | ---: | :--- |
| FiQA (57,638 docs, 648 queries) | **0.992**, p50 0.10 ms, p99 0.22 ms | 0.78 ms | 0.39% | 34 MB |
| Private mailbox (23,037 emails) | **0.998**, p50 0.04 ms, p99 0.07 ms | 0.31 ms | 0.34% | 14 MB |
| 1M $\times$ 256-d (synthetic clustered) | **0.997**, p50 0.13 ms, p99 0.25 ms | 13 ms | 0.04% | 596 MB (512 MB f16) |

### Full text (~1.1M passages, identical BM25 scores)

| Metric | Hinny | Tantivy 0.27 | SQLite FTS5 |
| :--- | :--- | :--- | :--- |
| Agent question, OR, top 200 (p99) | **7.8 ms** | 34.5 ms | 683 ms |
| Agent question, filler dropped (p99) | **1.4 ms** | 3.1 ms | 127 ms |
| 1–3 words, AND (p99) | **0.33 ms** | 0.55 ms | 18–20 ms |
| Prefix, 32 completions (p99) | **1.9 ms** | 6.8 ms | 68 ms |
| Index size / Build time | 175 MB / **2.3 s** | 175 MB / 7.1 s | 2.58 GB / 59 s |

### File names (macOS, 9.2M paths)

| Metric | Hinny (`hinny-names`) | SQLite |
| :--- | :--- | :--- |
| Search-as-you-type | **0.08 ms** p50, ~2 ms p99 | FTS5 trigram 0.5–320 ms; `LIKE` 0.4–1.9 s |
| Single letter | **0.003–0.006 ms** | 250–320 ms |
| Freshness / Index size | **~50 ms** / 722 MB | — / 1.49 GB |

</details>

## Install

| Interface | Install | Docs |
| :--- | :--- | :--- |
| **Rust** | `cargo add hinny` | [`crates/hinny`](crates/hinny) |
| **Python** (3.11+) | `pip install hinny` (macOS & Linux wheels, zero-copy NumPy, releases GIL) | [`bindings/python`](bindings/python) |
| **Node.js** (18+) | `npm install hinny` (macOS & Linux N-API addons, TypeScript types) | [`bindings/node`](bindings/node) |
| **C** | `cargo build --profile c -p hinny-c` (`hinny.h` for Swift/Kotlin/C FFI) | [`crates/hinny-c`](crates/hinny-c) |
| **HTTP** | `cargo install hinny-server` (optional server + [`hinny-replica`](crates/hinny-replica)) | [`crates/hinny-server`](crates/hinny-server) |

Also includes [`hinny-names`](crates/hinny-names) (a macOS file-name index). To build from source (**Rust 1.89+**):

```bash
git clone https://github.com/janekwunderlich/hinny.git
cd hinny
cargo build --release
```

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. See [DESIGN.md](DESIGN.md) for architecture details and durability guarantees.