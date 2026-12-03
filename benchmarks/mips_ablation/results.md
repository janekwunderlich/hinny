200000 vectors × 256 dimensions, 1000 topics, 1000 queries, the 10 greatest products. One thread, in memory; a query's time is the median of 7 rounds. aarch64 linux.

## Lengths as generated

At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 212 | 0.9976 | 0.0023 | 0.0001 | 0.2871 | 1.0848 | 27.94% | 0.352% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 4 | 0.9977 | 0.0020 | 0.0003 | 0.0740 | 0.1873 | 4.00% | 0.065% | 97.7 + 512 |
| 2a same lists, translated x − c (as FAISS) | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0354 | 0.0851 | 0.23% | 0.087% | 60.9 + 512 |
| 2a + all upgrades | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0340 | 0.0810 | 0.23% | 0.087% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0342 | 0.0842 | 0.23% | 0.060% | 64.1 + 512 |
| 2b + all upgrades | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0330 | 0.0807 | 0.23% | 0.060% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0341 | 0.0854 | 0.23% | 0.061% | 60.9 + 512 |
| 4a 3 + signed list bounds | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0341 | 0.0847 | 0.23% | 0.061% | 60.9 + 512 |
| 4b 3 + direct product bound | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0333 | 0.0811 | 0.23% | 0.061% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0333 | 0.0843 | 0.23% | 0.061% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0333 | 0.0811 | 0.23% | 0.061% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0333 | 0.0814 | 0.23% | 0.061% | 61.3 + 512 |
| 4 upgraded: all | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0326 | 0.0807 | 0.23% | 0.061% | 61.3 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.8119 | 0.1880 | 0.0001 | 0.0417 | 0.1045 | 0.84% | 0.134% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.9992 | 0.0005 | 0.0003 | 0.1075 | 0.2209 | 8.32% | 0.065% | 97.7 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0582 | 0.1078 | 4.72% | 0.088% | 60.9 + 512 |
| 2a + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0551 | 0.1020 | 4.72% | 0.088% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0568 | 0.1072 | 4.72% | 0.060% | 64.1 + 512 |
| 2b + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0540 | 0.1011 | 4.72% | 0.060% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0570 | 0.1078 | 4.72% | 0.061% | 60.9 + 512 |
| 4a 3 + signed list bounds | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0567 | 0.1072 | 4.72% | 0.061% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0539 | 0.1020 | 4.72% | 0.061% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0561 | 0.1076 | 4.72% | 0.061% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0540 | 0.1019 | 4.72% | 0.061% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0544 | 0.1020 | 4.72% | 0.061% | 61.3 + 512 |
| 4 upgraded: all | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0535 | 0.1019 | 4.72% | 0.061% | 61.3 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.8859 | 0.1140 | 0.0001 | 0.0675 | 0.2671 | 3.18% | 0.235% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.9997 | 0.0000 | 0.0003 | 0.2393 | 0.3484 | 25.12% | 0.065% | 97.7 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1100 | 0.1597 | 13.90% | 0.088% | 60.9 + 512 |
| 2a + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1032 | 0.1494 | 13.90% | 0.088% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1087 | 0.1597 | 13.90% | 0.060% | 64.1 + 512 |
| 2b + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1023 | 0.1485 | 13.90% | 0.060% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1085 | 0.1578 | 13.90% | 0.061% | 60.9 + 512 |
| 4a 3 + signed list bounds | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1086 | 0.1583 | 13.90% | 0.061% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1016 | 0.1478 | 13.90% | 0.061% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1089 | 0.1574 | 13.90% | 0.061% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1013 | 0.1481 | 13.90% | 0.061% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1027 | 0.1492 | 13.90% | 0.061% | 61.3 + 512 |
| 4 upgraded: all | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1019 | 0.1482 | 13.90% | 0.061% | 61.3 + 512 |

The library's `search_lists`, matched (1 probes): recall 0.9977, p50 0.0350 ms, p99 0.0917 ms, 0.23% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.
The library's `search_lists`, calibrated (4 probes): recall 0.9999, p50 0.0450 ms, p99 0.0999 ms, 2.43% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9991 | 0.3785 | 0.4084 | 1.41% | 0.365% |
| 2.00% of neighbouring documents | λ | 0.9991 | 0.5331 | 0.5791 | 1.41% | 0.365% |
| 2.00% of scattered documents | document | 0.9993 | 0.5282 | 0.5565 | 1.43% | 0.377% |
| 2.00% of scattered documents | λ | 0.9993 | 0.5371 | 0.5682 | 1.43% | 0.377% |
| 5.00% of neighbouring documents | document | 0.9993 | 0.3066 | 0.4145 | 3.27% | 0.222% |
| 5.00% of neighbouring documents | λ | 0.9993 | 0.4937 | 0.6877 | 3.27% | 0.222% |
| 5.00% of scattered documents | document | 0.9997 | 0.4933 | 0.6852 | 3.28% | 0.218% |
| 5.00% of scattered documents | λ | 0.9997 | 0.4946 | 0.6881 | 3.28% | 0.218% |
| 20.00% of neighbouring documents | document | 0.9994 | 0.0435 | 0.0963 | 2.44% | 0.017% |
| 20.00% of neighbouring documents | λ | 0.9994 | 0.0437 | 0.0965 | 2.44% | 0.017% |
| 20.00% of scattered documents | document | 0.9995 | 0.0438 | 0.0961 | 2.43% | 0.017% |
| 20.00% of scattered documents | λ | 0.9995 | 0.0435 | 0.0958 | 2.43% | 0.017% |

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

_632 lists by direction; 83 s for this distribution._

## Lengths 10× by vector

At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 323 | 0.9972 | 0.0027 | 0.0001 | 0.5423 | 1.5358 | 58.83% | 0.764% | 61.0 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 327 | 0.9977 | 0.0022 | 0.0001 | 0.8950 | 3.1031 | 26.01% | 4.899% | 97.9 + 512 |
| 2a same lists, translated x − c (as FAISS) | 1 | 0.9989 | 0.0011 | 0.0000 | 0.0288 | 0.0695 | 0.22% | 0.014% | 60.8 + 512 |
| 2a + all upgrades | 1 | 0.9989 | 0.0011 | 0.0000 | 0.0272 | 0.0654 | 0.22% | 0.014% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 1 | 0.9986 | 0.0011 | 0.0003 | 0.0284 | 0.0692 | 0.22% | 0.011% | 64.1 + 512 |
| 2b + all upgrades | 1 | 0.9986 | 0.0011 | 0.0003 | 0.0270 | 0.0657 | 0.22% | 0.011% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0283 | 0.0690 | 0.22% | 0.011% | 60.8 + 512 |
| 4a 3 + signed list bounds | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0280 | 0.0690 | 0.22% | 0.011% | 60.9 + 512 |
| 4b 3 + direct product bound | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0273 | 0.0657 | 0.22% | 0.011% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0276 | 0.0687 | 0.22% | 0.011% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0275 | 0.0656 | 0.22% | 0.011% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0273 | 0.0656 | 0.22% | 0.011% | 61.3 + 512 |
| 4 upgraded: all | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0269 | 0.0652 | 0.22% | 0.011% | 61.3 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.5636 | 0.4363 | 0.0001 | 0.0235 | 0.0403 | 0.12% | 0.036% | 61.0 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.5018 | 0.4981 | 0.0001 | 0.1998 | 0.2702 | 2.56% | 1.408% | 97.9 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0484 | 0.0876 | 4.12% | 0.014% | 60.8 + 512 |
| 2a + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0377 | 0.0757 | 1.93% | 0.014% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 0.9997 | 0.0000 | 0.0003 | 0.0483 | 0.0877 | 4.12% | 0.011% | 64.1 + 512 |
| 2b + all upgrades | 8 | 0.9997 | 0.0000 | 0.0003 | 0.0370 | 0.0747 | 1.83% | 0.011% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0482 | 0.0874 | 4.12% | 0.011% | 60.8 + 512 |
| 4a 3 + signed list bounds | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0478 | 0.0873 | 4.12% | 0.011% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0453 | 0.0823 | 4.12% | 0.011% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0387 | 0.0794 | 1.89% | 0.011% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0456 | 0.0825 | 4.12% | 0.011% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0457 | 0.0828 | 4.12% | 0.011% | 61.3 + 512 |
| 4 upgraded: all | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0372 | 0.0751 | 1.89% | 0.011% | 61.3 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.6527 | 0.3472 | 0.0001 | 0.0484 | 0.1221 | 0.86% | 0.177% | 61.0 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.7568 | 0.2431 | 0.0001 | 0.3170 | 0.7444 | 6.66% | 2.752% | 97.9 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1006 | 0.1370 | 13.46% | 0.014% | 60.8 + 512 |
| 2a + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0660 | 0.1035 | 5.78% | 0.014% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 0.9997 | 0.0000 | 0.0003 | 0.1003 | 0.1375 | 13.46% | 0.011% | 64.1 + 512 |
| 2b + all upgrades | 32 | 0.9997 | 0.0000 | 0.0003 | 0.0641 | 0.1016 | 5.35% | 0.011% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 32 | 0.9999 | 0.0000 | 0.0001 | 0.1001 | 0.1376 | 13.46% | 0.011% | 60.8 + 512 |
| 4a 3 + signed list bounds | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0999 | 0.1380 | 13.46% | 0.011% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0927 | 0.1282 | 13.46% | 0.011% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0678 | 0.1082 | 5.54% | 0.011% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0932 | 0.1278 | 13.46% | 0.011% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0939 | 0.1290 | 13.44% | 0.011% | 61.3 + 512 |
| 4 upgraded: all | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0648 | 0.1025 | 5.54% | 0.011% | 61.3 + 512 |

The library's `search_lists`, matched (1 probes): recall 0.9988, p50 0.0285 ms, p99 0.0740 ms, 0.22% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.
The library's `search_lists`, calibrated (4 probes): recall 0.9999, p50 0.0334 ms, p99 0.0786 ms, 1.06% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9988 | 0.4101 | 0.4363 | 1.56% | 0.183% |
| 2.00% of neighbouring documents | λ | 0.9988 | 0.5548 | 0.5948 | 1.47% | 0.183% |
| 2.00% of scattered documents | document | 0.9981 | 0.5586 | 0.5937 | 1.56% | 0.196% |
| 2.00% of scattered documents | λ | 0.9981 | 0.5572 | 0.5925 | 1.48% | 0.196% |
| 5.00% of neighbouring documents | document | 0.9994 | 0.3895 | 0.4289 | 3.66% | 0.205% |
| 5.00% of neighbouring documents | λ | 0.9994 | 0.5909 | 0.6635 | 3.17% | 0.205% |
| 5.00% of scattered documents | document | 0.9987 | 0.6172 | 0.6644 | 3.64% | 0.203% |
| 5.00% of scattered documents | λ | 0.9987 | 0.5895 | 0.6482 | 3.15% | 0.203% |
| 20.00% of neighbouring documents | document | 0.9998 | 0.2664 | 0.5474 | 41.45% | 0.012% |
| 20.00% of neighbouring documents | λ | 0.9998 | 0.1970 | 0.4642 | 22.96% | 0.012% |
| 20.00% of scattered documents | document | 0.9997 | 0.2671 | 0.5110 | 41.42% | 0.012% |
| 20.00% of scattered documents | λ | 0.9997 | 0.1968 | 0.4154 | 22.88% | 0.012% |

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

_632 lists by direction; 105 s for this distribution._

## Lengths 100× by vector

At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 343 | 0.9970 | 0.0029 | 0.0001 | 0.9166 | 2.2250 | 88.12% | 4.111% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 582 | 0.9997 | 0.0002 | 0.0001 | 3.0132 | 15.6818 | 47.18% | 20.748% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0281 | 0.0596 | 0.22% | 0.009% | 60.9 + 512 |
| 2a + all upgrades | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0270 | 0.0550 | 0.22% | 0.009% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0279 | 0.0589 | 0.22% | 0.008% | 64.1 + 512 |
| 2b + all upgrades | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0268 | 0.0564 | 0.22% | 0.008% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0279 | 0.0589 | 0.22% | 0.008% | 60.9 + 512 |
| 4a 3 + signed list bounds | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0275 | 0.0568 | 0.22% | 0.008% | 60.9 + 512 |
| 4b 3 + direct product bound | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0268 | 0.0542 | 0.22% | 0.008% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0275 | 0.0578 | 0.22% | 0.008% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0270 | 0.0550 | 0.22% | 0.008% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0268 | 0.0544 | 0.22% | 0.008% | 61.3 + 512 |
| 4 upgraded: all | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0268 | 0.0549 | 0.22% | 0.008% | 61.3 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.5284 | 0.4715 | 0.0001 | 0.0225 | 0.0362 | 0.06% | 0.039% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.2993 | 0.7007 | 0.0000 | 0.1297 | 0.1379 | 1.09% | 0.882% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0482 | 0.0793 | 4.21% | 0.009% | 60.9 + 512 |
| 2a + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0349 | 0.0630 | 1.24% | 0.009% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0480 | 0.0792 | 4.21% | 0.008% | 64.1 + 512 |
| 2b + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0345 | 0.0625 | 1.18% | 0.008% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0478 | 0.0789 | 4.21% | 0.008% | 60.9 + 512 |
| 4a 3 + signed list bounds | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0475 | 0.0768 | 4.21% | 0.008% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0450 | 0.0724 | 4.21% | 0.008% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0358 | 0.0660 | 1.20% | 0.008% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0453 | 0.0734 | 4.21% | 0.008% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0454 | 0.0734 | 4.19% | 0.008% | 61.3 + 512 |
| 4 upgraded: all | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0346 | 0.0628 | 1.20% | 0.008% | 61.3 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.6052 | 0.3947 | 0.0001 | 0.0552 | 0.0865 | 0.39% | 0.224% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.5031 | 0.4969 | 0.0000 | 0.2986 | 0.3055 | 2.78% | 2.086% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1004 | 0.1288 | 13.50% | 0.009% | 60.9 + 512 |
| 2a + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0573 | 0.0858 | 3.45% | 0.009% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1002 | 0.1292 | 13.50% | 0.008% | 64.1 + 512 |
| 2b + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0562 | 0.0846 | 3.25% | 0.008% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 32 | 1.0000 | 0.0000 | 0.0000 | 0.1002 | 0.1290 | 13.50% | 0.008% | 60.9 + 512 |
| 4a 3 + signed list bounds | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0998 | 0.1276 | 13.50% | 0.008% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0928 | 0.1191 | 13.50% | 0.008% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0582 | 0.0885 | 3.26% | 0.008% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0931 | 0.1197 | 13.50% | 0.008% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0935 | 0.1199 | 13.34% | 0.008% | 61.3 + 512 |
| 4 upgraded: all | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0563 | 0.0845 | 3.26% | 0.008% | 61.3 + 512 |

The library's `search_lists`, matched (1 probes): recall 1.0000, p50 0.0283 ms, p99 0.0614 ms, 0.22% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.
The library's `search_lists`, calibrated (4 probes): recall 1.0000, p50 0.0320 ms, p99 0.0650 ms, 0.70% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9982 | 0.4341 | 0.4572 | 1.64% | 0.148% |
| 2.00% of neighbouring documents | λ | 0.9982 | 0.4547 | 0.4877 | 0.92% | 0.148% |
| 2.00% of scattered documents | document | 0.9985 | 0.5841 | 0.5990 | 1.65% | 0.158% |
| 2.00% of scattered documents | λ | 0.9985 | 0.4585 | 0.4807 | 0.94% | 0.158% |
| 5.00% of neighbouring documents | document | 0.9986 | 0.4215 | 0.4487 | 3.87% | 0.202% |
| 5.00% of neighbouring documents | λ | 0.9986 | 0.4697 | 0.5092 | 1.95% | 0.202% |
| 5.00% of scattered documents | document | 0.9991 | 0.6601 | 0.6920 | 3.88% | 0.201% |
| 5.00% of scattered documents | λ | 0.9991 | 0.4700 | 0.5050 | 1.96% | 0.201% |
| 20.00% of neighbouring documents | document | 0.9998 | 0.5614 | 0.8159 | 68.98% | 0.098% |
| 20.00% of neighbouring documents | λ | 0.9998 | 0.3672 | 0.5732 | 25.94% | 0.098% |
| 20.00% of scattered documents | document | 0.9998 | 0.5548 | 0.8060 | 68.94% | 0.096% |
| 20.00% of scattered documents | λ | 0.9998 | 0.3605 | 0.5714 | 25.72% | 0.096% |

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

_632 lists by direction; 148 s for this distribution._

## Lengths 10× by topic

At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 336 | 0.9975 | 0.0022 | 0.0003 | 1.2409 | 2.4666 | 63.64% | 5.625% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 613 | 0.9975 | 0.0016 | 0.0009 | 3.8740 | 14.6958 | 93.46% | 22.063% | 97.8 + 512 |
| 2a same lists, translated x − c (as FAISS) | 151 | 0.9970 | 0.0027 | 0.0003 | 0.7223 | 1.2317 | 38.36% | 2.141% | 60.8 + 512 |
| 2a + all upgrades | 151 | 0.9970 | 0.0027 | 0.0003 | 0.5974 | 1.0422 | 29.87% | 2.141% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 163 | 0.9970 | 0.0026 | 0.0004 | 0.5592 | 0.9199 | 39.15% | 1.231% | 64.1 + 512 |
| 2b + all upgrades | 163 | 0.9970 | 0.0026 | 0.0004 | 0.4853 | 0.7929 | 33.31% | 1.231% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 164 | 0.9970 | 0.0025 | 0.0005 | 0.5862 | 0.9737 | 39.97% | 1.337% | 60.8 + 512 |
| 4a 3 + signed list bounds | 164 | 0.9970 | 0.0025 | 0.0005 | 0.5887 | 0.9716 | 39.72% | 1.337% | 60.9 + 512 |
| 4b 3 + direct product bound | 164 | 0.9970 | 0.0025 | 0.0005 | 0.5516 | 0.9177 | 39.97% | 1.338% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 164 | 0.9970 | 0.0025 | 0.0005 | 0.5120 | 0.8493 | 29.83% | 1.337% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 164 | 0.9970 | 0.0025 | 0.0005 | 0.5527 | 0.9201 | 39.72% | 1.338% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 164 | 0.9970 | 0.0025 | 0.0005 | 0.5580 | 0.9261 | 39.36% | 1.338% | 61.3 + 512 |
| 4 upgraded: all | 164 | 0.9970 | 0.0025 | 0.0005 | 0.4843 | 0.8105 | 29.83% | 1.338% | 61.3 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.7126 | 0.2872 | 0.0002 | 0.0476 | 0.0788 | 0.38% | 0.239% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.4809 | 0.5188 | 0.0003 | 0.0767 | 0.1194 | 0.53% | 0.382% | 97.8 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 0.4827 | 0.5172 | 0.0001 | 0.1627 | 0.2539 | 4.15% | 0.634% | 60.8 + 512 |
| 2a + all upgrades | 8 | 0.4827 | 0.5172 | 0.0001 | 0.1401 | 0.2258 | 3.62% | 0.634% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 0.4828 | 0.5172 | 0.0000 | 0.1522 | 0.2449 | 4.15% | 0.550% | 64.1 + 512 |
| 2b + all upgrades | 8 | 0.4828 | 0.5172 | 0.0000 | 0.1319 | 0.2160 | 3.68% | 0.550% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1535 | 0.2452 | 4.15% | 0.557% | 60.8 + 512 |
| 4a 3 + signed list bounds | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1535 | 0.2451 | 4.15% | 0.557% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1437 | 0.2295 | 4.15% | 0.557% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1404 | 0.2283 | 3.57% | 0.557% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1438 | 0.2330 | 4.15% | 0.557% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1442 | 0.2319 | 4.15% | 0.557% | 61.3 + 512 |
| 4 upgraded: all | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1332 | 0.2173 | 3.57% | 0.557% | 61.3 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.8157 | 0.1840 | 0.0003 | 0.1500 | 0.2260 | 1.58% | 0.855% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.5956 | 0.4040 | 0.0004 | 0.2125 | 0.2681 | 2.08% | 1.292% | 97.8 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 0.7000 | 0.2997 | 0.0003 | 0.3345 | 0.5330 | 12.25% | 1.252% | 60.8 + 512 |
| 2a + all upgrades | 32 | 0.7000 | 0.2997 | 0.0003 | 0.2715 | 0.4349 | 10.01% | 1.253% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 0.7002 | 0.2997 | 0.0001 | 0.2764 | 0.4605 | 12.25% | 0.939% | 64.1 + 512 |
| 2b + all upgrades | 32 | 0.7002 | 0.2997 | 0.0001 | 0.2347 | 0.3834 | 10.59% | 0.939% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 32 | 0.6999 | 0.2997 | 0.0004 | 0.2885 | 0.4755 | 12.25% | 0.992% | 60.8 + 512 |
| 4a 3 + signed list bounds | 32 | 0.6999 | 0.2997 | 0.0004 | 0.2895 | 0.4748 | 12.25% | 0.992% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 0.6999 | 0.2997 | 0.0004 | 0.2698 | 0.4497 | 12.25% | 0.992% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 0.6999 | 0.2997 | 0.0004 | 0.2554 | 0.4191 | 9.77% | 0.992% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 32 | 0.6999 | 0.2997 | 0.0004 | 0.2705 | 0.4468 | 12.25% | 0.992% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 0.6999 | 0.2997 | 0.0004 | 0.2715 | 0.4474 | 12.25% | 0.992% | 61.3 + 512 |
| 4 upgraded: all | 32 | 0.6999 | 0.2997 | 0.0004 | 0.2391 | 0.3954 | 9.77% | 0.992% | 61.3 + 512 |

The library's `search_lists`, matched (164 probes): recall 0.9970, p50 0.5170 ms, p99 0.8815 ms, 29.83% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.
The library's `search_lists`, calibrated (192 probes): recall 0.9995, p50 0.5564 ms, p99 0.9352 ms, 33.18% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9981 | 0.2580 | 0.2736 | 1.00% | 0.186% |
| 2.00% of neighbouring documents | λ | 0.9981 | 0.3395 | 0.3638 | 0.95% | 0.186% |
| 2.00% of scattered documents | document | 0.9970 | 0.3399 | 0.3546 | 1.03% | 0.190% |
| 2.00% of scattered documents | λ | 0.9970 | 0.3370 | 0.3567 | 0.98% | 0.190% |
| 5.00% of neighbouring documents | document | 0.9972 | 0.2518 | 0.2778 | 2.31% | 0.232% |
| 5.00% of neighbouring documents | λ | 0.9972 | 0.3679 | 0.4206 | 2.01% | 0.232% |
| 5.00% of scattered documents | document | 0.9968 | 0.3861 | 0.4253 | 2.30% | 0.233% |
| 5.00% of scattered documents | λ | 0.9968 | 0.3682 | 0.4188 | 1.98% | 0.233% |
| 20.00% of neighbouring documents | document | 0.9993 | 0.6232 | 0.9286 | 41.17% | 0.455% |
| 20.00% of neighbouring documents | λ | 0.9993 | 0.5807 | 0.9009 | 31.81% | 0.455% |
| 20.00% of scattered documents | document | 0.9989 | 0.6436 | 0.9760 | 41.20% | 0.462% |
| 20.00% of scattered documents | λ | 0.9989 | 0.5842 | 0.9023 | 31.84% | 0.462% |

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

_632 lists by direction; 268 s for this distribution._

## Lengths 100× by topic

At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 328 | 0.9974 | 0.0023 | 0.0003 | 1.4651 | 2.5876 | 58.76% | 7.947% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 612 | 0.9970 | 0.0016 | 0.0014 | 4.6958 | 5.4982 | 42.68% | 22.671% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 92 | 0.9972 | 0.0025 | 0.0003 | 0.5225 | 0.7599 | 25.15% | 1.881% | 60.9 + 512 |
| 2a + all upgrades | 92 | 0.9972 | 0.0025 | 0.0003 | 0.3869 | 0.5634 | 14.58% | 1.881% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 92 | 0.9974 | 0.0025 | 0.0001 | 0.3710 | 0.5560 | 24.81% | 1.020% | 64.1 + 512 |
| 2b + all upgrades | 92 | 0.9974 | 0.0025 | 0.0001 | 0.2960 | 0.4381 | 18.82% | 1.020% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 92 | 0.9973 | 0.0025 | 0.0002 | 0.3932 | 0.5807 | 25.01% | 1.136% | 60.9 + 512 |
| 4a 3 + signed list bounds | 92 | 0.9973 | 0.0025 | 0.0002 | 0.3930 | 0.5826 | 24.93% | 1.136% | 60.9 + 512 |
| 4b 3 + direct product bound | 92 | 0.9973 | 0.0025 | 0.0002 | 0.3676 | 0.5439 | 25.01% | 1.137% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 92 | 0.9973 | 0.0025 | 0.0002 | 0.3050 | 0.4491 | 13.93% | 1.136% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 92 | 0.9973 | 0.0025 | 0.0002 | 0.3676 | 0.5448 | 24.93% | 1.137% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 92 | 0.9973 | 0.0025 | 0.0002 | 0.3688 | 0.5488 | 24.57% | 1.137% | 61.3 + 512 |
| 4 upgraded: all | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2884 | 0.4260 | 13.93% | 1.137% | 61.3 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.7046 | 0.2952 | 0.0002 | 0.0350 | 0.0574 | 0.20% | 0.156% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.3583 | 0.6413 | 0.0004 | 0.0819 | 0.0915 | 0.49% | 0.437% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 0.3765 | 0.6234 | 0.0001 | 0.1139 | 0.1763 | 3.44% | 0.520% | 60.9 + 512 |
| 2a + all upgrades | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0927 | 0.1451 | 2.16% | 0.520% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 0.3766 | 0.6234 | 0.0000 | 0.1044 | 0.1682 | 3.44% | 0.432% | 64.1 + 512 |
| 2b + all upgrades | 8 | 0.3766 | 0.6234 | 0.0000 | 0.0886 | 0.1443 | 2.94% | 0.432% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 8 | 0.3765 | 0.6234 | 0.0001 | 0.1064 | 0.1669 | 3.44% | 0.443% | 60.9 + 512 |
| 4a 3 + signed list bounds | 8 | 0.3765 | 0.6234 | 0.0001 | 0.1060 | 0.1669 | 3.44% | 0.443% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0993 | 0.1574 | 3.44% | 0.443% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0911 | 0.1461 | 2.10% | 0.443% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0993 | 0.1571 | 3.44% | 0.443% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0992 | 0.1575 | 3.44% | 0.443% | 61.3 + 512 |
| 4 upgraded: all | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0868 | 0.1399 | 2.10% | 0.443% | 61.3 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.8994 | 0.1003 | 0.0003 | 0.1069 | 0.1636 | 0.91% | 0.676% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.5345 | 0.4651 | 0.0004 | 0.1866 | 0.2020 | 1.44% | 1.183% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 0.7572 | 0.2425 | 0.0003 | 0.2781 | 0.4006 | 11.49% | 1.191% | 60.9 + 512 |
| 2a + all upgrades | 32 | 0.7572 | 0.2425 | 0.0003 | 0.2033 | 0.2890 | 6.72% | 1.192% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 0.7574 | 0.2425 | 0.0001 | 0.2198 | 0.3402 | 11.47% | 0.818% | 64.1 + 512 |
| 2b + all upgrades | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1783 | 0.2664 | 9.18% | 0.818% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 32 | 0.7574 | 0.2425 | 0.0001 | 0.2331 | 0.3478 | 11.48% | 0.897% | 60.9 + 512 |
| 4a 3 + signed list bounds | 32 | 0.7574 | 0.2425 | 0.0001 | 0.2338 | 0.3498 | 11.48% | 0.897% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 0.7574 | 0.2425 | 0.0001 | 0.2167 | 0.3241 | 11.48% | 0.897% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1843 | 0.2702 | 6.49% | 0.897% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 32 | 0.7574 | 0.2425 | 0.0001 | 0.2171 | 0.3260 | 11.48% | 0.897% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 0.7574 | 0.2425 | 0.0001 | 0.2176 | 0.3246 | 11.46% | 0.897% | 61.3 + 512 |
| 4 upgraded: all | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1740 | 0.2570 | 6.49% | 0.897% | 61.3 + 512 |

The library's `search_lists`, matched (92 probes): recall 0.9973, p50 0.3117 ms, p99 0.4675 ms, 13.93% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.
The library's `search_lists`, calibrated (192 probes): recall 0.9998, p50 0.4319 ms, p99 0.6149 ms, 24.74% of codes scanned; the same results, codes scanned and reranks as variant 4 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9994 | 0.2207 | 0.2295 | 0.87% | 0.138% |
| 2.00% of neighbouring documents | λ | 0.9994 | 0.2527 | 0.2679 | 0.63% | 0.138% |
| 2.00% of scattered documents | document | 0.9991 | 0.2926 | 0.3029 | 0.89% | 0.137% |
| 2.00% of scattered documents | λ | 0.9991 | 0.2519 | 0.2661 | 0.63% | 0.137% |
| 5.00% of neighbouring documents | document | 0.9998 | 0.2344 | 0.2495 | 2.09% | 0.190% |
| 5.00% of neighbouring documents | λ | 0.9998 | 0.2895 | 0.3160 | 1.42% | 0.190% |
| 5.00% of scattered documents | document | 0.9999 | 0.3486 | 0.3706 | 2.09% | 0.192% |
| 5.00% of scattered documents | λ | 0.9999 | 0.2895 | 0.3155 | 1.40% | 0.192% |
| 20.00% of neighbouring documents | document | 0.9996 | 0.5480 | 0.7110 | 37.83% | 0.401% |
| 20.00% of neighbouring documents | λ | 0.9996 | 0.4494 | 0.5934 | 23.11% | 0.401% |
| 20.00% of scattered documents | document | 0.9998 | 0.5589 | 0.7365 | 37.89% | 0.400% |
| 20.00% of scattered documents | λ | 0.9998 | 0.4468 | 0.5873 | 23.15% | 0.400% |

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

_632 lists by direction; 199 s for this distribution._

