# Changelog

All notable changes to Hinny are documented in this file.

## Unreleased

### Breaking changes
- The engine uses new on-disk identifiers. Reindex data written by Hinny 0.4.0 or earlier into a new directory before upgrading, and rebuild read replicas from the new primary. Regenerate the macOS file-name index as well.

### Changed
- **Vectors are coded in a multiple of 64 dimensions, not a power of two:** 384, 768 and 1,536 dimensions take 48, 96 and 192 bytes of code a vector instead of 64, 128 and 256. Recall at the same number of lists probed is the same; a narrower code says a little less, so searches read 15–45% more rows at full precision, and are faster all the same (`examples/rotation_bench.rs`). Dimensions whose next multiple of 64 is a power of two (200, 256, 512, 1,024) are coded as before, to the bit. Segments of the new widths are **version 11**, which earlier builds refuse by number. A namespace whose centroids were trained before keeps their width, and the segment version, until it has outgrown them.
- **A query's tables for a list** are made in about a third of the time on ARM (256 dimensions: 229 → 81 ns; 1,024: 883 → 285, M5 Pro). Half of that is a sum and a least kept in 16 lanes, which every processor gains from.
- **x86-64:** bounds are worked out eight at a time with AVX2 and sixteen with AVX-512 (F and BW), instead of four with SSE2 behind an AVX2 scan, and blocks are scored with AVX-512 where there is any. The AVX-512 kernels have been run under an interpreter only, not timed on a processor.
- **Up to 65,536 lists**, where 4,096 was the most. Past 2,048, queries find the centroids to probe through 1-bit codes of them (`router`), made in memory by the first search; probe budgets are calibrated through the same order.
- `vector::Generation` and `vector::Built` have their width (`padded`), and `vector::builds_into` takes dimensions instead of it.
- **Dot-product search:** lists are bounded by the least and greatest `λ` in them, codes by the product's own bound instead of a distance's, and within a list vectors go by `λ` so that blocks of 32 codes that can't hold a result are passed over. Segments keep 12 more bytes a list and a block, after everything earlier builds read and flagged in reserved header bytes: the segment version is unchanged and either build reads the other's. Filtered searches whose matches have neighbouring document numbers lose the advantage they had over scattered ones: up to 54% slower at p50, measured at 5% passing (`benchmarks/mips_ablation`).

- **Dot-product search order and early stopping:** lists go by the most `λ⟨q, c⟩` in them and a little of their longest rest, not by direction × longest vector: 20% and 16% fewer codes where topics differ in length by 10× and 100× (200,000 × 256), one or two more probes where one list answers a query, 7% more probes on a heavy-tailed distribution. Lists are bounded by the one product they are ordered by, and a search ends when no list left can hold a result, finding what it found before. Segments written before keep the order their budgets were measured in.
- **Dot-product segments** keep up to four directions a list that its vectors' rests lie along (0.5 to 2.6 bytes a vector measured, 4 at most), flagged and placed as the spans are: the segment version is unchanged and either build reads the other's.

### Added
- `examples/lut_ablation.rs`: what making a query's tables for every list costs, and what making them once would. `examples/rotation_bench.rs` and `examples/router_bench.rs`: the widths and the centroid codes, before and after in one process.
- `Namespace::calibrate_with_queries`, `calibrate_named_with_queries` and `View::calibrate_with_queries`: the `nprobe` that finds a share of the `k` nearest for queries the caller gives, for where they are unlike the vectors searched. What segments calibrate by themselves is unchanged.
- `vector::build_by` with `mips_bounds::Clustering`: directions clustered by their vectors' squared lengths, or in more rounds. Not the default: 3.5 and 8 times as many codes on two distributions, under half as many on one (`benchmarks/mips_ablation`).
- `examples/mips_ablation.rs`: each part of dot-product search against lifted, distance-residual and translated-residual codes in one search loop.
- `examples/lsm_aging.rs`: copy-only merges and 4× generation retraining benchmark under growth and drift.

### Fixed
- A dot-product list could be skipped by a bound that rounding had made too low (the query's part across the centroid came out up to 2.4e-4 of its length too short) when the query was nearly along its centroid.

## [0.4.0] - 2026-11-29

### Added
- **Named multi-vector documents (Schema v6, Manifest Format 9, Segment v10, WAL header 9 / tag 2):**
  - Multiple vector fields per document with independent dimensions and metrics (`Cosine`, `Euclidean`, `Dot`), keeping the unnamed vector as the default `""` field (`Schema::vector_named`, `Schema::vector_named_with`, `Document::vector_named`, `Patch::vector_named`, `Patch::remove` for named vectors).
  - Parallel N-way retrieval and fusion (`Query::vector_named`, `Query::vector_weight`, `fuse_many`), `Hit::vector_scores`, `FusionStats::vectors`, `StoredDocument::vectors`, and per-field `Stats::vector_fields`.
  - Extensible Segment v10 directory (`EXTS` + required `VECS` extension) with independent per-field centroid generations. Namespaces with no vector field or only the legacy unnamed default vector remain byte-for-byte compatible with 0.3.0 formats (Format 7/8, Segment v8/v9, Schema v2–5, WAL tag 1). A single named vector field already requires Schema v6.
  - Full support across `hinny-json`, `hinny-c`, `hinny-server`, `hinny-replica`, Python (`vectors=`, `vector_weights=`, `Hit.vector_scores`), and Node.js (`vectors`, `vectorWeights`, `Hit.vectorScores`).
- **Pagination, full document fetch, and vector removal:**
  - `Query::offset(n)` across Rust, JSON, C, HTTP (`/query`, `/explain`), Python, and Node.js (skipping hits before blob hydration when `order_by` is unset).
  - `StoredDocument` and `Namespace::document(key)` / `Snapshot::document(key)` returning attributes, stored text, version, and default + named vectors (exposed as `hinny_document` in C, `GET /v1/namespaces/{ns}/documents/{key}?full=true` in HTTP, and `document()` in Python/Node.js).
  - `Patch::clear_vector()` across Rust, JSON (`"clear_vector": true`), C, HTTP, Python (`clear_vector=True`), and Node.js (`clearVector: true`).
- **HTTP server operations (`hinny-server`):**
  - Idle and LRU namespace eviction (`--idle-timeout`, `--max-open-namespaces`, `Server::set_idle_timeout`, `Server::set_max_open_namespaces`, `Server::evict_idle`, `Server::open_namespaces`).
  - CORS support (`--cors-origin`, `Options.cors_origin`) with preflight `OPTIONS` `204` before auth.
  - Prometheus metrics endpoint (`GET /metrics`, guarded by `--token` when configured) reporting request counters/durations, eviction counts, open namespaces, and open-namespace storage gauges without opening closed namespaces.
  - New HTTP routes: `POST /v1/namespaces/{ns}/explain`, `POST /v1/namespaces/{ns}/verify`, and `GET /v1/namespaces/{ns}/versions` (supported on both primary and read replicas).
- **Binding & interface parity:**
  - Exported `hinny::key(&str) -> u64` in Rust and unified across C, Python, and Node.js.
  - Read-only handles (`open_read_only` / `openReadOnly`, `refresh`, `read_only` / `readOnly`), cross-database forks (`fork_into` / `forkInto`), and per-field text analyzers in Python and Node.js.
  - `hinny-c` additions: `hinny_namespace_open_read_only`, `hinny_namespace_refresh`, `hinny_namespace_schema`, `hinny_explain`, `hinny_versions`, `hinny_set_limits`, plus `[profile.c]` (`panic = "unwind"`) so panics never unwind across FFI.
  - `hinny-json` additions: `"stopwords": false` with lossless `schema_json` round-tripping, `ne`/`gt`/`gte`/`lt`/`lte`/`has_all` filters, string-encoded 64-bit `version`, and complete `stats` parity.

### Fixed
- **Schema evolution & multi-field merges:** field-by-field analyzer validation now allows newly appended or empty plain fields to adopt a language or sparse analyzer without altering populated fields, and `segment::merge` handles segments with differing field counts without panicking.
- **Query execution:** `order_by` now applies on sparse-only queries; snippets weight and highlight `typing` prefix completions (skipping sparse fields); query deadlines and cancellation tokens are checked across filter-only, `order_by`, exact filtered vector, and in-memory scans; text/vector tie ordering is deterministic before `offset`/`limit`.
- **Validation, WAL, and forks:** upfront patch validation runs even on 0 matching documents; non-finite vector errors are reported separately from dimension mismatches and no longer corrupt `dims`; WAL `decode` and `BATCH` replay are strictly bounds-checked; `fork_into` uses unique staging directories and maps `DirectoryNotEmpty` to `AlreadyExists`.
- **Python schema & typing:** `Namespace.schema` separates `"sparse"` from `"text"` and includes `"store_text"`; fixed `_hinny.pyi` type annotations for `list[str]` tags.

## [0.3.0] - 2026-11-25

- First alpha release of Hinny: embedded hybrid search engine (BM25 + 1-bit RaBitQ dense vectors + learned sparse terms + typed attribute filters), checksummed WAL and segments, copy-on-write namespace forks, Python/Node.js/C bindings, and optional `hinny-server` with read replicas.
