# What each part of dot-product search is worth

`cargo run --release -p hinny --example mips_ablation -- benchmarks/mips_ablation` writes
`results.md` (tables) and `results.json` (every number). What is compared, and how, is the comment at
the top of `crates/hinny/examples/mips_ablation.rs`. Without a directory it only prints.

Measured on the Apple M1 Max, Arch Linux ARM, at b58c15d. The one-minute load was 1.44 before the run and 3.81 afterwards. All 23 vector tests passed.

At the fewest probes reaching Recall@10 ≥ 0.997, the upgraded orthogonal variant measured the following.

| Lengths | Probes | Recall@10 | p50 ms | p99 ms | Codes scanned | Reranked |
|---|---:|---:|---:|---:|---:|---:|
| as generated | 1 | 0.9977 | 0.0326 | 0.0807 | 0.23% | 0.061% |
| 10× by vector | 1 | 0.9988 | 0.0269 | 0.0652 | 0.22% | 0.011% |
| 100× by vector | 1 | 1.0000 | 0.0268 | 0.0549 | 0.22% | 0.008% |
| 10× by topic | 164 | 0.9970 | 0.4843 | 0.8105 | 29.83% | 1.338% |
| 100× by topic | 92 | 0.9973 | 0.2884 | 0.4260 | 13.93% | 1.137% |

[Full matched-recall and fixed-probe comparisons, filter measurements and paired 4-bit query results](results.md)

## List bounds, the order of lists, clustering and calibration

`list_bounds/results.md` and `results.json`: the whole run on the Apple M5 Pro, macOS, 2026-12-02, of
the harness with its "Bounds, orders and clusterings" tables (`ONLY=bounds` prints those alone).
200,000 × 256, 1,000 queries, 632 lists, recall@10 ≥ 0.997 unless said. **The machine was busy** (load
10 to 21, with other benchmarks and builds): arms that do the same work differ by up to 17% in p50, so
take counts as results and times under that as none.

A sixth distribution is new: 200,000 items of lengths 1e-4 to 30, queries ("users") of another
population. It is synthetic, with the shape of matrix factorization's output. It is not MovieLens, and
no real data was measured here.

**Before and after**, at matched recall (before: variant 4, after: the library):

| Lengths | Probes | Lists skipped + scanned | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| as generated | 1 → 3 | 0 + 1.0 → 0 + 3.0 | 0.23% → 0.71% | 0.061% → 0.062% | 0.0252 → 0.0286 | 0.0616 → 0.0653 | 61.34 → 61.88 |
| 10× by vector | 1 → 2 | 0 + 1.0 → 0 + 2.0 | 0.22% → 0.31% | 0.011% → 0.011% | 0.0220 → 0.0224 | 0.0523 → 0.0489 | 61.28 → 62.39 |
| 100× by vector | 1 → 1 | 0 + 1.0 → 0 + 1.0 | 0.22% → 0.22% | 0.008% → 0.008% | 0.0317 → 0.0292 | 0.0660 → 0.0622 | 61.33 → 62.90 |
| 10× by topic | 164 → 139 | 6.0 + 158.0 → 8.2 + 130.4 | 29.83% → 23.97% | 1.338% → 0.855% | 0.4124 → 0.2563 | 0.7092 → 0.5196 | 61.25 → 61.78 |
| 100× by topic | 92 → 82 | 1.6 + 90.4 → 2.5 + 79.2 | 13.93% → 11.68% | 1.137% → 0.809% | 0.3037 → 0.2048 | 0.4555 → 0.3343 | 61.29 → 61.76 |
| heavy-tailed | 135 → 144 | 0 + 135.0 → 0.1 + 143.9 | 2.38% → 2.53% | 0.030% → 0.030% | 0.0815 → 0.0818 | 0.1059 → 0.1166 | 61.27 → 63.83 |

- **Nearly all of it is the order of lists**, `Optimistic(4.0)`: the most λ⟨q, c⟩ in a list and 4/√p of
  ‖q'‖ times its longest rest. At 32 probes recall goes 0.700 → 0.937 and 0.757 → 0.955 by topic. It is a
  compromise: 2 deviations take half the probes of 4 by topic (72 against 139) and 27% more heavy-tailed
  (183 against 144), 6 the reverse (208 and 126). It costs a probe or two where one list answers the query.
- **By the upper bound itself is the worst order** there is of these (37 to 366 probes where the old order
  takes 1 to 164): it puts the widest lists first.
- **The axes rule out little on these data, and save no time that can be told from noise.** In one order,
  at matched recall: 29.83% → 28.62% and 13.93% → 13.60% of codes by topic, nothing elsewhere; with every
  list in the budget 81.5% → 74.9%, 52.6% → 49.9% and 32.2% → 30.3%. A list of one topic has rests that
  point everywhere (four axes leave 95% to 97% of the longest), so it keeps none; one of several keeps
  one or two (they leave 69% to 75%). For 0.5 to 2.6 bytes a vector and 0.03 to 0.04 s of a build of
  0.5 to 0.7 s.
- **Heavy-tailed, the axes rule out half the codes and were slower** (measured while choosing when to ask,
  200 queries, not in `results.md`): asked of every list they may rule out, 6.1% → 3.2% of codes with every
  list in the budget, at 7% more time, as a scanned list there has about one block left,
  which costs what asking does. So a list's axes are asked only when two blocks or more are left
  (`WORTH_ASKING`), which here is never: the 2.6 bytes a vector buy nothing on that distribution.
- **Fused bounds and stopping early** find what was found before, query by query (asserted at the matched
  number of probes, 32 and all of them). Within a calibrated budget few queries stop early (0% to 1%);
  with every list in the budget 12% to 100% do, and p50 goes down 4% to 18%.
- **Clustering by length² isn't the default.** To the mean, 16 rounds, against even and in the old order:
  codes 13.60% → 5.89% at 100× by topic (p50 0.296 → 0.128 ms), but 0.22% → 0.78% and 0.22% → 1.79% by
  vector, 2.38% → 2.64% heavy-tailed, and p99 twice as long at 10× by topic. To the axis is worse
  (lists grow very uneven: 17% to 46% of codes everywhere but heavy-tailed). Twice the rounds
  alone change nothing. It is `vector::build_by` with `Clustering { weighting, iterations }`.
- **Calibrating with queries of their own** (half of them, judged by the other half):

| Lengths | Own vectors (default): probes, recall, codes | 500 queries: probes, recall, codes | p50 ms |
| :--- | ---: | ---: | ---: |
| as generated | 4, 0.9950, 0.98% | 2, 0.9926, 0.48% | 0.0424 → 0.0389 |
| 10× by vector | 4, 1.0000, 0.50% | 1, 0.9920, 0.23% | 0.0373 → 0.0337 |
| 100× by vector | 4, 1.0000, 0.38% | 2, 1.0000, 0.28% | 0.0371 → 0.0344 |
| 10× by topic | 192, 0.9990, 30.31% | 127, 0.9948, 22.54% | 0.5338 → 0.4020 |
| 100× by topic | 128, 0.9996, 16.75% | 74, 0.9946, 10.80% | 0.2316 → 0.1910 |
| heavy-tailed | 192, 0.9988, 3.29% | 137, 0.9948, 2.42% | 0.1066 → 0.0797 |

  The smallest budget that reaches a target on some queries falls short of it on others, here by 0.2 to
  0.5 points (of 0.997): ask for a little more than is needed.

## Historical macOS measurements

The following discussion and end-to-end comparison describe the earlier M5 Pro pass.

Run on an Apple M5 Pro (NEON), macOS, on 2026-12-02. **The machine was not idle** (load 6 to 16, with
another benchmark running on one core): between two whole runs a row's p50 differed by 5% at the
median, 11% at the 90th percentile and 15% at most. Within a run variants take turns, so their
differences are better than that, but those under 5% are not results. Recall, misses, codes scanned,
reranks and everything about quantization came out identical in both runs.

## What it says

200,000 × 256, recall@10 ≥ 0.997, p50 in ms (the rest is in `results.md`):

| Lengths | Distance residual | Lifted | Same lists, translated (as FAISS) | Same lists, translated by the list's mean | Orthogonal, before | Orthogonal, upgraded |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| as generated | 0.190 | 0.051 | 0.024 | 0.022 | 0.022 | 0.022 |
| 10× by vector | 0.358 | 0.599 | 0.021 | 0.021 | 0.021 | 0.020 |
| 100× by vector | 0.579 | 1.885 | 0.019 | 0.019 | 0.019 | 0.019 |
| 10× by topic | 0.813 | 2.281 | 0.446 | 0.353 | 0.366 | 0.333 |
| 100× by topic | 0.963 | 3.135 | 0.335 | 0.249 | 0.254 | 0.207 |

- **Most of it is the lists.** By direction, probed by what they promise, any of the encodings is
  within reach; by distance, the lifted one is while lengths are much alike (4 probes as
  generated, at twice the code), and neither is when they aren't.
- **The orthogonal encoding beats the translated one as FAISS has it only where topics differ in
  length**: 1.3× less time at 100× (reranks 1.14% against 1.88%), and no difference where one list
  answers the query.
- **It does not beat the best translated one.** With the list's own mean, and the query's multiple of
  it that leaves the least, reranks are fewer (1.02% against 1.14% at 100× by topic) and the time the
  same. That one needs a second vector a list (3.2 bytes a vector here) and its lists would
  have to be encoded again when merged, as the mean moves (reasoned, not built); the orthogonal one is of the shared centroid.
- **Signed list bounds** do nearly nothing: 39.97% → 39.72% and 25.01% → 24.93% of codes by topic,
  none elsewhere, and no time that can be told from noise, for 12 bytes a list.
- **The product's own bound** takes 2% to 11% off the time, by arithmetic: it rules out nothing more
  here that matters (the slack it removes is only where the cosine's bound passes 1), and reranks are
  the same to 0.001%.
- **Blocks by λ** are the one that saves codes: 39.97% → 29.83% and 25.01% → 13.93% by topic at
  matched recall, and 13.5% → 5.5% and 3.3% by vector at 32 probes, for 0.4 bytes a vector. Skipping
  blocks in documents' order saves next to nothing: it is the order that does it.
- **What that order costs:** a masked filter whose documents have neighbouring numbers is slower, by
  up to 54% at p50 (as generated, 5% passing: 0.234 → 0.362 ms), which is what scattered documents
  cost in either order. Scattered filters are unchanged or up to 38% faster. Recall is the same.
- **The query to 4 bits**: over all pairs, rounding to the nearest level breaks the bound less often
  than rounding at random, and is nearer by RMS error, at every ε and distribution. Against the float
  query, violations are 7% to 9% more at ε = 1.9, 12% to 14% at 2.5 and 11% to 21% at 3.0; at random,
  14% to 17%, 25% to 28% and 29% to 49%. (Of true neighbours alone there are too few violations to
  order them.) ε decides far more than rounding does: 2.5% to 3.0% of bounds are wrong at 1.9, 0.5% to
  0.7% at 2.5 and 0.10% to 0.15% at 3.0, for 1.1× to 2.4× the reranks of 1.9.

Synthetic data only, where every topic is a ball of the same width: nothing here says what real
embeddings do. One probe answers the first three distributions, so their matched rows compare little
but the cost of one list; the rows at 8 and 32 probes say more.

## Before and after, end to end

`vector_bench synthetic 200000 256 dot SPREAD` (`SPREAD_BY=topic` for the last two), the commit
before (b251675) and after, alternating, three runs each, the median p50 in ms at the calibrated
budget and at 64 probes. Recall and reranks are the same in every pair.

| Lengths | Calibrated: before | after | Codes scanned | 64 probes: before | after | Codes scanned |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| as generated | 0.040 | 0.037 | 2.1% → 2.1% | 0.136 | 0.122 | 23.2% → 23.2% |
| 10× by vector | 0.034 | 0.030 | 2.1% → 1.1% | 0.117 | 0.074 | 23.0% → 9.2% |
| 100× by vector | 0.033 | 0.027 | 2.2% → 0.8% | 0.121 | 0.064 | 23.1% → 5.4% |
| 10× by topic | 0.498 | 0.415 | 51.3% → 38.5% | 0.237 | 0.215 | 20.8% → 15.8% |
| 100× by topic | 0.331 | 0.253 | 25.6% → 15.5% | 0.282 | 0.208 | 19.5% → 11.6% |
