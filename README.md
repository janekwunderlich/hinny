<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/hinny-mark-dark.svg">
    <img src="brand/hinny-mark-light.svg" alt="Hinny" width="88">
  </picture>
</p>

<h1 align="center">Hinny</h1>

<p align="center">
  <a href="https://hinny.dev">Website</a> ·
  <a href="https://hinny.dev/docs">Docs</a> ·
  <a href="https://hinny.dev/benchmarks">Benchmarks</a> ·
  <a href="DESIGN.md">Design</a>
</p>

> **Status:** Development branch following `0.4.0`. To upgrade from 0.4.0 or earlier, reindex into a fresh directory. Index layouts, pruning bounds, and public APIs are actively evolving alongside ongoing retrieval experiments.

**Hinny** is an open-source, embedded hybrid search engine and retrieval research testbed written in Rust. It has interfaces for Rust, Python, Node.js, C, and HTTP.

Hinny stores its index in memory-mapped local files. Writes are searchable as soon as they return, and a single query can combine BM25, dense vectors, learned sparse terms, and a typed filter.

## Quick start

```bash
pip install hinny
```

Try a filtered hybrid query with two documents and three-dimensional vectors.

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

---

## Research Focus

Modern retrieval systems combine lexical, dense, and sparse signals, yet core questions in approximate nearest neighbor (ANN) and maximum inner product search (MIPS) remain sensitive to data geometry—particularly when item norms vary widely.

Hinny is designed both as an embeddable engine and as a controlled environment for studying **inverted-index MIPS**:

* **Orthogonal Residual Quantization:** Decomposing vectors about each list centroid $c$ as $x = \lambda_x c + r_x$ ($r_x \perp c$), storing the signed axial coefficient $\lambda_x$ in FP32 and encoding the orthogonal residual $r_x$ with 1-bit RaBitQ sign codes.
* **Block-Level Axial Ordering & Pruning:** Ordering items by $\lambda_x$ lets the scan skip blocks of 32 codes using per-block bounds. Adaptive summaries of up to four residual axes tighten the list-level bound.
* **Norm-Weighted List Allocation:** Testing when weighting directional clustering by squared norm ($w_i = \|x_i\|^2$) reduces scan work versus equal-weight clustering, and how the joint structure of norm and direction affects list allocation.
* **Support-Function Routing & Geometric Bounds:** Comparing norm-scaled angular routing with an estimate of the highest inner product in each list. Separate upper bounds on the axial and residual contributions allow deterministic list pruning.

---

## MIPS Ablation

Hinny includes a controlled ablation harness for studying inverted-index MIPS under varying norm distributions. On 200,000 synthetic 256-dimensional vectors (632 lists, 16 Lloyd iterations, Recall@10 $\ge 0.997$), how length multipliers are distributed across directions reverses the effect of squared-norm weighting:

| Length Assignment ($100\times$ spread) | Router | Equal Weights (Codes Scanned) | Norm$^2$ Weights (Codes Scanned) |
| :--- | :--- | :---: | :---: |
| **Per-topic scaling** | Original | 13.57% | **5.89%** |
| **Per-vector scaling** | Original | **0.22%** | 1.79% |
| **Per-topic scaling** | Score-based | 11.58% | **10.36%** |
| **Per-vector scaling** | Score-based | **0.22%** | 1.53% |

Archived benchmark tables and raw JSON outputs live in [the results table](benchmarks/mips_ablation/list_bounds/results.md) and [the raw JSON](benchmarks/mips_ablation/list_bounds/results.json) (reference revision `fa5fcd1b44a2`).

To reproduce the list-bounds and norm-weighting ablation:

```bash
ONLY=bounds cargo run --release -p hinny --example mips_ablation \
  -- /tmp/hinny-bounds-results
```
