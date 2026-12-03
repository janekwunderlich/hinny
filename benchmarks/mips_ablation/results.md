200000 vectors × 256 dimensions, 1000 topics, 1000 queries, the 10 greatest products. One thread, in memory; a query's time is the median of 7 rounds. aarch64 macos.

## Lengths as generated

At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 212 | 0.9976 | 0.0023 | 0.0001 | 0.1900 | 0.6201 | 27.94% | 0.352% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 4 | 0.9977 | 0.0020 | 0.0003 | 0.0505 | 0.1195 | 4.00% | 0.065% | 97.7 + 512 |
| 2a same lists, translated x − c (as FAISS) | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0236 | 0.0569 | 0.23% | 0.087% | 60.9 + 512 |
| 2a + all upgrades | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0225 | 0.0542 | 0.23% | 0.087% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0223 | 0.0547 | 0.23% | 0.060% | 64.1 + 512 |
| 2b + all upgrades | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0216 | 0.0525 | 0.23% | 0.060% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0222 | 0.0544 | 0.23% | 0.061% | 60.9 + 512 |
| 4a 3 + signed list bounds | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0222 | 0.0556 | 0.23% | 0.061% | 60.9 + 512 |
| 4b 3 + direct product bound | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0217 | 0.0528 | 0.23% | 0.061% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0220 | 0.0544 | 0.23% | 0.061% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0218 | 0.0525 | 0.23% | 0.061% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0218 | 0.0529 | 0.23% | 0.061% | 61.3 + 512 |
| 4 upgraded: all | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0216 | 0.0522 | 0.23% | 0.061% | 61.3 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.8119 | 0.1880 | 0.0001 | 0.0258 | 0.0607 | 0.84% | 0.134% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.9992 | 0.0005 | 0.0003 | 0.0736 | 0.1459 | 8.32% | 0.065% | 97.7 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0385 | 0.0716 | 4.72% | 0.088% | 60.9 + 512 |
| 2a + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0368 | 0.0680 | 4.72% | 0.088% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0381 | 0.0716 | 4.72% | 0.060% | 64.1 + 512 |
| 2b + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0364 | 0.0683 | 4.72% | 0.060% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0376 | 0.0712 | 4.72% | 0.061% | 60.9 + 512 |
| 4a 3 + signed list bounds | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0383 | 0.0717 | 4.72% | 0.061% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0364 | 0.0689 | 4.72% | 0.061% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0379 | 0.0715 | 4.72% | 0.061% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0366 | 0.0682 | 4.72% | 0.061% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0365 | 0.0686 | 4.72% | 0.061% | 61.3 + 512 |
| 4 upgraded: all | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0364 | 0.0686 | 4.72% | 0.061% | 61.3 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.8859 | 0.1140 | 0.0001 | 0.0430 | 0.1585 | 3.18% | 0.235% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.9997 | 0.0000 | 0.0003 | 0.1663 | 0.2395 | 25.12% | 0.065% | 97.7 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0744 | 0.1078 | 13.90% | 0.088% | 60.9 + 512 |
| 2a + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0720 | 0.1027 | 13.90% | 0.088% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0747 | 0.1071 | 13.90% | 0.060% | 64.1 + 512 |
| 2b + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0703 | 0.1015 | 13.90% | 0.060% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0732 | 0.1065 | 13.90% | 0.061% | 60.9 + 512 |
| 4a 3 + signed list bounds | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0731 | 0.1070 | 13.90% | 0.061% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0704 | 0.1036 | 13.90% | 0.061% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0745 | 0.1072 | 13.90% | 0.061% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0695 | 0.1013 | 13.90% | 0.061% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0697 | 0.1006 | 13.90% | 0.061% | 61.3 + 512 |
| 4 upgraded: all | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0690 | 0.0997 | 13.90% | 0.061% | 61.3 + 512 |

The library's `search_lists`, matched (1 probes): recall 0.9977, p50 0.0225 ms, p99 0.0544 ms, 0.23% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.
The library's `search_lists`, calibrated (4 probes): recall 0.9999, p50 0.0287 ms, p99 0.0610 ms, 2.43% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9991 | 0.2809 | 0.3216 | 1.41% | 0.365% |
| 2.00% of neighbouring documents | λ | 0.9991 | 0.3547 | 0.3897 | 1.41% | 0.365% |
| 2.00% of scattered documents | document | 0.9993 | 0.3611 | 0.4178 | 1.43% | 0.377% |
| 2.00% of scattered documents | λ | 0.9993 | 0.3566 | 0.3972 | 1.43% | 0.377% |
| 5.00% of neighbouring documents | document | 0.9993 | 0.2341 | 0.3537 | 3.27% | 0.222% |
| 5.00% of neighbouring documents | λ | 0.9993 | 0.3616 | 0.4961 | 3.27% | 0.222% |
| 5.00% of scattered documents | document | 0.9997 | 0.3558 | 0.4809 | 3.28% | 0.218% |
| 5.00% of scattered documents | λ | 0.9997 | 0.3439 | 0.4682 | 3.28% | 0.218% |
| 20.00% of neighbouring documents | document | 0.9994 | 0.0295 | 0.0610 | 2.44% | 0.017% |
| 20.00% of neighbouring documents | λ | 0.9994 | 0.0301 | 0.0621 | 2.44% | 0.017% |
| 20.00% of scattered documents | document | 0.9995 | 0.0303 | 0.0617 | 2.43% | 0.017% |
| 20.00% of scattered documents | λ | 0.9995 | 0.0301 | 0.0620 | 2.43% | 0.017% |

The query's part across the centroid, quantized (variant 4's codes, 1 lists scanned whole, paired: the same queries, lists and codes):

| Query | ε | Pairs under their bound's true value | Of true neighbours | RMS error | Recall@10 | Reranked a query |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| exact float | 1.9 | 2.3868% | 1.7841% | 0.04533 | 0.9916 | 77.8 |
| 4 bits, to the nearest | 1.9 | 2.6045% | 1.8643% | 0.04614 | 0.9912 | 77.8 |
| 4 bits, at random | 1.9 | 2.7769% | 2.2251% | 0.04695 | 0.9900 | 77.7 |
| exact float | 2.5 | 0.4665% | 0.3608% | 0.04533 | 0.9970 | 102.3 |
| 4 bits, to the nearest | 2.5 | 0.5321% | 0.3608% | 0.04614 | 0.9967 | 102.3 |
| 4 bits, at random | 2.5 | 0.5914% | 0.3809% | 0.04695 | 0.9967 | 102.0 |
| exact float | 3 | 0.0923% | 0.0501% | 0.04533 | 0.9977 | 121.6 |
| 4 bits, to the nearest | 3 | 0.1083% | 0.0702% | 0.04614 | 0.9977 | 121.5 |
| 4 bits, at random | 3 | 0.1374% | 0.1203% | 0.04695 | 0.9974 | 121.1 |

_632 lists by direction; 57 s for this distribution._

## Lengths 10× by vector

At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 323 | 0.9972 | 0.0027 | 0.0001 | 0.3575 | 1.0149 | 58.83% | 0.764% | 61.0 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 327 | 0.9977 | 0.0022 | 0.0001 | 0.5985 | 2.1805 | 26.00% | 4.912% | 97.9 + 512 |
| 2a same lists, translated x − c (as FAISS) | 1 | 0.9989 | 0.0011 | 0.0000 | 0.0206 | 0.0493 | 0.22% | 0.014% | 60.8 + 512 |
| 2a + all upgrades | 1 | 0.9989 | 0.0011 | 0.0000 | 0.0202 | 0.0473 | 0.22% | 0.014% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 1 | 0.9986 | 0.0011 | 0.0003 | 0.0206 | 0.0495 | 0.22% | 0.011% | 64.1 + 512 |
| 2b + all upgrades | 1 | 0.9986 | 0.0011 | 0.0003 | 0.0202 | 0.0485 | 0.22% | 0.011% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0206 | 0.0495 | 0.22% | 0.011% | 60.8 + 512 |
| 4a 3 + signed list bounds | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0210 | 0.0499 | 0.22% | 0.011% | 60.9 + 512 |
| 4b 3 + direct product bound | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0202 | 0.0480 | 0.22% | 0.011% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0203 | 0.0493 | 0.22% | 0.011% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0202 | 0.0480 | 0.22% | 0.011% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0203 | 0.0478 | 0.22% | 0.011% | 61.3 + 512 |
| 4 upgraded: all | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0201 | 0.0479 | 0.22% | 0.011% | 61.3 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.5636 | 0.4363 | 0.0001 | 0.0159 | 0.0284 | 0.12% | 0.036% | 61.0 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.4889 | 0.5110 | 0.0001 | 0.1450 | 0.1996 | 2.53% | 1.395% | 97.9 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0359 | 0.0639 | 4.12% | 0.014% | 60.8 + 512 |
| 2a + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0286 | 0.0568 | 1.93% | 0.014% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 0.9997 | 0.0000 | 0.0003 | 0.0358 | 0.0630 | 4.12% | 0.011% | 64.1 + 512 |
| 2b + all upgrades | 8 | 0.9997 | 0.0000 | 0.0003 | 0.0280 | 0.0562 | 1.83% | 0.011% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0355 | 0.0634 | 4.12% | 0.011% | 60.8 + 512 |
| 4a 3 + signed list bounds | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0357 | 0.0645 | 4.12% | 0.011% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0343 | 0.0617 | 4.12% | 0.011% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0291 | 0.0595 | 1.89% | 0.011% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0340 | 0.0613 | 4.12% | 0.011% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0342 | 0.0614 | 4.12% | 0.011% | 61.3 + 512 |
| 4 upgraded: all | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0279 | 0.0562 | 1.89% | 0.011% | 61.3 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.6527 | 0.3472 | 0.0001 | 0.0342 | 0.0907 | 0.86% | 0.177% | 61.0 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.7472 | 0.2527 | 0.0001 | 0.2162 | 0.5208 | 6.95% | 2.871% | 97.9 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0734 | 0.0991 | 13.46% | 0.014% | 60.8 + 512 |
| 2a + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0476 | 0.0739 | 5.78% | 0.014% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 0.9997 | 0.0000 | 0.0003 | 0.0727 | 0.0994 | 13.46% | 0.011% | 64.1 + 512 |
| 2b + all upgrades | 32 | 0.9997 | 0.0000 | 0.0003 | 0.0462 | 0.0733 | 5.35% | 0.011% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0745 | 0.1023 | 13.46% | 0.011% | 60.8 + 512 |
| 4a 3 + signed list bounds | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0733 | 0.1017 | 13.46% | 0.011% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0688 | 0.0942 | 13.46% | 0.011% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0490 | 0.0799 | 5.54% | 0.011% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0694 | 0.0962 | 13.46% | 0.011% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0693 | 0.0970 | 13.44% | 0.011% | 61.3 + 512 |
| 4 upgraded: all | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0478 | 0.0762 | 5.54% | 0.011% | 61.3 + 512 |

The library's `search_lists`, matched (1 probes): recall 0.9988, p50 0.0207 ms, p99 0.0501 ms, 0.22% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.
The library's `search_lists`, calibrated (4 probes): recall 0.9999, p50 0.0238 ms, p99 0.0517 ms, 1.06% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9988 | 0.2903 | 0.3335 | 1.56% | 0.183% |
| 2.00% of neighbouring documents | λ | 0.9988 | 0.3635 | 0.3989 | 1.47% | 0.183% |
| 2.00% of scattered documents | document | 0.9981 | 0.3704 | 0.4013 | 1.56% | 0.196% |
| 2.00% of scattered documents | λ | 0.9981 | 0.3662 | 0.4048 | 1.48% | 0.196% |
| 5.00% of neighbouring documents | document | 0.9994 | 0.2760 | 0.3140 | 3.66% | 0.205% |
| 5.00% of neighbouring documents | λ | 0.9994 | 0.3858 | 0.4537 | 3.17% | 0.205% |
| 5.00% of scattered documents | document | 0.9987 | 0.4115 | 0.4631 | 3.64% | 0.203% |
| 5.00% of scattered documents | λ | 0.9987 | 0.3780 | 0.4290 | 3.15% | 0.203% |
| 20.00% of neighbouring documents | document | 0.9998 | 0.1792 | 0.4012 | 41.45% | 0.012% |
| 20.00% of neighbouring documents | λ | 0.9998 | 0.1308 | 0.3335 | 22.96% | 0.012% |
| 20.00% of scattered documents | document | 0.9997 | 0.1788 | 0.3792 | 41.42% | 0.012% |
| 20.00% of scattered documents | λ | 0.9997 | 0.1301 | 0.2974 | 22.88% | 0.012% |

The query's part across the centroid, quantized (variant 4's codes, 1 lists scanned whole, paired: the same queries, lists and codes):

| Query | ε | Pairs under their bound's true value | Of true neighbours | RMS error | Recall@10 | Reranked a query |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| exact float | 1.9 | 2.2836% | 2.0723% | 0.04496 | 0.9971 | 17.2 |
| 4 bits, to the nearest | 1.9 | 2.4658% | 2.3226% | 0.04574 | 0.9966 | 17.2 |
| 4 bits, at random | 1.9 | 2.6426% | 2.4327% | 0.04653 | 0.9965 | 17.3 |
| exact float | 2.5 | 0.4410% | 0.4405% | 0.04496 | 0.9985 | 19.5 |
| 4 bits, to the nearest | 2.5 | 0.4982% | 0.4605% | 0.04574 | 0.9985 | 19.5 |
| 4 bits, at random | 2.5 | 0.5600% | 0.5106% | 0.04653 | 0.9984 | 19.5 |
| exact float | 3 | 0.0845% | 0.0901% | 0.04496 | 0.9989 | 21.4 |
| 4 bits, to the nearest | 3 | 0.1024% | 0.1201% | 0.04574 | 0.9988 | 21.4 |
| 4 bits, at random | 3 | 0.1248% | 0.1502% | 0.04653 | 0.9989 | 21.4 |

_632 lists by direction; 74 s for this distribution._

## Lengths 100× by vector

At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 343 | 0.9970 | 0.0029 | 0.0001 | 0.5785 | 1.4805 | 88.12% | 4.111% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 582 | 0.9997 | 0.0002 | 0.0001 | 1.8847 | 7.3457 | 47.19% | 20.752% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0191 | 0.0396 | 0.22% | 0.009% | 60.9 + 512 |
| 2a + all upgrades | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0187 | 0.0376 | 0.22% | 0.009% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0191 | 0.0390 | 0.22% | 0.008% | 64.1 + 512 |
| 2b + all upgrades | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0187 | 0.0376 | 0.22% | 0.008% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0191 | 0.0389 | 0.22% | 0.008% | 60.9 + 512 |
| 4a 3 + signed list bounds | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0190 | 0.0386 | 0.22% | 0.008% | 60.9 + 512 |
| 4b 3 + direct product bound | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0187 | 0.0372 | 0.22% | 0.008% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0189 | 0.0386 | 0.22% | 0.008% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0186 | 0.0372 | 0.22% | 0.008% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0187 | 0.0372 | 0.22% | 0.008% | 61.3 + 512 |
| 4 upgraded: all | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0186 | 0.0376 | 0.22% | 0.008% | 61.3 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.5284 | 0.4715 | 0.0001 | 0.0139 | 0.0240 | 0.06% | 0.039% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.3051 | 0.6949 | 0.0000 | 0.0841 | 0.0957 | 1.09% | 0.887% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0328 | 0.0529 | 4.21% | 0.009% | 60.9 + 512 |
| 2a + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0239 | 0.0433 | 1.24% | 0.009% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0328 | 0.0531 | 4.21% | 0.008% | 64.1 + 512 |
| 2b + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0240 | 0.0435 | 1.18% | 0.008% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0328 | 0.0523 | 4.21% | 0.008% | 60.9 + 512 |
| 4a 3 + signed list bounds | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0323 | 0.0515 | 4.21% | 0.008% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0308 | 0.0491 | 4.21% | 0.008% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0242 | 0.0438 | 1.20% | 0.008% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0310 | 0.0493 | 4.21% | 0.008% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0315 | 0.0501 | 4.19% | 0.008% | 61.3 + 512 |
| 4 upgraded: all | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0240 | 0.0436 | 1.20% | 0.008% | 61.3 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.6052 | 0.3947 | 0.0001 | 0.0362 | 0.0595 | 0.39% | 0.224% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.5003 | 0.4997 | 0.0000 | 0.1875 | 0.1979 | 2.77% | 2.079% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0699 | 0.0900 | 13.50% | 0.009% | 60.9 + 512 |
| 2a + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0395 | 0.0596 | 3.45% | 0.009% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0685 | 0.0884 | 13.50% | 0.008% | 64.1 + 512 |
| 2b + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0378 | 0.0581 | 3.25% | 0.008% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0686 | 0.0895 | 13.50% | 0.008% | 60.9 + 512 |
| 4a 3 + signed list bounds | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0686 | 0.0895 | 13.50% | 0.008% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0651 | 0.0850 | 13.50% | 0.008% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0395 | 0.0604 | 3.26% | 0.008% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0653 | 0.0857 | 13.50% | 0.008% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0654 | 0.0856 | 13.34% | 0.008% | 61.3 + 512 |
| 4 upgraded: all | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0382 | 0.0580 | 3.26% | 0.008% | 61.3 + 512 |

The library's `search_lists`, matched (1 probes): recall 1.0000, p50 0.0193 ms, p99 0.0395 ms, 0.22% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.
The library's `search_lists`, calibrated (4 probes): recall 1.0000, p50 0.0215 ms, p99 0.0415 ms, 0.70% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9982 | 0.2925 | 0.3098 | 1.64% | 0.148% |
| 2.00% of neighbouring documents | λ | 0.9982 | 0.2907 | 0.3192 | 0.92% | 0.148% |
| 2.00% of scattered documents | document | 0.9985 | 0.3733 | 0.3972 | 1.65% | 0.158% |
| 2.00% of scattered documents | λ | 0.9985 | 0.2917 | 0.3118 | 0.94% | 0.158% |
| 5.00% of neighbouring documents | document | 0.9986 | 0.2836 | 0.3047 | 3.87% | 0.202% |
| 5.00% of neighbouring documents | λ | 0.9986 | 0.2960 | 0.3270 | 1.95% | 0.202% |
| 5.00% of scattered documents | document | 0.9991 | 0.4128 | 0.4434 | 3.88% | 0.201% |
| 5.00% of scattered documents | λ | 0.9991 | 0.2996 | 0.3327 | 1.96% | 0.201% |
| 20.00% of neighbouring documents | document | 0.9998 | 0.3611 | 0.5343 | 68.98% | 0.098% |
| 20.00% of neighbouring documents | λ | 0.9998 | 0.2296 | 0.3658 | 25.94% | 0.098% |
| 20.00% of scattered documents | document | 0.9998 | 0.3599 | 0.5311 | 68.94% | 0.096% |
| 20.00% of scattered documents | λ | 0.9998 | 0.2231 | 0.3646 | 25.72% | 0.096% |

The query's part across the centroid, quantized (variant 4's codes, 1 lists scanned whole, paired: the same queries, lists and codes):

| Query | ε | Pairs under their bound's true value | Of true neighbours | RMS error | Recall@10 | Reranked a query |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| exact float | 1.9 | 2.3262% | 1.8200% | 0.04503 | 0.9987 | 13.6 |
| 4 bits, to the nearest | 1.9 | 2.5228% | 2.1200% | 0.04584 | 0.9985 | 13.6 |
| 4 bits, at random | 1.9 | 2.7126% | 2.3900% | 0.04658 | 0.9979 | 13.6 |
| exact float | 2.5 | 0.4358% | 0.3200% | 0.04503 | 0.9999 | 14.7 |
| 4 bits, to the nearest | 2.5 | 0.4984% | 0.3900% | 0.04584 | 1.0000 | 14.7 |
| 4 bits, at random | 2.5 | 0.5566% | 0.4300% | 0.04658 | 0.9998 | 14.7 |
| exact float | 3 | 0.0903% | 0.0400% | 0.04503 | 1.0000 | 15.6 |
| 4 bits, to the nearest | 3 | 0.1002% | 0.0800% | 0.04584 | 1.0000 | 15.6 |
| 4 bits, at random | 3 | 0.1165% | 0.0800% | 0.04658 | 1.0000 | 15.6 |

_632 lists by direction; 93 s for this distribution._

## Lengths 10× by topic

At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 336 | 0.9975 | 0.0022 | 0.0003 | 0.8134 | 1.6148 | 63.64% | 5.625% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 614 | 0.9988 | 0.0001 | 0.0011 | 2.2810 | 7.4829 | 95.27% | 22.317% | 97.8 + 512 |
| 2a same lists, translated x − c (as FAISS) | 151 | 0.9970 | 0.0027 | 0.0003 | 0.4457 | 0.7475 | 38.36% | 2.141% | 60.8 + 512 |
| 2a + all upgrades | 151 | 0.9970 | 0.0027 | 0.0003 | 0.3797 | 0.6501 | 29.87% | 2.141% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 163 | 0.9970 | 0.0026 | 0.0004 | 0.3531 | 0.5729 | 39.15% | 1.231% | 64.1 + 512 |
| 2b + all upgrades | 163 | 0.9970 | 0.0026 | 0.0004 | 0.3153 | 0.5046 | 33.31% | 1.231% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 164 | 0.9970 | 0.0025 | 0.0005 | 0.3663 | 0.5917 | 39.97% | 1.337% | 60.8 + 512 |
| 4a 3 + signed list bounds | 164 | 0.9970 | 0.0025 | 0.0005 | 0.3760 | 0.6213 | 39.72% | 1.337% | 60.9 + 512 |
| 4b 3 + direct product bound | 164 | 0.9970 | 0.0025 | 0.0005 | 0.3599 | 0.5860 | 39.97% | 1.338% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 164 | 0.9970 | 0.0025 | 0.0005 | 0.3470 | 0.5916 | 29.83% | 1.337% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 164 | 0.9970 | 0.0025 | 0.0005 | 0.3716 | 0.6096 | 39.72% | 1.338% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 164 | 0.9970 | 0.0025 | 0.0005 | 0.3625 | 0.6065 | 39.36% | 1.338% | 61.3 + 512 |
| 4 upgraded: all | 164 | 0.9970 | 0.0025 | 0.0005 | 0.3329 | 0.5865 | 29.83% | 1.338% | 61.3 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.7126 | 0.2872 | 0.0002 | 0.0337 | 0.0605 | 0.38% | 0.239% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.4809 | 0.5188 | 0.0003 | 0.0548 | 0.0872 | 0.53% | 0.382% | 97.8 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 0.4827 | 0.5172 | 0.0001 | 0.1118 | 0.1775 | 4.15% | 0.634% | 60.8 + 512 |
| 2a + all upgrades | 8 | 0.4827 | 0.5172 | 0.0001 | 0.0988 | 0.1622 | 3.62% | 0.634% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 0.4828 | 0.5172 | 0.0000 | 0.1053 | 0.1724 | 4.15% | 0.550% | 64.1 + 512 |
| 2b + all upgrades | 8 | 0.4828 | 0.5172 | 0.0000 | 0.0967 | 0.1645 | 3.68% | 0.550% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1075 | 0.1712 | 4.15% | 0.557% | 60.8 + 512 |
| 4a 3 + signed list bounds | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1052 | 0.1695 | 4.15% | 0.557% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1011 | 0.1618 | 4.15% | 0.557% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 0.4825 | 0.5172 | 0.0003 | 0.0973 | 0.1586 | 3.57% | 0.557% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 8 | 0.4825 | 0.5172 | 0.0003 | 0.0983 | 0.1577 | 4.15% | 0.557% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 0.4825 | 0.5172 | 0.0003 | 0.0978 | 0.1624 | 4.15% | 0.557% | 61.3 + 512 |
| 4 upgraded: all | 8 | 0.4825 | 0.5172 | 0.0003 | 0.0940 | 0.1516 | 3.57% | 0.557% | 61.3 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.8157 | 0.1840 | 0.0003 | 0.1036 | 0.1573 | 1.58% | 0.855% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.5956 | 0.4040 | 0.0004 | 0.1461 | 0.1838 | 2.08% | 1.292% | 97.8 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 0.7000 | 0.2997 | 0.0003 | 0.2142 | 0.3503 | 12.25% | 1.252% | 60.8 + 512 |
| 2a + all upgrades | 32 | 0.7000 | 0.2997 | 0.0003 | 0.1836 | 0.2944 | 10.01% | 1.253% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 0.7002 | 0.2997 | 0.0001 | 0.1797 | 0.2992 | 12.25% | 0.939% | 64.1 + 512 |
| 2b + all upgrades | 32 | 0.7002 | 0.2997 | 0.0001 | 0.1625 | 0.2702 | 10.59% | 0.939% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1906 | 0.3106 | 12.25% | 0.992% | 60.8 + 512 |
| 4a 3 + signed list bounds | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1870 | 0.3080 | 12.25% | 0.992% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1755 | 0.2872 | 12.25% | 0.992% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1700 | 0.2818 | 9.77% | 0.992% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1807 | 0.3105 | 12.25% | 0.992% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1806 | 0.3078 | 12.25% | 0.992% | 61.3 + 512 |
| 4 upgraded: all | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1635 | 0.2745 | 9.77% | 0.992% | 61.3 + 512 |

The library's `search_lists`, matched (164 probes): recall 0.9970, p50 0.3405 ms, p99 0.5824 ms, 29.83% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.
The library's `search_lists`, calibrated (192 probes): recall 0.9995, p50 0.3467 ms, p99 0.5727 ms, 33.18% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9981 | 0.1800 | 0.2003 | 1.00% | 0.186% |
| 2.00% of neighbouring documents | λ | 0.9981 | 0.2281 | 0.2563 | 0.95% | 0.186% |
| 2.00% of scattered documents | document | 0.9970 | 0.2292 | 0.2506 | 1.03% | 0.190% |
| 2.00% of scattered documents | λ | 0.9970 | 0.2247 | 0.2490 | 0.98% | 0.190% |
| 5.00% of neighbouring documents | document | 0.9972 | 0.1755 | 0.2013 | 2.31% | 0.232% |
| 5.00% of neighbouring documents | λ | 0.9972 | 0.2466 | 0.2961 | 2.01% | 0.232% |
| 5.00% of scattered documents | document | 0.9968 | 0.2572 | 0.2926 | 2.30% | 0.233% |
| 5.00% of scattered documents | λ | 0.9968 | 0.2460 | 0.2918 | 1.98% | 0.233% |
| 20.00% of neighbouring documents | document | 0.9993 | 0.4257 | 0.6474 | 41.17% | 0.455% |
| 20.00% of neighbouring documents | λ | 0.9993 | 0.3927 | 0.6190 | 31.81% | 0.455% |
| 20.00% of scattered documents | document | 0.9989 | 0.4229 | 0.6383 | 41.20% | 0.462% |
| 20.00% of scattered documents | λ | 0.9989 | 0.3839 | 0.5959 | 31.84% | 0.462% |

The query's part across the centroid, quantized (variant 4's codes, 164 lists scanned whole, paired: the same queries, lists and codes):

| Query | ε | Pairs under their bound's true value | Of true neighbours | RMS error | Recall@10 | Reranked a query |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| exact float | 1.9 | 2.8333% | 2.0752% | 0.04717 | 0.9911 | 1099.3 |
| 4 bits, to the nearest | 1.9 | 3.0411% | 2.3358% | 0.04793 | 0.9899 | 1111.3 |
| 4 bits, at random | 1.9 | 3.2468% | 2.7469% | 0.04867 | 0.9883 | 1120.9 |
| exact float | 2.5 | 0.5968% | 0.4712% | 0.04717 | 0.9959 | 1827.9 |
| 4 bits, to the nearest | 2.5 | 0.6713% | 0.5213% | 0.04793 | 0.9959 | 1842.6 |
| 4 bits, at random | 2.5 | 0.7465% | 0.5714% | 0.04867 | 0.9957 | 1854.0 |
| exact float | 3 | 0.1247% | 0.1003% | 0.04717 | 0.9971 | 2659.2 |
| 4 bits, to the nearest | 3 | 0.1478% | 0.0902% | 0.04793 | 0.9970 | 2675.0 |
| 4 bits, at random | 3 | 0.1708% | 0.1203% | 0.04867 | 0.9972 | 2687.9 |

_632 lists by direction; 171 s for this distribution._

## Lengths 100× by topic

At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 328 | 0.9974 | 0.0023 | 0.0003 | 0.9630 | 1.6607 | 58.76% | 7.947% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 612 | 0.9970 | 0.0016 | 0.0014 | 3.1350 | 3.8558 | 42.32% | 22.618% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 92 | 0.9972 | 0.0025 | 0.0003 | 0.3352 | 0.5020 | 25.15% | 1.881% | 60.9 + 512 |
| 2a + all upgrades | 92 | 0.9972 | 0.0025 | 0.0003 | 0.2554 | 0.3805 | 14.58% | 1.881% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 92 | 0.9974 | 0.0025 | 0.0001 | 0.2489 | 0.3823 | 24.81% | 1.020% | 64.1 + 512 |
| 2b + all upgrades | 92 | 0.9974 | 0.0025 | 0.0001 | 0.2034 | 0.3056 | 18.82% | 1.020% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2537 | 0.3805 | 25.01% | 1.136% | 60.9 + 512 |
| 4a 3 + signed list bounds | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2555 | 0.3872 | 24.93% | 1.136% | 60.9 + 512 |
| 4b 3 + direct product bound | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2342 | 0.3480 | 25.01% | 1.137% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2023 | 0.3083 | 13.93% | 1.136% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2470 | 0.3705 | 24.93% | 1.137% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2456 | 0.3723 | 24.57% | 1.137% | 61.3 + 512 |
| 4 upgraded: all | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2065 | 0.3167 | 13.93% | 1.137% | 61.3 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.7046 | 0.2952 | 0.0002 | 0.0244 | 0.0422 | 0.20% | 0.156% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.3583 | 0.6413 | 0.0004 | 0.0578 | 0.0687 | 0.49% | 0.437% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0772 | 0.1202 | 3.44% | 0.520% | 60.9 + 512 |
| 2a + all upgrades | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0646 | 0.1009 | 2.16% | 0.520% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 0.3766 | 0.6234 | 0.0000 | 0.0733 | 0.1263 | 3.44% | 0.432% | 64.1 + 512 |
| 2b + all upgrades | 8 | 0.3766 | 0.6234 | 0.0000 | 0.0638 | 0.1075 | 2.94% | 0.432% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0764 | 0.1237 | 3.44% | 0.443% | 60.9 + 512 |
| 4a 3 + signed list bounds | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0716 | 0.1175 | 3.44% | 0.443% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0681 | 0.1092 | 3.44% | 0.443% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0628 | 0.1016 | 2.10% | 0.443% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0674 | 0.1080 | 3.44% | 0.443% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0671 | 0.1052 | 3.44% | 0.443% | 61.3 + 512 |
| 4 upgraded: all | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0607 | 0.1000 | 2.10% | 0.443% | 61.3 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.8994 | 0.1003 | 0.0003 | 0.0759 | 0.1204 | 0.91% | 0.676% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.5345 | 0.4651 | 0.0004 | 0.1220 | 0.1435 | 1.44% | 1.183% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 0.7572 | 0.2425 | 0.0003 | 0.1823 | 0.2693 | 11.49% | 1.191% | 60.9 + 512 |
| 2a + all upgrades | 32 | 0.7572 | 0.2425 | 0.0003 | 0.1424 | 0.2097 | 6.72% | 1.192% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1527 | 0.2367 | 11.47% | 0.818% | 64.1 + 512 |
| 2b + all upgrades | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1293 | 0.2004 | 9.18% | 0.818% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1621 | 0.2502 | 11.48% | 0.897% | 60.9 + 512 |
| 4a 3 + signed list bounds | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1598 | 0.2444 | 11.48% | 0.897% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1445 | 0.2252 | 11.48% | 0.897% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1268 | 0.1952 | 6.49% | 0.897% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1449 | 0.2205 | 11.48% | 0.897% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1440 | 0.2185 | 11.46% | 0.897% | 61.3 + 512 |
| 4 upgraded: all | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1189 | 0.1797 | 6.49% | 0.897% | 61.3 + 512 |

The library's `search_lists`, matched (92 probes): recall 0.9973, p50 0.1980 ms, p99 0.3008 ms, 13.93% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.
The library's `search_lists`, calibrated (192 probes): recall 0.9998, p50 0.2759 ms, p99 0.4059 ms, 24.74% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9994 | 0.1500 | 0.1582 | 0.87% | 0.138% |
| 2.00% of neighbouring documents | λ | 0.9994 | 0.1640 | 0.1780 | 0.63% | 0.138% |
| 2.00% of scattered documents | document | 0.9991 | 0.1914 | 0.2022 | 0.89% | 0.137% |
| 2.00% of scattered documents | λ | 0.9991 | 0.1631 | 0.1772 | 0.63% | 0.137% |
| 5.00% of neighbouring documents | document | 0.9998 | 0.1573 | 0.1714 | 2.09% | 0.190% |
| 5.00% of neighbouring documents | λ | 0.9998 | 0.1837 | 0.2042 | 1.42% | 0.190% |
| 5.00% of scattered documents | document | 0.9999 | 0.2288 | 0.2522 | 2.09% | 0.192% |
| 5.00% of scattered documents | λ | 0.9999 | 0.1903 | 0.2202 | 1.40% | 0.192% |
| 20.00% of neighbouring documents | document | 0.9996 | 0.3570 | 0.4792 | 37.83% | 0.401% |
| 20.00% of neighbouring documents | λ | 0.9996 | 0.2899 | 0.3907 | 23.11% | 0.401% |
| 20.00% of scattered documents | document | 0.9998 | 0.3657 | 0.5022 | 37.89% | 0.400% |
| 20.00% of scattered documents | λ | 0.9998 | 0.2895 | 0.3879 | 23.15% | 0.400% |

The query's part across the centroid, quantized (variant 4's codes, 92 lists scanned whole, paired: the same queries, lists and codes):

| Query | ε | Pairs under their bound's true value | Of true neighbours | RMS error | Recall@10 | Reranked a query |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| exact float | 1.9 | 2.8393% | 2.3659% | 0.04713 | 0.9894 | 976.9 |
| 4 bits, to the nearest | 1.9 | 3.0483% | 2.6065% | 0.04790 | 0.9889 | 986.5 |
| 4 bits, at random | 1.9 | 3.2489% | 2.7068% | 0.04863 | 0.9877 | 994.9 |
| exact float | 2.5 | 0.5980% | 0.4110% | 0.04713 | 0.9958 | 1587.7 |
| 4 bits, to the nearest | 2.5 | 0.6716% | 0.5915% | 0.04790 | 0.9958 | 1598.4 |
| 4 bits, at random | 2.5 | 0.7474% | 0.5313% | 0.04863 | 0.9955 | 1607.9 |
| exact float | 3 | 0.1248% | 0.1203% | 0.04713 | 0.9972 | 2261.5 |
| 4 bits, to the nearest | 3 | 0.1474% | 0.1103% | 0.04790 | 0.9973 | 2273.0 |
| 4 bits, at random | 3 | 0.1715% | 0.1704% | 0.04863 | 0.9973 | 2284.2 |

_632 lists by direction; 133 s for this distribution._

