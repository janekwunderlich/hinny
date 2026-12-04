200000 vectors × 256 dimensions, 1000 topics, 1000 queries, the 10 greatest products. One thread, in memory; a query's time is the median of 7 rounds. aarch64 macos.

## Lengths as generated

Bounds, orders and clusterings, at the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it):

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 1 | 0.9977 | 1.0 | 0.0 | 1.0 | 0.00% | 0.23% | 0.061% | 0.0252 | 0.0616 | 61.34 | 0.51 |
| fused, stops early | 1 | 0.9977 | 1.0 | 0.0 | 1.0 | 0.00% | 0.23% | 0.061% | 0.0261 | 0.0617 | 61.35 | 0.51 |
| fused + 1 axes | 1 | 0.9977 | 1.0 | 0.0 | 1.0 | 0.00% | 0.23% | 0.061% | 0.0265 | 0.0625 | 61.59 | 0.54 |
| fused + 2 axes | 1 | 0.9977 | 1.0 | 0.0 | 1.0 | 0.00% | 0.23% | 0.061% | 0.0268 | 0.0655 | 61.76 | 0.54 |
| fused + 4 axes | 1 | 0.9977 | 1.0 | 0.0 | 1.0 | 0.00% | 0.23% | 0.061% | 0.0268 | 0.0639 | 61.88 | 0.54 |
| fused + 4 axes, by upper bound | 37 | 0.9980 | 37.0 | 0.3 | 36.7 | 0.00% | 15.06% | 0.858% | 0.1706 | 0.4627 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 0 deviations | 46 | 0.9970 | 46.0 | 0.2 | 45.8 | 0.00% | 5.97% | 0.071% | 0.0768 | 0.1556 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 2 | 12 | 0.9977 | 12.0 | 0.0 | 12.0 | 0.00% | 2.08% | 0.064% | 0.0395 | 0.0784 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 3 | 5 | 0.9977 | 5.0 | 0.0 | 5.0 | 0.00% | 1.04% | 0.063% | 0.0311 | 0.0674 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 4 (the library's) | 3 | 0.9971 | 3.0 | 0.0 | 3.0 | 0.00% | 0.71% | 0.062% | 0.0286 | 0.0653 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 6 | 2 | 0.9985 | 2.0 | 0.0 | 2.0 | 0.00% | 0.54% | 0.062% | 0.0274 | 0.0633 | 61.88 | 0.54 |
| fused + 4 axes, clustered even, 16 rounds | 1 | 0.9977 | 1.0 | 0.0 | 1.0 | 0.00% | 0.23% | 0.061% | 0.0257 | 0.0621 | 61.88 | 0.75 |
| the same, by optimistic, 4 | 3 | 0.9971 | 3.0 | 0.0 | 3.0 | 0.00% | 0.71% | 0.062% | 0.0292 | 0.0660 | 61.88 | 0.75 |
| fused + 4 axes, clustered by length² to the mean, 8 | 1 | 0.9998 | 1.0 | 0.0 | 1.0 | 0.00% | 0.23% | 0.062% | 0.0261 | 0.0538 | 61.84 | 0.71 |
| the same, by optimistic, 4 | 2 | 0.9978 | 2.0 | 0.0 | 2.0 | 0.00% | 0.47% | 0.063% | 0.0273 | 0.0553 | 61.84 | 0.71 |
| fused + 4 axes, clustered by length² to the mean, 16 | 1 | 0.9998 | 1.0 | 0.0 | 1.0 | 0.00% | 0.23% | 0.062% | 0.0257 | 0.0540 | 61.84 | 0.86 |
| the same, by optimistic, 4 | 2 | 0.9978 | 2.0 | 0.0 | 2.0 | 0.00% | 0.47% | 0.063% | 0.0278 | 0.0552 | 61.84 | 0.86 |
| fused + 4 axes, clustered by length² to the axis, 8 | 9 | 0.9974 | 9.0 | 0.0 | 9.0 | 0.00% | 27.75% | 0.080% | 0.1060 | 0.3822 | 61.41 | 0.77 |
| the same, by optimistic, 4 | 31 | 0.9973 | 31.0 | 0.1 | 30.9 | 0.00% | 29.16% | 0.114% | 0.1360 | 0.3646 | 61.41 | 0.77 |
| fused + 4 axes, clustered by length² to the axis, 16 | 8 | 0.9974 | 8.0 | 0.0 | 8.0 | 0.00% | 27.08% | 0.082% | 0.1094 | 0.3496 | 61.41 | 0.83 |
| the same, by optimistic, 4 | 34 | 0.9974 | 34.0 | 0.1 | 33.9 | 0.00% | 34.11% | 0.114% | 0.1556 | 0.3608 | 61.41 | 0.83 |

At 32 probes:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 13.90% | 0.061% | 0.0821 | 0.1185 | 61.34 | 0.51 |
| fused, stops early | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 13.90% | 0.061% | 0.0810 | 0.1183 | 61.35 | 0.51 |
| fused + 1 axes | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 13.90% | 0.061% | 0.0815 | 0.1174 | 61.59 | 0.54 |
| fused + 2 axes | 32 | 1.0000 | 32.0 | 0.1 | 31.9 | 0.00% | 13.87% | 0.061% | 0.0820 | 0.1185 | 61.76 | 0.54 |
| fused + 4 axes | 32 | 1.0000 | 32.0 | 0.1 | 31.9 | 0.00% | 13.82% | 0.061% | 0.0836 | 0.1221 | 61.88 | 0.54 |
| fused + 4 axes, by upper bound | 32 | 0.9900 | 32.0 | 0.2 | 31.8 | 0.00% | 13.53% | 0.856% | 0.1612 | 0.4256 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 0 deviations | 32 | 0.9953 | 32.0 | 0.1 | 31.9 | 0.00% | 4.08% | 0.071% | 0.0599 | 0.1143 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 2 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 5.70% | 0.065% | 0.0671 | 0.1062 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 3 | 32 | 1.0000 | 32.0 | 0.1 | 31.9 | 0.00% | 6.89% | 0.063% | 0.0716 | 0.1124 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 4 (the library's) | 32 | 1.0000 | 32.0 | 0.1 | 31.9 | 0.00% | 8.14% | 0.063% | 0.0748 | 0.1161 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 6 | 32 | 1.0000 | 32.0 | 0.1 | 31.9 | 0.00% | 10.27% | 0.062% | 0.0805 | 0.1222 | 61.88 | 0.54 |
| fused + 4 axes, clustered even, 16 rounds | 32 | 1.0000 | 32.0 | 0.1 | 31.9 | 0.00% | 13.82% | 0.061% | 0.0927 | 0.1347 | 61.88 | 0.75 |
| the same, by optimistic, 4 | 32 | 1.0000 | 32.0 | 0.1 | 31.9 | 0.00% | 8.14% | 0.063% | 0.0825 | 0.1314 | 61.88 | 0.75 |
| fused + 4 axes, clustered by length² to the mean, 8 | 32 | 0.9998 | 32.0 | 0.1 | 31.9 | 0.00% | 14.39% | 0.062% | 0.1008 | 0.1359 | 61.84 | 0.71 |
| the same, by optimistic, 4 | 32 | 0.9998 | 32.0 | 0.1 | 31.9 | 0.00% | 8.12% | 0.063% | 0.0852 | 0.1215 | 61.84 | 0.71 |
| fused + 4 axes, clustered by length² to the mean, 16 | 32 | 0.9998 | 32.0 | 0.1 | 31.9 | 0.00% | 14.38% | 0.062% | 0.0973 | 0.1340 | 61.84 | 0.86 |
| the same, by optimistic, 4 | 32 | 0.9998 | 32.0 | 0.1 | 31.9 | 0.00% | 8.12% | 0.063% | 0.0770 | 0.1150 | 61.84 | 0.86 |
| fused + 4 axes, clustered by length² to the axis, 8 | 32 | 0.9998 | 32.0 | 0.3 | 31.7 | 0.00% | 40.69% | 0.080% | 0.1948 | 0.5107 | 61.41 | 0.77 |
| the same, by optimistic, 4 | 32 | 0.9976 | 32.0 | 0.1 | 31.9 | 0.00% | 30.25% | 0.114% | 0.1635 | 0.4231 | 61.41 | 0.77 |
| fused + 4 axes, clustered by length² to the axis, 16 | 32 | 0.9998 | 32.0 | 0.4 | 31.6 | 0.00% | 41.16% | 0.082% | 0.1795 | 0.4475 | 61.41 | 0.83 |
| the same, by optimistic, 4 | 32 | 0.9966 | 32.0 | 0.1 | 31.9 | 0.00% | 32.23% | 0.113% | 0.1607 | 0.3852 | 61.41 | 0.83 |

At every list:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 632 | 1.0000 | 632.0 | 132.5 | 499.5 | 0.00% | 81.54% | 0.061% | 0.5663 | 0.7619 | 61.34 | 0.51 |
| fused, stops early | 632 | 1.0000 | 549.1 | 49.6 | 499.5 | 99.30% | 81.54% | 0.061% | 0.5381 | 0.7429 | 61.35 | 0.51 |
| fused + 1 axes | 632 | 1.0000 | 549.1 | 71.6 | 477.5 | 99.30% | 76.44% | 0.061% | 0.5218 | 0.7112 | 61.59 | 0.54 |
| fused + 2 axes | 632 | 1.0000 | 549.1 | 75.0 | 474.1 | 99.30% | 75.10% | 0.061% | 0.5264 | 0.7586 | 61.76 | 0.54 |
| fused + 4 axes | 632 | 1.0000 | 549.1 | 75.3 | 473.8 | 99.30% | 74.87% | 0.061% | 0.5403 | 0.7382 | 61.88 | 0.54 |
| fused + 4 axes, by upper bound | 632 | 1.0000 | 499.5 | 25.7 | 473.8 | 99.60% | 74.87% | 0.858% | 0.6912 | 1.1559 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 0 deviations | 632 | 1.0000 | 616.2 | 142.4 | 473.8 | 98.90% | 74.87% | 0.072% | 0.5429 | 0.7802 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 2 | 632 | 1.0000 | 591.1 | 117.3 | 473.8 | 99.40% | 74.87% | 0.065% | 0.5169 | 0.6906 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 3 | 632 | 1.0000 | 575.5 | 101.7 | 473.8 | 99.40% | 74.87% | 0.063% | 0.5268 | 0.8005 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 4 (the library's) | 632 | 1.0000 | 560.6 | 86.8 | 473.8 | 99.40% | 74.87% | 0.063% | 0.5373 | 0.8081 | 61.88 | 0.54 |
| fused + 4 axes, by optimistic, 6 | 632 | 1.0000 | 536.5 | 62.7 | 473.8 | 99.60% | 74.87% | 0.062% | 0.6273 | 0.9322 | 61.88 | 0.54 |
| fused + 4 axes, clustered even, 16 rounds | 632 | 1.0000 | 549.1 | 75.3 | 473.8 | 99.30% | 74.87% | 0.061% | 0.6259 | 0.9149 | 61.88 | 0.75 |
| the same, by optimistic, 4 | 632 | 1.0000 | 560.6 | 86.8 | 473.8 | 99.40% | 74.87% | 0.063% | 0.6070 | 0.8609 | 61.88 | 0.75 |
| fused + 4 axes, clustered by length² to the mean, 8 | 632 | 0.9998 | 548.8 | 77.4 | 471.4 | 99.70% | 74.65% | 0.062% | 0.5958 | 0.8577 | 61.84 | 0.71 |
| the same, by optimistic, 4 | 632 | 0.9998 | 562.1 | 90.6 | 471.4 | 99.80% | 74.65% | 0.063% | 0.5630 | 0.7900 | 61.84 | 0.71 |
| fused + 4 axes, clustered by length² to the mean, 16 | 632 | 0.9998 | 548.8 | 77.4 | 471.4 | 99.70% | 74.64% | 0.062% | 0.5518 | 0.7496 | 61.84 | 0.86 |
| the same, by optimistic, 4 | 632 | 0.9998 | 562.1 | 90.6 | 471.4 | 99.80% | 74.64% | 0.063% | 0.5508 | 0.7609 | 61.84 | 0.86 |
| fused + 4 axes, clustered by length² to the axis, 8 | 632 | 0.9998 | 516.3 | 84.0 | 432.2 | 99.90% | 73.37% | 0.080% | 0.5917 | 0.9878 | 61.41 | 0.77 |
| the same, by optimistic, 4 | 632 | 0.9998 | 498.4 | 66.2 | 432.2 | 100.00% | 73.37% | 0.114% | 0.5363 | 0.9009 | 61.41 | 0.77 |
| fused + 4 axes, clustered by length² to the axis, 16 | 632 | 0.9998 | 514.8 | 84.1 | 430.7 | 99.90% | 73.17% | 0.082% | 0.5248 | 0.9033 | 61.41 | 0.83 |
| the same, by optimistic, 4 | 632 | 0.9998 | 498.3 | 67.6 | 430.7 | 100.00% | 73.17% | 0.114% | 0.5057 | 0.8052 | 61.41 | 0.83 |

Stopped early or by axes, every query found what it did without, at 1, 32 and every probe. The axes took 0.029 s of the build.

The library's lists at a budget calibrated with:

| Calibrated with | Probes | Recall@10 | Codes scanned | p50 ms | p99 ms |
| :--- | ---: | ---: | ---: | ---: | ---: |
| the segment's own vectors (the default) | 4 | 0.9950 | 0.98% | 0.0424 | 0.0943 |
| half of the queries, held apart | 2 | 0.9926 | 0.48% | 0.0389 | 0.0915 |


At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 212 | 0.9976 | 0.0023 | 0.0001 | 0.2672 | 0.7831 | 27.94% | 0.352% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 4 | 0.9977 | 0.0020 | 0.0003 | 0.0625 | 0.1542 | 4.00% | 0.065% | 97.7 + 512 |
| 2a same lists, translated x − c (as FAISS) | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0282 | 0.0685 | 0.23% | 0.087% | 60.9 + 512 |
| 2a + all upgrades | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0267 | 0.0639 | 0.23% | 0.087% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0265 | 0.0650 | 0.23% | 0.060% | 64.1 + 512 |
| 2b + all upgrades | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0268 | 0.0655 | 0.23% | 0.060% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0273 | 0.0691 | 0.23% | 0.061% | 60.9 + 512 |
| 4a 3 + signed list bounds | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0270 | 0.0662 | 0.23% | 0.061% | 60.9 + 512 |
| 4b 3 + direct product bound | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0261 | 0.0635 | 0.23% | 0.061% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0267 | 0.0671 | 0.23% | 0.061% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0274 | 0.0662 | 0.23% | 0.061% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0270 | 0.0656 | 0.23% | 0.061% | 61.3 + 512 |
| 4 upgraded: all | 1 | 0.9977 | 0.0023 | 0.0000 | 0.0267 | 0.0658 | 0.23% | 0.061% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 3 | 0.9971 | 0.0029 | 0.0000 | 0.0312 | 0.0705 | 0.71% | 0.062% | 61.9 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.8119 | 0.1880 | 0.0001 | 0.0327 | 0.0755 | 0.84% | 0.134% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.9992 | 0.0005 | 0.0003 | 0.0874 | 0.1687 | 8.32% | 0.065% | 97.7 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0453 | 0.0825 | 4.72% | 0.088% | 60.9 + 512 |
| 2a + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0425 | 0.0776 | 4.72% | 0.088% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0430 | 0.0808 | 4.72% | 0.060% | 64.1 + 512 |
| 2b + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0413 | 0.0768 | 4.72% | 0.060% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0428 | 0.0798 | 4.72% | 0.061% | 60.9 + 512 |
| 4a 3 + signed list bounds | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0437 | 0.0815 | 4.72% | 0.061% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0421 | 0.0790 | 4.72% | 0.061% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0440 | 0.0826 | 4.72% | 0.061% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0420 | 0.0785 | 4.72% | 0.061% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0424 | 0.0791 | 4.72% | 0.061% | 61.3 + 512 |
| 4 upgraded: all | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0423 | 0.0797 | 4.72% | 0.061% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0369 | 0.0749 | 1.98% | 0.063% | 61.9 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.8859 | 0.1140 | 0.0001 | 0.0600 | 0.2145 | 3.18% | 0.235% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.9997 | 0.0000 | 0.0003 | 0.2146 | 0.3346 | 25.12% | 0.065% | 97.7 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0932 | 0.1407 | 13.90% | 0.088% | 60.9 + 512 |
| 2a + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0893 | 0.1308 | 13.90% | 0.088% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0926 | 0.1376 | 13.90% | 0.060% | 64.1 + 512 |
| 2b + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0891 | 0.1320 | 13.90% | 0.060% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0941 | 0.1421 | 13.90% | 0.061% | 60.9 + 512 |
| 4a 3 + signed list bounds | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0894 | 0.1288 | 13.90% | 0.061% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0836 | 0.1235 | 13.90% | 0.061% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0898 | 0.1296 | 13.90% | 0.061% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0865 | 0.1319 | 13.90% | 0.061% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0831 | 0.1202 | 13.90% | 0.061% | 61.3 + 512 |
| 4 upgraded: all | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0821 | 0.1194 | 13.90% | 0.061% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0715 | 0.1133 | 8.14% | 0.063% | 61.9 + 512 |

The library's `search_lists`, matched (3 probes): recall 0.9971, p50 0.0286 ms, p99 0.0672 ms, 0.71% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.
The library's `search_lists`, calibrated (4 probes): recall 0.9975, p50 0.0301 ms, p99 0.0691 ms, 0.97% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9970 | 0.3253 | 0.4400 | 1.33% | 0.357% |
| 2.00% of neighbouring documents | λ | 0.9994 | 0.4307 | 0.5588 | 1.26% | 0.292% |
| 2.00% of scattered documents | document | 0.9974 | 0.3973 | 0.5076 | 1.36% | 0.369% |
| 2.00% of scattered documents | λ | 0.9989 | 0.3772 | 0.4613 | 1.28% | 0.304% |
| 5.00% of neighbouring documents | document | 0.9937 | 0.1803 | 0.2915 | 2.81% | 0.208% |
| 5.00% of neighbouring documents | λ | 0.9994 | 0.3032 | 0.4360 | 2.50% | 0.165% |
| 5.00% of scattered documents | document | 0.9921 | 0.3275 | 0.4693 | 2.82% | 0.204% |
| 5.00% of scattered documents | λ | 0.9996 | 0.3410 | 0.4984 | 2.49% | 0.163% |
| 20.00% of neighbouring documents | document | 0.9994 | 0.0400 | 0.0752 | 2.44% | 0.017% |
| 20.00% of neighbouring documents | λ | 0.9969 | 0.0318 | 0.0698 | 0.97% | 0.017% |
| 20.00% of scattered documents | document | 0.9995 | 0.0420 | 0.0793 | 2.43% | 0.017% |
| 20.00% of scattered documents | λ | 0.9973 | 0.0319 | 0.0674 | 0.97% | 0.017% |

The query's part across the centroid, quantized (variant 4's codes, 3 lists scanned whole, paired: the same queries, lists and codes):

| Query | ε | Pairs under their bound's true value | Of true neighbours | RMS error | Recall@10 | Reranked a query |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| exact float | 1.9 | 2.7688% | 1.7904% | 0.04691 | 0.9937 | 78.0 |
| 4 bits, to the nearest | 1.9 | 2.9763% | 1.8704% | 0.04769 | 0.9933 | 78.0 |
| 4 bits, at random | 1.9 | 3.1670% | 2.2304% | 0.04842 | 0.9921 | 77.9 |
| exact float | 2.5 | 0.5757% | 0.3601% | 0.04691 | 0.9991 | 102.5 |
| 4 bits, to the nearest | 2.5 | 0.6472% | 0.3601% | 0.04769 | 0.9988 | 102.5 |
| 4 bits, at random | 2.5 | 0.7210% | 0.3801% | 0.04842 | 0.9988 | 102.2 |
| exact float | 3 | 0.1189% | 0.0500% | 0.04691 | 0.9998 | 121.8 |
| 4 bits, to the nearest | 3 | 0.1424% | 0.0700% | 0.04769 | 0.9998 | 121.7 |
| 4 bits, at random | 3 | 0.1633% | 0.1200% | 0.04842 | 0.9995 | 121.3 |

_632 lists by direction; 67 s for this distribution._

## Lengths 10× by vector

Bounds, orders and clusterings, at the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it):

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 1 | 0.9988 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.011% | 0.0220 | 0.0523 | 61.28 | 0.50 |
| fused, stops early | 1 | 0.9988 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.011% | 0.0231 | 0.0510 | 61.29 | 0.50 |
| fused + 1 axes | 1 | 0.9988 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.011% | 0.0221 | 0.0523 | 61.54 | 0.53 |
| fused + 2 axes | 1 | 0.9988 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.011% | 0.0222 | 0.0513 | 61.90 | 0.53 |
| fused + 4 axes | 1 | 0.9988 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.011% | 0.0222 | 0.0507 | 62.39 | 0.53 |
| fused + 4 axes, by upper bound | 62 | 0.9978 | 62.0 | 0.1 | 61.9 | 0.00% | 10.25% | 0.261% | 0.1118 | 0.2990 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 0 deviations | 20 | 0.9979 | 20.0 | 0.0 | 20.0 | 0.00% | 0.81% | 0.013% | 0.0326 | 0.0563 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 2 | 4 | 0.9979 | 4.0 | 0.0 | 4.0 | 0.00% | 0.37% | 0.011% | 0.0244 | 0.0436 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 3 | 3 | 0.9989 | 3.0 | 0.0 | 3.0 | 0.00% | 0.35% | 0.011% | 0.0235 | 0.0501 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 4 (the library's) | 2 | 0.9989 | 2.0 | 0.0 | 2.0 | 0.00% | 0.31% | 0.011% | 0.0224 | 0.0489 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 6 | 2 | 0.9989 | 2.0 | 0.0 | 2.0 | 0.00% | 0.34% | 0.011% | 0.0224 | 0.0495 | 62.39 | 0.53 |
| fused + 4 axes, clustered even, 16 rounds | 1 | 0.9988 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.011% | 0.0215 | 0.0498 | 62.39 | 0.70 |
| the same, by optimistic, 4 | 2 | 0.9999 | 2.0 | 0.0 | 2.0 | 0.00% | 0.31% | 0.011% | 0.0223 | 0.0492 | 62.39 | 0.70 |
| fused + 4 axes, clustered by length² to the mean, 8 | 2 | 0.9987 | 2.0 | 0.0 | 2.0 | 0.00% | 0.87% | 0.011% | 0.0242 | 0.0578 | 62.72 | 0.63 |
| the same, by optimistic, 4 | 6 | 0.9978 | 6.0 | 0.0 | 6.0 | 0.00% | 0.71% | 0.012% | 0.0255 | 0.0492 | 62.72 | 0.63 |
| fused + 4 axes, clustered by length² to the mean, 16 | 2 | 0.9991 | 2.0 | 0.0 | 2.0 | 0.00% | 0.78% | 0.011% | 0.0238 | 0.0581 | 62.72 | 0.74 |
| the same, by optimistic, 4 | 4 | 0.9976 | 4.0 | 0.0 | 4.0 | 0.00% | 0.51% | 0.011% | 0.0245 | 0.0425 | 62.72 | 0.74 |
| fused + 4 axes, clustered by length² to the axis, 8 | 7 | 0.9974 | 7.0 | 0.0 | 7.0 | 0.00% | 24.34% | 0.021% | 0.0911 | 0.4690 | 62.26 | 0.66 |
| the same, by optimistic, 4 | 29 | 0.9980 | 29.0 | 0.0 | 29.0 | 0.00% | 26.07% | 0.040% | 0.1110 | 0.4268 | 62.26 | 0.66 |
| fused + 4 axes, clustered by length² to the axis, 16 | 6 | 0.9987 | 6.0 | 0.0 | 6.0 | 0.00% | 22.79% | 0.026% | 0.0862 | 0.4323 | 62.21 | 0.73 |
| the same, by optimistic, 4 | 29 | 0.9984 | 29.0 | 0.0 | 29.0 | 0.00% | 26.64% | 0.038% | 0.1145 | 0.3945 | 62.21 | 0.73 |

At 32 probes:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 5.54% | 0.011% | 0.0492 | 0.0784 | 61.28 | 0.50 |
| fused, stops early | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 5.54% | 0.011% | 0.0487 | 0.0754 | 61.29 | 0.50 |
| fused + 1 axes | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 5.54% | 0.011% | 0.0478 | 0.0754 | 61.54 | 0.53 |
| fused + 2 axes | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 5.54% | 0.011% | 0.0480 | 0.0784 | 61.90 | 0.53 |
| fused + 4 axes | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 5.53% | 0.011% | 0.0472 | 0.0732 | 62.39 | 0.53 |
| fused + 4 axes, by upper bound | 32 | 0.9738 | 32.0 | 0.0 | 32.0 | 0.00% | 6.63% | 0.256% | 0.0828 | 0.2057 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 0 deviations | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 1.23% | 0.013% | 0.0385 | 0.0589 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 2 | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 1.97% | 0.011% | 0.0388 | 0.0600 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 3 | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 2.52% | 0.011% | 0.0416 | 0.0660 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 4 (the library's) | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 3.08% | 0.011% | 0.0426 | 0.0696 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 6 | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 4.09% | 0.011% | 0.0441 | 0.0700 | 62.39 | 0.53 |
| fused + 4 axes, clustered even, 16 rounds | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 5.51% | 0.011% | 0.0470 | 0.0733 | 62.39 | 0.70 |
| the same, by optimistic, 4 | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 3.07% | 0.011% | 0.0425 | 0.0684 | 62.39 | 0.70 |
| fused + 4 axes, clustered by length² to the mean, 8 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 5.92% | 0.011% | 0.0489 | 0.0840 | 62.72 | 0.63 |
| the same, by optimistic, 4 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 3.31% | 0.012% | 0.0438 | 0.0741 | 62.72 | 0.63 |
| fused + 4 axes, clustered by length² to the mean, 16 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 5.60% | 0.011% | 0.0484 | 0.0853 | 62.72 | 0.74 |
| the same, by optimistic, 4 | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 3.22% | 0.011% | 0.0442 | 0.0706 | 62.72 | 0.74 |
| fused + 4 axes, clustered by length² to the axis, 8 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 29.58% | 0.021% | 0.1202 | 0.5041 | 62.26 | 0.66 |
| the same, by optimistic, 4 | 32 | 0.9996 | 32.0 | 0.0 | 32.0 | 0.00% | 27.56% | 0.040% | 0.1195 | 0.4425 | 62.26 | 0.66 |
| fused + 4 axes, clustered by length² to the axis, 16 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 30.34% | 0.026% | 0.1266 | 0.4750 | 62.21 | 0.73 |
| the same, by optimistic, 4 | 32 | 0.9994 | 32.0 | 0.0 | 32.0 | 0.00% | 27.85% | 0.038% | 0.1243 | 0.3872 | 62.21 | 0.73 |

At every list:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 632 | 0.9999 | 632.0 | 8.2 | 623.8 | 0.00% | 26.71% | 0.011% | 0.3431 | 0.4405 | 61.28 | 0.50 |
| fused, stops early | 632 | 0.9999 | 631.4 | 7.6 | 623.8 | 21.70% | 26.71% | 0.011% | 0.3152 | 0.4045 | 61.29 | 0.50 |
| fused + 1 axes | 632 | 0.9999 | 631.4 | 8.3 | 623.1 | 21.70% | 26.66% | 0.011% | 0.3187 | 0.4081 | 61.54 | 0.53 |
| fused + 2 axes | 632 | 0.9999 | 631.4 | 8.7 | 622.7 | 21.70% | 26.63% | 0.011% | 0.3314 | 0.4287 | 61.90 | 0.53 |
| fused + 4 axes | 632 | 0.9999 | 631.4 | 9.0 | 622.4 | 21.70% | 26.59% | 0.011% | 0.3265 | 0.4053 | 62.39 | 0.53 |
| fused + 4 axes, by upper bound | 632 | 0.9999 | 623.8 | 1.3 | 622.4 | 100.00% | 27.89% | 0.261% | 0.3683 | 0.5930 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 0 deviations | 632 | 0.9999 | 631.8 | 9.3 | 622.4 | 6.20% | 26.60% | 0.013% | 0.3260 | 0.4067 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 2 | 632 | 0.9999 | 629.2 | 6.7 | 622.4 | 98.90% | 26.59% | 0.011% | 0.3364 | 0.4321 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 3 | 632 | 0.9999 | 628.3 | 5.9 | 622.4 | 100.00% | 26.59% | 0.011% | 0.3348 | 0.4379 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 4 (the library's) | 632 | 0.9999 | 627.5 | 5.1 | 622.4 | 100.00% | 26.59% | 0.011% | 0.3400 | 0.4248 | 62.39 | 0.53 |
| fused + 4 axes, by optimistic, 6 | 632 | 0.9999 | 626.2 | 3.8 | 622.4 | 100.00% | 26.59% | 0.011% | 0.3347 | 0.4221 | 62.39 | 0.53 |
| fused + 4 axes, clustered even, 16 rounds | 632 | 0.9999 | 631.4 | 9.0 | 622.4 | 21.70% | 26.55% | 0.011% | 0.3546 | 0.4657 | 62.39 | 0.70 |
| the same, by optimistic, 4 | 632 | 0.9999 | 627.5 | 5.1 | 622.4 | 100.00% | 26.55% | 0.011% | 0.3842 | 0.4892 | 62.39 | 0.70 |
| fused + 4 axes, clustered by length² to the mean, 8 | 632 | 1.0000 | 631.6 | 8.9 | 622.7 | 24.10% | 28.68% | 0.011% | 0.3564 | 0.4845 | 62.72 | 0.63 |
| the same, by optimistic, 4 | 632 | 1.0000 | 627.8 | 5.1 | 622.7 | 84.70% | 28.69% | 0.012% | 0.3535 | 0.4710 | 62.72 | 0.63 |
| fused + 4 axes, clustered by length² to the mean, 16 | 632 | 1.0000 | 631.6 | 8.9 | 622.7 | 24.10% | 28.30% | 0.011% | 0.3641 | 0.4881 | 62.72 | 0.74 |
| the same, by optimistic, 4 | 632 | 1.0000 | 627.8 | 5.1 | 622.7 | 84.70% | 28.31% | 0.011% | 0.3711 | 0.4880 | 62.72 | 0.74 |
| fused + 4 axes, clustered by length² to the axis, 8 | 632 | 1.0000 | 629.6 | 21.7 | 607.9 | 93.20% | 41.43% | 0.021% | 0.4225 | 0.9038 | 62.26 | 0.66 |
| the same, by optimistic, 4 | 632 | 1.0000 | 616.9 | 9.0 | 607.9 | 100.00% | 41.59% | 0.040% | 0.4062 | 0.7654 | 62.26 | 0.66 |
| fused + 4 axes, clustered by length² to the axis, 16 | 632 | 1.0000 | 629.1 | 21.3 | 607.8 | 96.10% | 41.35% | 0.026% | 0.3962 | 0.8085 | 62.21 | 0.73 |
| the same, by optimistic, 4 | 632 | 1.0000 | 616.6 | 8.8 | 607.8 | 100.00% | 41.46% | 0.038% | 0.3718 | 0.6749 | 62.21 | 0.73 |

Stopped early or by axes, every query found what it did without, at 1, 32 and every probe. The axes took 0.026 s of the build.

The library's lists at a budget calibrated with:

| Calibrated with | Probes | Recall@10 | Codes scanned | p50 ms | p99 ms |
| :--- | ---: | ---: | ---: | ---: | ---: |
| the segment's own vectors (the default) | 4 | 1.0000 | 0.50% | 0.0373 | 0.0805 |
| half of the queries, held apart | 1 | 0.9920 | 0.23% | 0.0337 | 0.0827 |


At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 323 | 0.9972 | 0.0027 | 0.0001 | 0.3850 | 1.0900 | 58.83% | 0.764% | 61.0 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 327 | 0.9977 | 0.0022 | 0.0001 | 0.6197 | 2.2368 | 26.00% | 4.912% | 97.9 + 512 |
| 2a same lists, translated x − c (as FAISS) | 1 | 0.9989 | 0.0011 | 0.0000 | 0.0211 | 0.0498 | 0.22% | 0.014% | 60.8 + 512 |
| 2a + all upgrades | 1 | 0.9989 | 0.0011 | 0.0000 | 0.0207 | 0.0481 | 0.22% | 0.014% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 1 | 0.9986 | 0.0011 | 0.0003 | 0.0211 | 0.0500 | 0.22% | 0.011% | 64.1 + 512 |
| 2b + all upgrades | 1 | 0.9986 | 0.0011 | 0.0003 | 0.0206 | 0.0482 | 0.22% | 0.011% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0210 | 0.0502 | 0.22% | 0.011% | 60.8 + 512 |
| 4a 3 + signed list bounds | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0212 | 0.0515 | 0.22% | 0.011% | 60.9 + 512 |
| 4b 3 + direct product bound | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0208 | 0.0483 | 0.22% | 0.011% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0209 | 0.0499 | 0.22% | 0.011% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0208 | 0.0495 | 0.22% | 0.011% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0210 | 0.0490 | 0.22% | 0.011% | 61.3 + 512 |
| 4 upgraded: all | 1 | 0.9988 | 0.0011 | 0.0001 | 0.0206 | 0.0489 | 0.22% | 0.011% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 2 | 0.9989 | 0.0010 | 0.0001 | 0.0226 | 0.0492 | 0.31% | 0.011% | 62.4 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.5636 | 0.4363 | 0.0001 | 0.0164 | 0.0288 | 0.12% | 0.036% | 61.0 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.4889 | 0.5110 | 0.0001 | 0.1479 | 0.2062 | 2.53% | 1.395% | 97.9 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0366 | 0.0643 | 4.12% | 0.014% | 60.8 + 512 |
| 2a + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0288 | 0.0562 | 1.93% | 0.014% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 0.9997 | 0.0000 | 0.0003 | 0.0362 | 0.0648 | 4.12% | 0.011% | 64.1 + 512 |
| 2b + all upgrades | 8 | 0.9997 | 0.0000 | 0.0003 | 0.0282 | 0.0555 | 1.83% | 0.011% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0367 | 0.0649 | 4.12% | 0.011% | 60.8 + 512 |
| 4a 3 + signed list bounds | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0365 | 0.0651 | 4.12% | 0.011% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0353 | 0.0630 | 4.12% | 0.011% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0300 | 0.0600 | 1.89% | 0.011% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0355 | 0.0629 | 4.12% | 0.011% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0355 | 0.0627 | 4.12% | 0.011% | 61.3 + 512 |
| 4 upgraded: all | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0287 | 0.0568 | 1.89% | 0.011% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 8 | 0.9999 | 0.0000 | 0.0001 | 0.0275 | 0.0558 | 0.86% | 0.011% | 62.4 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.6527 | 0.3472 | 0.0001 | 0.0373 | 0.0986 | 0.86% | 0.177% | 61.0 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.7472 | 0.2527 | 0.0001 | 0.2389 | 0.5885 | 6.95% | 2.871% | 97.9 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0767 | 0.1041 | 13.46% | 0.014% | 60.8 + 512 |
| 2a + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0503 | 0.0783 | 5.78% | 0.014% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 0.9997 | 0.0000 | 0.0003 | 0.0761 | 0.1047 | 13.46% | 0.011% | 64.1 + 512 |
| 2b + all upgrades | 32 | 0.9997 | 0.0000 | 0.0003 | 0.0478 | 0.0755 | 5.35% | 0.011% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0747 | 0.1052 | 13.46% | 0.011% | 60.8 + 512 |
| 4a 3 + signed list bounds | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0757 | 0.1071 | 13.46% | 0.011% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0726 | 0.1004 | 13.46% | 0.011% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0550 | 0.0887 | 5.54% | 0.011% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0741 | 0.1012 | 13.46% | 0.011% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0733 | 0.1012 | 13.44% | 0.011% | 61.3 + 512 |
| 4 upgraded: all | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0504 | 0.0792 | 5.54% | 0.011% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 32 | 0.9999 | 0.0000 | 0.0001 | 0.0437 | 0.0719 | 3.08% | 0.011% | 62.4 + 512 |

The library's `search_lists`, matched (2 probes): recall 0.9989, p50 0.0225 ms, p99 0.0517 ms, 0.31% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.
The library's `search_lists`, calibrated (4 probes): recall 0.9999, p50 0.0237 ms, p99 0.0532 ms, 0.49% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9988 | 0.2638 | 0.3119 | 1.56% | 0.183% |
| 2.00% of neighbouring documents | λ | 0.9987 | 0.3490 | 0.4608 | 1.45% | 0.150% |
| 2.00% of scattered documents | document | 0.9981 | 0.3727 | 0.4507 | 1.56% | 0.196% |
| 2.00% of scattered documents | λ | 0.9981 | 0.3518 | 0.4173 | 1.46% | 0.152% |
| 5.00% of neighbouring documents | document | 0.9994 | 0.2573 | 0.3141 | 3.65% | 0.205% |
| 5.00% of neighbouring documents | λ | 0.9994 | 0.3631 | 0.4410 | 3.12% | 0.169% |
| 5.00% of scattered documents | document | 0.9987 | 0.4130 | 0.4985 | 3.63% | 0.202% |
| 5.00% of scattered documents | λ | 0.9986 | 0.3732 | 0.4413 | 3.09% | 0.162% |
| 20.00% of neighbouring documents | document | 0.9995 | 0.0952 | 0.3936 | 19.95% | 0.010% |
| 20.00% of neighbouring documents | λ | 1.0000 | 0.0597 | 0.2918 | 7.59% | 0.010% |
| 20.00% of scattered documents | document | 0.9989 | 0.0973 | 0.3782 | 19.71% | 0.011% |
| 20.00% of scattered documents | λ | 0.9999 | 0.0601 | 0.2478 | 7.59% | 0.010% |

The query's part across the centroid, quantized (variant 4's codes, 2 lists scanned whole, paired: the same queries, lists and codes):

| Query | ε | Pairs under their bound's true value | Of true neighbours | RMS error | Recall@10 | Reranked a query |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| exact float | 1.9 | 2.7136% | 2.0700% | 0.04656 | 0.9982 | 17.2 |
| 4 bits, to the nearest | 1.9 | 2.9276% | 2.3300% | 0.04735 | 0.9977 | 17.3 |
| 4 bits, at random | 1.9 | 3.1224% | 2.4400% | 0.04808 | 0.9976 | 17.3 |
| exact float | 2.5 | 0.5574% | 0.4400% | 0.04656 | 0.9996 | 19.5 |
| 4 bits, to the nearest | 2.5 | 0.6249% | 0.4600% | 0.04735 | 0.9996 | 19.5 |
| 4 bits, at random | 2.5 | 0.7031% | 0.5100% | 0.04808 | 0.9995 | 19.5 |
| exact float | 3 | 0.1108% | 0.0900% | 0.04656 | 1.0000 | 21.4 |
| 4 bits, to the nearest | 3 | 0.1337% | 0.1200% | 0.04735 | 0.9999 | 21.4 |
| 4 bits, at random | 3 | 0.1583% | 0.1500% | 0.04808 | 1.0000 | 21.4 |

_632 lists by direction; 75 s for this distribution._

## Lengths 100× by vector

Bounds, orders and clusterings, at the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it):

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 1 | 1.0000 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.008% | 0.0317 | 0.0660 | 61.33 | 0.63 |
| fused, stops early | 1 | 1.0000 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.008% | 0.0349 | 0.0691 | 61.34 | 0.63 |
| fused + 1 axes | 1 | 1.0000 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.008% | 0.0347 | 0.0716 | 61.63 | 0.66 |
| fused + 2 axes | 1 | 1.0000 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.008% | 0.0347 | 0.0688 | 62.19 | 0.66 |
| fused + 4 axes | 1 | 1.0000 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.008% | 0.0325 | 0.0644 | 62.90 | 0.66 |
| fused + 4 axes, by upper bound | 73 | 0.9970 | 73.0 | 0.0 | 73.0 | 0.00% | 6.65% | 0.173% | 0.1308 | 0.2832 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 0 deviations | 12 | 0.9970 | 12.0 | 0.0 | 12.0 | 0.00% | 0.44% | 0.009% | 0.0400 | 0.0697 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 2 | 2 | 0.9970 | 2.0 | 0.0 | 2.0 | 0.00% | 0.25% | 0.008% | 0.0305 | 0.0617 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 3 | 2 | 0.9990 | 2.0 | 0.0 | 2.0 | 0.00% | 0.26% | 0.008% | 0.0302 | 0.0618 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 4 (the library's) | 1 | 0.9980 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.008% | 0.0292 | 0.0622 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 6 | 1 | 1.0000 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.008% | 0.0289 | 0.0597 | 62.90 | 0.66 |
| fused + 4 axes, clustered even, 16 rounds | 1 | 1.0000 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.008% | 0.0290 | 0.0592 | 62.90 | 0.75 |
| the same, by optimistic, 4 | 1 | 0.9980 | 1.0 | 0.0 | 1.0 | 0.00% | 0.22% | 0.008% | 0.0291 | 0.0600 | 62.90 | 0.75 |
| fused + 4 axes, clustered by length² to the mean, 8 | 3 | 0.9973 | 3.0 | 0.0 | 3.0 | 0.00% | 1.78% | 0.009% | 0.0353 | 0.1657 | 63.20 | 0.68 |
| the same, by optimistic, 4 | 21 | 0.9970 | 21.0 | 0.0 | 21.0 | 0.00% | 1.77% | 0.010% | 0.0485 | 0.1542 | 63.20 | 0.68 |
| fused + 4 axes, clustered by length² to the mean, 16 | 3 | 0.9982 | 3.0 | 0.0 | 3.0 | 0.00% | 1.79% | 0.009% | 0.0373 | 0.1774 | 63.20 | 0.74 |
| the same, by optimistic, 4 | 18 | 0.9972 | 18.0 | 0.0 | 18.0 | 0.00% | 1.53% | 0.009% | 0.0464 | 0.1760 | 63.20 | 0.74 |
| fused + 4 axes, clustered by length² to the axis, 8 | 6 | 0.9984 | 6.0 | 0.0 | 6.0 | 0.00% | 17.72% | 0.021% | 0.1005 | 0.5475 | 62.95 | 0.63 |
| the same, by optimistic, 4 | 28 | 0.9972 | 28.0 | 0.0 | 28.0 | 0.00% | 18.36% | 0.026% | 0.1124 | 0.4892 | 62.95 | 0.63 |
| fused + 4 axes, clustered by length² to the axis, 16 | 6 | 0.9977 | 6.0 | 0.0 | 6.0 | 0.00% | 18.73% | 0.031% | 0.0968 | 0.6013 | 62.95 | 0.73 |
| the same, by optimistic, 4 | 27 | 0.9978 | 27.0 | 0.0 | 27.0 | 0.00% | 19.41% | 0.030% | 0.1096 | 0.5380 | 62.95 | 0.73 |

At 32 probes:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 3.26% | 0.008% | 0.0508 | 0.0823 | 61.33 | 0.63 |
| fused, stops early | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 3.26% | 0.008% | 0.0513 | 0.0854 | 61.34 | 0.63 |
| fused + 1 axes | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 3.26% | 0.008% | 0.0531 | 0.0843 | 61.63 | 0.66 |
| fused + 2 axes | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 3.26% | 0.008% | 0.0509 | 0.0822 | 62.19 | 0.66 |
| fused + 4 axes | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 3.26% | 0.008% | 0.0517 | 0.0870 | 62.90 | 0.66 |
| fused + 4 axes, by upper bound | 32 | 0.9550 | 32.0 | 0.0 | 32.0 | 0.00% | 4.12% | 0.168% | 0.0730 | 0.1732 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 0 deviations | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 0.91% | 0.009% | 0.0477 | 0.0745 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 2 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 1.30% | 0.008% | 0.0418 | 0.0682 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 3 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 1.60% | 0.008% | 0.0433 | 0.0693 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 4 (the library's) | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 1.89% | 0.008% | 0.0442 | 0.0727 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 6 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 2.47% | 0.008% | 0.0449 | 0.0703 | 62.90 | 0.66 |
| fused + 4 axes, clustered even, 16 rounds | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 3.26% | 0.008% | 0.0478 | 0.0762 | 62.90 | 0.75 |
| the same, by optimistic, 4 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 1.89% | 0.008% | 0.0430 | 0.0690 | 62.90 | 0.75 |
| fused + 4 axes, clustered by length² to the mean, 8 | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 4.87% | 0.009% | 0.0505 | 0.1612 | 63.20 | 0.68 |
| the same, by optimistic, 4 | 32 | 0.9981 | 32.0 | 0.0 | 32.0 | 0.00% | 2.59% | 0.010% | 0.0460 | 0.1365 | 63.20 | 0.68 |
| fused + 4 axes, clustered by length² to the mean, 16 | 32 | 0.9999 | 32.0 | 0.0 | 32.0 | 0.00% | 4.81% | 0.009% | 0.0499 | 0.1700 | 63.20 | 0.74 |
| the same, by optimistic, 4 | 32 | 0.9983 | 32.0 | 0.0 | 32.0 | 0.00% | 2.57% | 0.010% | 0.0449 | 0.1413 | 63.20 | 0.74 |
| fused + 4 axes, clustered by length² to the axis, 8 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 20.62% | 0.021% | 0.1158 | 0.5413 | 62.95 | 0.63 |
| the same, by optimistic, 4 | 32 | 0.9996 | 32.0 | 0.0 | 32.0 | 0.00% | 19.28% | 0.026% | 0.1142 | 0.4922 | 62.95 | 0.63 |
| fused + 4 axes, clustered by length² to the axis, 16 | 32 | 1.0000 | 32.0 | 0.0 | 32.0 | 0.00% | 21.17% | 0.031% | 0.1123 | 0.6176 | 62.95 | 0.73 |
| the same, by optimistic, 4 | 32 | 0.9998 | 32.0 | 0.0 | 32.0 | 0.00% | 20.11% | 0.030% | 0.1273 | 0.5579 | 62.95 | 0.73 |

At every list:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 632 | 1.0000 | 632.0 | 2.7 | 629.3 | 0.00% | 18.49% | 0.008% | 0.3568 | 0.6158 | 61.33 | 0.63 |
| fused, stops early | 632 | 1.0000 | 631.9 | 2.5 | 629.3 | 11.70% | 18.49% | 0.008% | 0.3221 | 0.5738 | 61.34 | 0.63 |
| fused + 1 axes | 632 | 1.0000 | 631.9 | 2.6 | 629.3 | 11.70% | 18.48% | 0.008% | 0.3073 | 0.5857 | 61.63 | 0.66 |
| fused + 2 axes | 632 | 1.0000 | 631.9 | 2.7 | 629.2 | 11.70% | 18.48% | 0.008% | 0.3133 | 0.5560 | 62.19 | 0.66 |
| fused + 4 axes | 632 | 1.0000 | 631.9 | 2.8 | 629.1 | 11.70% | 18.46% | 0.008% | 0.3065 | 0.5945 | 62.90 | 0.66 |
| fused + 4 axes, by upper bound | 632 | 1.0000 | 629.4 | 0.3 | 629.1 | 99.20% | 19.38% | 0.173% | 0.3399 | 0.6338 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 0 deviations | 632 | 1.0000 | 631.9 | 2.8 | 629.1 | 10.40% | 18.46% | 0.009% | 0.3217 | 0.5708 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 2 | 632 | 1.0000 | 630.0 | 0.9 | 629.1 | 79.10% | 18.46% | 0.008% | 0.3242 | 0.5636 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 3 | 632 | 1.0000 | 629.8 | 0.8 | 629.1 | 86.70% | 18.46% | 0.008% | 0.3557 | 0.5897 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 4 (the library's) | 632 | 1.0000 | 629.7 | 0.6 | 629.1 | 92.90% | 18.46% | 0.008% | 0.3623 | 0.5584 | 62.90 | 0.66 |
| fused + 4 axes, by optimistic, 6 | 632 | 1.0000 | 629.6 | 0.5 | 629.1 | 98.40% | 18.46% | 0.008% | 0.3637 | 0.5618 | 62.90 | 0.66 |
| fused + 4 axes, clustered even, 16 rounds | 632 | 1.0000 | 631.9 | 2.8 | 629.1 | 11.70% | 18.46% | 0.008% | 0.3581 | 0.5724 | 62.90 | 0.75 |
| the same, by optimistic, 4 | 632 | 1.0000 | 629.7 | 0.6 | 629.1 | 92.90% | 18.46% | 0.008% | 0.4055 | 0.6174 | 62.90 | 0.75 |
| fused + 4 axes, clustered by length² to the mean, 8 | 632 | 0.9999 | 631.7 | 4.4 | 627.4 | 23.90% | 21.06% | 0.009% | 0.4567 | 0.6384 | 63.20 | 0.68 |
| the same, by optimistic, 4 | 632 | 0.9999 | 629.2 | 1.9 | 627.4 | 67.60% | 21.06% | 0.010% | 0.4348 | 0.5990 | 63.20 | 0.68 |
| fused + 4 axes, clustered by length² to the mean, 16 | 632 | 0.9999 | 631.7 | 4.4 | 627.4 | 23.80% | 20.93% | 0.009% | 0.3964 | 0.6439 | 63.20 | 0.74 |
| the same, by optimistic, 4 | 632 | 0.9999 | 629.2 | 1.9 | 627.4 | 67.60% | 20.92% | 0.010% | 0.3911 | 0.5954 | 63.20 | 0.74 |
| fused + 4 axes, clustered by length² to the axis, 8 | 632 | 1.0000 | 627.5 | 18.2 | 609.3 | 98.40% | 30.49% | 0.021% | 0.4260 | 0.8994 | 62.95 | 0.63 |
| the same, by optimistic, 4 | 632 | 1.0000 | 615.2 | 5.8 | 609.3 | 100.00% | 30.25% | 0.026% | 0.4829 | 0.9834 | 62.95 | 0.63 |
| fused + 4 axes, clustered by length² to the axis, 16 | 632 | 1.0000 | 627.5 | 18.2 | 609.3 | 98.30% | 30.63% | 0.031% | 0.4763 | 1.0328 | 62.95 | 0.73 |
| the same, by optimistic, 4 | 632 | 1.0000 | 615.1 | 5.8 | 609.3 | 100.00% | 30.34% | 0.030% | 0.4750 | 0.9899 | 62.95 | 0.73 |

Stopped early or by axes, every query found what it did without, at 1, 32 and every probe. The axes took 0.034 s of the build.

The library's lists at a budget calibrated with:

| Calibrated with | Probes | Recall@10 | Codes scanned | p50 ms | p99 ms |
| :--- | ---: | ---: | ---: | ---: | ---: |
| the segment's own vectors (the default) | 4 | 1.0000 | 0.38% | 0.0371 | 0.0689 |
| half of the queries, held apart | 2 | 1.0000 | 0.28% | 0.0344 | 0.0693 |


At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 343 | 0.9970 | 0.0029 | 0.0001 | 0.5722 | 1.4484 | 88.12% | 4.111% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 582 | 0.9997 | 0.0002 | 0.0001 | 1.7481 | 7.1064 | 47.19% | 20.752% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0190 | 0.0385 | 0.22% | 0.009% | 60.9 + 512 |
| 2a + all upgrades | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0186 | 0.0371 | 0.22% | 0.009% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0190 | 0.0384 | 0.22% | 0.008% | 64.1 + 512 |
| 2b + all upgrades | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0185 | 0.0372 | 0.22% | 0.008% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0190 | 0.0394 | 0.22% | 0.008% | 60.9 + 512 |
| 4a 3 + signed list bounds | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0190 | 0.0390 | 0.22% | 0.008% | 60.9 + 512 |
| 4b 3 + direct product bound | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0187 | 0.0372 | 0.22% | 0.008% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0190 | 0.0389 | 0.22% | 0.008% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0188 | 0.0373 | 0.22% | 0.008% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0188 | 0.0370 | 0.22% | 0.008% | 61.3 + 512 |
| 4 upgraded: all | 1 | 1.0000 | 0.0000 | 0.0000 | 0.0186 | 0.0378 | 0.22% | 0.008% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 1 | 0.9980 | 0.0020 | 0.0000 | 0.0196 | 0.0386 | 0.22% | 0.008% | 62.9 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.5284 | 0.4715 | 0.0001 | 0.0143 | 0.0245 | 0.06% | 0.039% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.3051 | 0.6949 | 0.0000 | 0.0861 | 0.0985 | 1.09% | 0.887% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0330 | 0.0533 | 4.21% | 0.009% | 60.9 + 512 |
| 2a + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0239 | 0.0439 | 1.24% | 0.009% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0333 | 0.0535 | 4.21% | 0.008% | 64.1 + 512 |
| 2b + all upgrades | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0239 | 0.0441 | 1.18% | 0.008% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0326 | 0.0525 | 4.21% | 0.008% | 60.9 + 512 |
| 4a 3 + signed list bounds | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0329 | 0.0525 | 4.21% | 0.008% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0315 | 0.0507 | 4.21% | 0.008% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0246 | 0.0458 | 1.20% | 0.008% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0310 | 0.0500 | 4.21% | 0.008% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0310 | 0.0498 | 4.19% | 0.008% | 61.3 + 512 |
| 4 upgraded: all | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0238 | 0.0430 | 1.20% | 0.008% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 8 | 1.0000 | 0.0000 | 0.0000 | 0.0231 | 0.0425 | 0.60% | 0.008% | 62.9 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.6052 | 0.3947 | 0.0001 | 0.0368 | 0.0599 | 0.39% | 0.224% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.5003 | 0.4997 | 0.0000 | 0.1883 | 0.1990 | 2.77% | 2.079% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0661 | 0.0867 | 13.50% | 0.009% | 60.9 + 512 |
| 2a + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0376 | 0.0575 | 3.45% | 0.009% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0665 | 0.0860 | 13.50% | 0.008% | 64.1 + 512 |
| 2b + all upgrades | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0373 | 0.0575 | 3.25% | 0.008% | 64.6 + 512 |
| 3 original orthogonal x = λc + r | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0662 | 0.0861 | 13.50% | 0.008% | 60.9 + 512 |
| 4a 3 + signed list bounds | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0664 | 0.0870 | 13.50% | 0.008% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0630 | 0.0825 | 13.50% | 0.008% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0393 | 0.0602 | 3.26% | 0.008% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0638 | 0.0830 | 13.50% | 0.008% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0640 | 0.0837 | 13.34% | 0.008% | 61.3 + 512 |
| 4 upgraded: all | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0380 | 0.0573 | 3.26% | 0.008% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 32 | 1.0000 | 0.0000 | 0.0000 | 0.0349 | 0.0545 | 1.89% | 0.008% | 62.9 + 512 |

The library's `search_lists`, matched (1 probes): recall 0.9980, p50 0.0190 ms, p99 0.0384 ms, 0.22% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.
The library's `search_lists`, calibrated (4 probes): recall 1.0000, p50 0.0207 ms, p99 0.0407 ms, 0.38% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9997 | 0.2846 | 0.3049 | 1.74% | 0.150% |
| 2.00% of neighbouring documents | λ | 0.9986 | 0.2835 | 0.3168 | 0.94% | 0.122% |
| 2.00% of scattered documents | document | 0.9996 | 0.3828 | 0.4103 | 1.75% | 0.160% |
| 2.00% of scattered documents | λ | 0.9975 | 0.2868 | 0.3167 | 0.94% | 0.125% |
| 5.00% of neighbouring documents | document | 0.9988 | 0.2657 | 0.2950 | 3.91% | 0.202% |
| 5.00% of neighbouring documents | λ | 0.9988 | 0.2812 | 0.3159 | 1.91% | 0.163% |
| 5.00% of scattered documents | document | 0.9991 | 0.4160 | 0.4557 | 3.92% | 0.202% |
| 5.00% of scattered documents | λ | 0.9994 | 0.2927 | 0.3425 | 1.90% | 0.156% |
| 20.00% of neighbouring documents | document | 0.9997 | 0.3738 | 0.5420 | 68.47% | 0.098% |
| 20.00% of neighbouring documents | λ | 0.9995 | 0.2250 | 0.3455 | 25.45% | 0.085% |
| 20.00% of scattered documents | document | 0.9998 | 0.3562 | 0.5200 | 68.42% | 0.096% |
| 20.00% of scattered documents | λ | 0.9996 | 0.2201 | 0.3382 | 25.21% | 0.083% |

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

_632 lists by direction; 96 s for this distribution._

## Lengths 10× by topic

Bounds, orders and clusterings, at the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it):

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 164 | 0.9970 | 164.0 | 6.0 | 158.0 | 0.00% | 29.83% | 1.338% | 0.4124 | 0.7092 | 61.25 | 0.66 |
| fused, stops early | 164 | 0.9970 | 163.6 | 5.7 | 158.0 | 1.20% | 29.83% | 1.338% | 0.3799 | 0.6265 | 61.27 | 0.66 |
| fused + 1 axes | 164 | 0.9970 | 163.6 | 14.2 | 149.5 | 1.20% | 28.77% | 1.338% | 0.3692 | 0.6190 | 61.60 | 0.69 |
| fused + 2 axes | 164 | 0.9970 | 163.6 | 14.6 | 149.0 | 1.20% | 28.66% | 1.338% | 0.3726 | 0.6182 | 61.66 | 0.69 |
| fused + 4 axes | 164 | 0.9970 | 163.6 | 14.6 | 149.0 | 1.20% | 28.62% | 1.338% | 0.3586 | 0.5952 | 61.78 | 0.69 |
| fused + 4 axes, by upper bound | 366 | 0.9970 | 312.2 | 14.7 | 297.4 | 39.90% | 47.24% | 1.815% | 0.5616 | 0.7880 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 0 deviations | 439 | 0.9972 | 439.0 | 205.0 | 234.0 | 0.00% | 36.21% | 0.751% | 0.3565 | 0.6924 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 2 | 72 | 0.9970 | 72.0 | 3.0 | 69.0 | 0.00% | 13.28% | 0.679% | 0.1605 | 0.3570 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 3 | 86 | 0.9973 | 86.0 | 3.2 | 82.8 | 0.10% | 16.48% | 0.755% | 0.1812 | 0.4019 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 4 (the library's) | 139 | 0.9976 | 138.6 | 8.2 | 130.4 | 1.30% | 23.97% | 0.855% | 0.2563 | 0.5196 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 6 | 208 | 0.9971 | 203.7 | 15.0 | 188.7 | 8.10% | 32.03% | 1.037% | 0.3565 | 0.6244 | 61.78 | 0.69 |
| fused + 4 axes, clustered even, 16 rounds | 164 | 0.9970 | 163.6 | 14.6 | 149.0 | 1.20% | 28.61% | 1.335% | 0.3604 | 0.6050 | 61.77 | 0.72 |
| the same, by optimistic, 4 | 139 | 0.9976 | 138.6 | 8.2 | 130.4 | 1.30% | 23.96% | 0.855% | 0.2467 | 0.4775 | 61.77 | 0.72 |
| fused + 4 axes, clustered by length² to the mean, 8 | 93 | 0.9975 | 92.8 | 4.1 | 88.7 | 0.60% | 29.19% | 0.509% | 0.2219 | 0.6642 | 61.48 | 0.71 |
| the same, by optimistic, 4 | 233 | 0.9970 | 230.2 | 14.5 | 215.7 | 3.00% | 29.82% | 0.397% | 0.2736 | 0.4232 | 61.48 | 0.71 |
| fused + 4 axes, clustered by length² to the mean, 16 | 94 | 0.9972 | 93.8 | 4.0 | 89.8 | 0.60% | 28.72% | 0.396% | 0.2164 | 1.1522 | 61.48 | 0.74 |
| the same, by optimistic, 4 | 243 | 0.9979 | 239.9 | 15.7 | 224.2 | 3.10% | 30.22% | 0.398% | 0.2771 | 0.4375 | 61.48 | 0.74 |
| fused + 4 axes, clustered by length² to the axis, 8 | 56 | 0.9970 | 55.9 | 0.9 | 55.0 | 0.30% | 44.01% | 0.753% | 1.4639 | 2.0125 | 61.42 | 0.68 |
| the same, by optimistic, 4 | 137 | 0.9970 | 136.4 | 4.9 | 131.5 | 0.90% | 44.79% | 0.402% | 0.3088 | 0.4465 | 61.42 | 0.68 |
| fused + 4 axes, clustered by length² to the axis, 16 | 57 | 0.9974 | 56.9 | 0.9 | 56.0 | 0.30% | 46.13% | 0.721% | 1.4681 | 2.0067 | 61.42 | 0.79 |
| the same, by optimistic, 4 | 141 | 0.9975 | 140.4 | 5.3 | 135.1 | 1.00% | 48.99% | 0.403% | 0.3142 | 0.4515 | 61.42 | 0.79 |

At 32 probes:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 32 | 0.6999 | 32.0 | 0.0 | 32.0 | 0.00% | 9.77% | 0.992% | 0.1867 | 0.3109 | 61.25 | 0.66 |
| fused, stops early | 32 | 0.6999 | 32.0 | 0.0 | 32.0 | 0.00% | 9.77% | 0.992% | 0.1881 | 0.3258 | 61.27 | 0.66 |
| fused + 1 axes | 32 | 0.6999 | 32.0 | 0.4 | 31.6 | 0.00% | 9.72% | 0.992% | 0.1889 | 0.3222 | 61.60 | 0.69 |
| fused + 2 axes | 32 | 0.6999 | 32.0 | 0.5 | 31.5 | 0.00% | 9.70% | 0.992% | 0.1898 | 0.3171 | 61.66 | 0.69 |
| fused + 4 axes | 32 | 0.6999 | 32.0 | 0.5 | 31.5 | 0.00% | 9.68% | 0.992% | 0.1855 | 0.3075 | 61.78 | 0.69 |
| fused + 4 axes, by upper bound | 32 | 0.4415 | 32.0 | 0.4 | 31.6 | 0.00% | 9.01% | 1.233% | 0.1947 | 0.2820 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 0 deviations | 32 | 0.9168 | 32.0 | 2.8 | 29.2 | 0.00% | 3.89% | 0.349% | 0.0738 | 0.1541 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 2 | 32 | 0.9674 | 32.0 | 0.7 | 31.3 | 0.00% | 5.93% | 0.492% | 0.0948 | 0.2034 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 3 | 32 | 0.9640 | 32.0 | 0.5 | 31.5 | 0.00% | 6.76% | 0.551% | 0.1059 | 0.2232 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 4 (the library's) | 32 | 0.9368 | 32.0 | 0.4 | 31.6 | 0.00% | 7.31% | 0.606% | 0.1148 | 0.2225 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 6 | 32 | 0.8282 | 32.0 | 0.3 | 31.7 | 0.00% | 7.84% | 0.723% | 0.1306 | 0.2436 | 61.78 | 0.69 |
| fused + 4 axes, clustered even, 16 rounds | 32 | 0.6991 | 32.0 | 0.5 | 31.5 | 0.00% | 9.67% | 0.989% | 0.1822 | 0.2991 | 61.77 | 0.72 |
| the same, by optimistic, 4 | 32 | 0.9371 | 32.0 | 0.4 | 31.6 | 0.00% | 7.29% | 0.607% | 0.1124 | 0.2223 | 61.77 | 0.72 |
| fused + 4 axes, clustered by length² to the mean, 8 | 32 | 0.9635 | 32.0 | 0.9 | 31.1 | 0.20% | 18.50% | 0.422% | 0.1359 | 0.5378 | 61.48 | 0.71 |
| the same, by optimistic, 4 | 32 | 0.9266 | 32.0 | 0.3 | 31.7 | 0.20% | 2.11% | 0.276% | 0.0640 | 0.1103 | 61.48 | 0.71 |
| fused + 4 axes, clustered by length² to the mean, 16 | 32 | 0.9732 | 32.0 | 0.9 | 31.1 | 0.20% | 18.20% | 0.309% | 0.1286 | 1.0310 | 61.48 | 0.74 |
| the same, by optimistic, 4 | 32 | 0.9244 | 32.0 | 0.3 | 31.7 | 0.20% | 1.98% | 0.275% | 0.0620 | 0.1051 | 61.48 | 0.74 |
| fused + 4 axes, clustered by length² to the axis, 8 | 32 | 0.9872 | 32.0 | 0.3 | 31.6 | 0.20% | 42.45% | 0.702% | 1.3816 | 2.0206 | 61.42 | 0.68 |
| the same, by optimistic, 4 | 32 | 0.9067 | 31.9 | 0.3 | 31.7 | 0.20% | 4.22% | 0.276% | 0.0707 | 0.1935 | 61.42 | 0.68 |
| fused + 4 axes, clustered by length² to the axis, 16 | 32 | 0.9883 | 31.9 | 0.3 | 31.6 | 0.20% | 44.52% | 0.670% | 1.4526 | 2.0017 | 61.42 | 0.79 |
| the same, by optimistic, 4 | 32 | 0.9028 | 31.9 | 0.3 | 31.7 | 0.20% | 6.09% | 0.277% | 0.0719 | 0.2545 | 61.42 | 0.79 |

At every list:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 632 | 0.9995 | 632.0 | 271.7 | 360.3 | 0.00% | 52.59% | 1.345% | 0.6286 | 1.0628 | 61.25 | 0.66 |
| fused, stops early | 632 | 0.9995 | 501.8 | 141.5 | 360.3 | 98.10% | 52.59% | 1.345% | 0.6061 | 1.0132 | 61.27 | 0.66 |
| fused + 1 axes | 632 | 0.9995 | 501.8 | 161.9 | 339.9 | 98.10% | 50.08% | 1.345% | 0.6163 | 1.0626 | 61.60 | 0.69 |
| fused + 2 axes | 632 | 0.9995 | 501.8 | 162.7 | 339.1 | 98.10% | 49.88% | 1.345% | 0.6435 | 1.0955 | 61.66 | 0.69 |
| fused + 4 axes | 632 | 0.9995 | 501.8 | 162.6 | 339.2 | 98.10% | 49.86% | 1.345% | 0.6180 | 1.0188 | 61.78 | 0.69 |
| fused + 4 axes, by upper bound | 632 | 0.9997 | 360.3 | 21.1 | 339.2 | 100.00% | 51.22% | 1.815% | 0.6673 | 1.0405 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 0 deviations | 632 | 0.9996 | 630.8 | 291.2 | 339.5 | 13.20% | 49.28% | 0.786% | 0.5170 | 0.9280 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 2 | 632 | 0.9997 | 599.6 | 260.4 | 339.2 | 40.40% | 49.23% | 0.773% | 0.5117 | 0.9129 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 3 | 632 | 0.9997 | 549.4 | 210.1 | 339.2 | 86.30% | 49.26% | 0.802% | 0.4578 | 0.8105 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 4 (the library's) | 632 | 0.9997 | 480.1 | 140.8 | 339.2 | 98.50% | 49.31% | 0.862% | 0.4838 | 0.8814 | 61.78 | 0.69 |
| fused + 4 axes, by optimistic, 6 | 632 | 0.9997 | 410.1 | 70.9 | 339.2 | 100.00% | 49.54% | 1.037% | 0.5398 | 0.9201 | 61.78 | 0.69 |
| fused + 4 axes, clustered even, 16 rounds | 632 | 0.9995 | 501.8 | 162.6 | 339.2 | 98.10% | 49.83% | 1.343% | 0.5743 | 0.9299 | 61.77 | 0.72 |
| the same, by optimistic, 4 | 632 | 0.9997 | 480.1 | 140.8 | 339.2 | 98.50% | 49.30% | 0.862% | 0.4646 | 0.8186 | 61.77 | 0.72 |
| fused + 4 axes, clustered by length² to the mean, 8 | 632 | 0.9997 | 595.0 | 113.5 | 481.5 | 96.30% | 65.15% | 0.535% | 0.6024 | 1.1435 | 61.48 | 0.71 |
| the same, by optimistic, 4 | 632 | 0.9997 | 582.1 | 100.6 | 481.5 | 99.20% | 64.56% | 0.399% | 0.5737 | 0.8326 | 61.48 | 0.71 |
| fused + 4 axes, clustered by length² to the mean, 16 | 632 | 0.9997 | 594.8 | 113.6 | 481.2 | 96.30% | 64.86% | 0.422% | 0.5846 | 1.6562 | 61.48 | 0.74 |
| the same, by optimistic, 4 | 632 | 0.9997 | 581.9 | 100.7 | 481.2 | 99.20% | 64.59% | 0.399% | 0.6151 | 1.0250 | 61.48 | 0.74 |
| fused + 4 axes, clustered by length² to the axis, 8 | 632 | 0.9997 | 593.9 | 105.0 | 488.9 | 98.40% | 74.58% | 0.815% | 1.9160 | 2.6236 | 61.42 | 0.68 |
| the same, by optimistic, 4 | 632 | 0.9997 | 582.6 | 93.7 | 488.9 | 99.90% | 74.54% | 0.415% | 0.6668 | 0.9335 | 61.42 | 0.68 |
| fused + 4 axes, clustered by length² to the axis, 16 | 632 | 0.9997 | 593.7 | 105.1 | 488.6 | 98.40% | 76.52% | 0.778% | 1.8301 | 2.5982 | 61.42 | 0.79 |
| the same, by optimistic, 4 | 632 | 0.9997 | 582.4 | 93.8 | 488.6 | 99.90% | 76.50% | 0.414% | 0.5999 | 0.9405 | 61.42 | 0.79 |

Stopped early or by axes, every query found what it did without, at 164, 32 and every probe. The axes took 0.031 s of the build.

The library's lists at a budget calibrated with:

| Calibrated with | Probes | Recall@10 | Codes scanned | p50 ms | p99 ms |
| :--- | ---: | ---: | ---: | ---: | ---: |
| the segment's own vectors (the default) | 192 | 0.9990 | 30.31% | 0.5338 | 0.8900 |
| half of the queries, held apart | 127 | 0.9948 | 22.54% | 0.4020 | 0.7323 |


At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 336 | 0.9975 | 0.0022 | 0.0003 | 0.9326 | 1.8323 | 63.64% | 5.625% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 614 | 0.9988 | 0.0001 | 0.0011 | 2.5764 | 8.2497 | 95.27% | 22.317% | 97.8 + 512 |
| 2a same lists, translated x − c (as FAISS) | 151 | 0.9970 | 0.0027 | 0.0003 | 0.4996 | 0.8417 | 38.36% | 2.141% | 60.8 + 512 |
| 2a + all upgrades | 151 | 0.9970 | 0.0027 | 0.0003 | 0.4410 | 0.7509 | 29.87% | 2.141% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 163 | 0.9970 | 0.0026 | 0.0004 | 0.3967 | 0.6445 | 39.15% | 1.231% | 64.1 + 512 |
| 2b + all upgrades | 163 | 0.9970 | 0.0026 | 0.0004 | 0.3589 | 0.5770 | 33.31% | 1.231% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 164 | 0.9970 | 0.0025 | 0.0005 | 0.4168 | 0.6781 | 39.97% | 1.337% | 60.8 + 512 |
| 4a 3 + signed list bounds | 164 | 0.9970 | 0.0025 | 0.0005 | 0.4144 | 0.6713 | 39.72% | 1.337% | 60.9 + 512 |
| 4b 3 + direct product bound | 164 | 0.9970 | 0.0025 | 0.0005 | 0.3931 | 0.6271 | 39.97% | 1.338% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 164 | 0.9970 | 0.0025 | 0.0005 | 0.3744 | 0.6273 | 29.83% | 1.337% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 164 | 0.9970 | 0.0025 | 0.0005 | 0.3991 | 0.6462 | 39.72% | 1.338% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 164 | 0.9970 | 0.0025 | 0.0005 | 0.4379 | 0.7148 | 39.36% | 1.338% | 61.3 + 512 |
| 4 upgraded: all | 164 | 0.9970 | 0.0025 | 0.0005 | 0.3929 | 0.6647 | 29.83% | 1.338% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 139 | 0.9976 | 0.0021 | 0.0003 | 0.2531 | 0.4975 | 23.97% | 0.855% | 61.8 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.7126 | 0.2872 | 0.0002 | 0.0381 | 0.0650 | 0.38% | 0.239% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.4809 | 0.5188 | 0.0003 | 0.0622 | 0.0984 | 0.53% | 0.382% | 97.8 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 0.4827 | 0.5172 | 0.0001 | 0.1270 | 0.2105 | 4.15% | 0.634% | 60.8 + 512 |
| 2a + all upgrades | 8 | 0.4827 | 0.5172 | 0.0001 | 0.1146 | 0.1945 | 3.62% | 0.634% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 0.4828 | 0.5172 | 0.0000 | 0.1211 | 0.2082 | 4.15% | 0.550% | 64.1 + 512 |
| 2b + all upgrades | 8 | 0.4828 | 0.5172 | 0.0000 | 0.1057 | 0.1837 | 3.68% | 0.550% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1173 | 0.1982 | 4.15% | 0.557% | 60.8 + 512 |
| 4a 3 + signed list bounds | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1177 | 0.1924 | 4.15% | 0.557% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1098 | 0.1889 | 4.15% | 0.557% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1088 | 0.1879 | 3.57% | 0.557% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1111 | 0.1852 | 4.15% | 0.557% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1109 | 0.1814 | 4.15% | 0.557% | 61.3 + 512 |
| 4 upgraded: all | 8 | 0.4825 | 0.5172 | 0.0003 | 0.1044 | 0.1748 | 3.57% | 0.557% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 8 | 0.7623 | 0.2376 | 0.0001 | 0.0572 | 0.1122 | 1.97% | 0.305% | 61.8 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.8157 | 0.1840 | 0.0003 | 0.1209 | 0.1893 | 1.58% | 0.855% | 60.9 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.5956 | 0.4040 | 0.0004 | 0.1663 | 0.2264 | 2.08% | 1.292% | 97.8 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 0.7000 | 0.2997 | 0.0003 | 0.2289 | 0.3641 | 12.25% | 1.252% | 60.8 + 512 |
| 2a + all upgrades | 32 | 0.7000 | 0.2997 | 0.0003 | 0.2043 | 0.3362 | 10.01% | 1.253% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 0.7002 | 0.2997 | 0.0001 | 0.1966 | 0.3368 | 12.25% | 0.939% | 64.1 + 512 |
| 2b + all upgrades | 32 | 0.7002 | 0.2997 | 0.0001 | 0.1825 | 0.3085 | 10.59% | 0.939% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 32 | 0.6999 | 0.2997 | 0.0004 | 0.2095 | 0.3507 | 12.25% | 0.992% | 60.8 + 512 |
| 4a 3 + signed list bounds | 32 | 0.6999 | 0.2997 | 0.0004 | 0.2054 | 0.3430 | 12.25% | 0.992% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1930 | 0.3253 | 12.25% | 0.992% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1911 | 0.3222 | 9.77% | 0.992% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1958 | 0.3256 | 12.25% | 0.992% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1891 | 0.3122 | 12.25% | 0.992% | 61.3 + 512 |
| 4 upgraded: all | 32 | 0.6999 | 0.2997 | 0.0004 | 0.1778 | 0.2925 | 9.77% | 0.992% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 32 | 0.9368 | 0.0629 | 0.0003 | 0.1105 | 0.2143 | 7.31% | 0.606% | 61.8 + 512 |

The library's `search_lists`, matched (139 probes): recall 0.9976, p50 0.2330 ms, p99 0.4675 ms, 23.97% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.
The library's `search_lists`, calibrated (192 probes): recall 0.9994, p50 0.2833 ms, p99 0.5442 ms, 30.04% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9945 | 0.1829 | 0.2177 | 0.91% | 0.183% |
| 2.00% of neighbouring documents | λ | 0.9981 | 0.2190 | 0.2678 | 0.81% | 0.143% |
| 2.00% of scattered documents | document | 0.9932 | 0.2250 | 0.2746 | 0.95% | 0.187% |
| 2.00% of scattered documents | λ | 0.9975 | 0.2069 | 0.2699 | 0.83% | 0.149% |
| 5.00% of neighbouring documents | document | 0.9969 | 0.1895 | 0.2361 | 2.26% | 0.231% |
| 5.00% of neighbouring documents | λ | 0.9983 | 0.2594 | 0.3427 | 1.80% | 0.165% |
| 5.00% of scattered documents | document | 0.9966 | 0.2855 | 0.3975 | 2.26% | 0.232% |
| 5.00% of scattered documents | λ | 0.9985 | 0.2441 | 0.3595 | 1.77% | 0.169% |
| 20.00% of neighbouring documents | document | 0.9993 | 0.5056 | 0.8107 | 41.17% | 0.455% |
| 20.00% of neighbouring documents | λ | 0.9987 | 0.3980 | 0.7214 | 29.73% | 0.307% |
| 20.00% of scattered documents | document | 0.9989 | 0.5948 | 0.9309 | 41.20% | 0.462% |
| 20.00% of scattered documents | λ | 0.9992 | 0.3664 | 0.6730 | 29.76% | 0.309% |

The query's part across the centroid, quantized (variant 4's codes, 139 lists scanned whole, paired: the same queries, lists and codes):

| Query | ε | Pairs under their bound's true value | Of true neighbours | RMS error | Recall@10 | Reranked a query |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| exact float | 1.9 | 2.8346% | 2.0754% | 0.04717 | 0.9863 | 1094.5 |
| 4 bits, to the nearest | 1.9 | 3.0430% | 2.3373% | 0.04794 | 0.9851 | 1106.3 |
| 4 bits, at random | 1.9 | 3.2484% | 2.7403% | 0.04868 | 0.9835 | 1115.9 |
| exact float | 2.5 | 0.5972% | 0.4735% | 0.04717 | 0.9910 | 1816.2 |
| 4 bits, to the nearest | 2.5 | 0.6721% | 0.5138% | 0.04794 | 0.9910 | 1830.4 |
| 4 bits, at random | 2.5 | 0.7472% | 0.5742% | 0.04868 | 0.9908 | 1841.7 |
| exact float | 3 | 0.1251% | 0.1007% | 0.04717 | 0.9922 | 2635.9 |
| 4 bits, to the nearest | 3 | 0.1482% | 0.0907% | 0.04794 | 0.9921 | 2651.0 |
| 4 bits, at random | 3 | 0.1710% | 0.1209% | 0.04868 | 0.9923 | 2663.5 |

_632 lists by direction; 204 s for this distribution._

## Lengths 100× by topic

Bounds, orders and clusterings, at the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it):

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 92 | 0.9973 | 92.0 | 1.6 | 90.4 | 0.00% | 13.93% | 1.137% | 0.3037 | 0.4555 | 61.29 | 0.68 |
| fused, stops early | 92 | 0.9973 | 91.8 | 1.5 | 90.4 | 0.50% | 13.93% | 1.137% | 0.3001 | 0.4553 | 61.30 | 0.68 |
| fused + 1 axes | 92 | 0.9973 | 91.8 | 4.1 | 87.7 | 0.50% | 13.64% | 1.137% | 0.2915 | 0.4378 | 61.63 | 0.71 |
| fused + 2 axes | 92 | 0.9973 | 91.8 | 4.3 | 87.5 | 0.50% | 13.60% | 1.137% | 0.3016 | 0.4515 | 61.68 | 0.71 |
| fused + 4 axes | 92 | 0.9973 | 91.8 | 4.3 | 87.5 | 0.50% | 13.60% | 1.137% | 0.2958 | 0.4411 | 61.76 | 0.71 |
| fused + 4 axes, by upper bound | 223 | 0.9971 | 206.4 | 5.8 | 200.6 | 20.00% | 27.06% | 1.337% | 0.4559 | 0.6033 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 0 deviations | 508 | 0.9972 | 508.0 | 333.0 | 175.0 | 0.00% | 22.45% | 0.758% | 0.3501 | 0.5592 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 2 | 56 | 0.9970 | 56.0 | 1.5 | 54.5 | 0.10% | 8.12% | 0.703% | 0.1683 | 0.2783 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 3 | 64 | 0.9970 | 64.0 | 1.7 | 62.3 | 0.30% | 9.39% | 0.749% | 0.1857 | 0.3054 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 4 (the library's) | 82 | 0.9970 | 81.8 | 2.5 | 79.2 | 0.90% | 11.68% | 0.809% | 0.2048 | 0.3343 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 6 | 118 | 0.9978 | 116.7 | 4.5 | 112.2 | 4.00% | 15.74% | 0.919% | 0.2610 | 0.4099 | 61.76 | 0.71 |
| fused + 4 axes, clustered even, 16 rounds | 91 | 0.9973 | 90.9 | 4.2 | 86.6 | 0.50% | 13.57% | 1.140% | 0.2604 | 0.3853 | 61.75 | 0.88 |
| the same, by optimistic, 4 | 81 | 0.9970 | 80.8 | 2.5 | 78.3 | 0.90% | 11.58% | 0.808% | 0.2025 | 0.3291 | 61.75 | 0.88 |
| fused + 4 axes, clustered by length² to the mean, 8 | 106 | 0.9971 | 105.7 | 2.6 | 103.1 | 0.50% | 11.07% | 0.390% | 0.1552 | 0.2898 | 61.54 | 0.96 |
| the same, by optimistic, 4 | 272 | 0.9975 | 269.3 | 11.0 | 258.3 | 2.50% | 11.18% | 0.397% | 0.2323 | 0.3235 | 61.54 | 0.96 |
| fused + 4 axes, clustered by length² to the mean, 16 | 86 | 0.9970 | 85.8 | 1.8 | 84.0 | 0.40% | 5.89% | 0.381% | 0.1276 | 0.2420 | 61.52 | 1.07 |
| the same, by optimistic, 4 | 261 | 0.9974 | 258.5 | 10.2 | 248.3 | 2.30% | 10.36% | 0.397% | 0.2275 | 0.3266 | 61.52 | 1.07 |
| fused + 4 axes, clustered by length² to the axis, 8 | 55 | 0.9971 | 54.9 | 0.7 | 54.2 | 0.30% | 38.74% | 0.340% | 0.2694 | 0.3602 | 61.56 | 0.82 |
| the same, by optimistic, 4 | 254 | 0.9980 | 251.8 | 9.6 | 242.2 | 2.10% | 39.10% | 0.400% | 0.3695 | 0.5141 | 61.56 | 0.82 |
| fused + 4 axes, clustered by length² to the axis, 16 | 51 | 0.9970 | 50.9 | 0.6 | 50.4 | 0.30% | 37.44% | 0.334% | 0.2509 | 0.3412 | 61.56 | 1.00 |
| the same, by optimistic, 4 | 246 | 0.9972 | 244.0 | 9.0 | 234.9 | 2.00% | 38.85% | 0.398% | 0.3580 | 0.5150 | 61.56 | 1.00 |

At 32 probes:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 32 | 0.7574 | 32.0 | 0.0 | 32.0 | 0.00% | 6.49% | 0.897% | 0.1493 | 0.2378 | 61.29 | 0.68 |
| fused, stops early | 32 | 0.7574 | 32.0 | 0.0 | 32.0 | 0.00% | 6.49% | 0.897% | 0.1440 | 0.2303 | 61.30 | 0.68 |
| fused + 1 axes | 32 | 0.7574 | 32.0 | 0.5 | 31.5 | 0.00% | 6.43% | 0.897% | 0.1429 | 0.2161 | 61.63 | 0.71 |
| fused + 2 axes | 32 | 0.7574 | 32.0 | 0.6 | 31.4 | 0.00% | 6.40% | 0.897% | 0.1455 | 0.2171 | 61.68 | 0.71 |
| fused + 4 axes | 32 | 0.7574 | 32.0 | 0.6 | 31.4 | 0.00% | 6.40% | 0.897% | 0.1420 | 0.2155 | 61.76 | 0.71 |
| fused + 4 axes, by upper bound | 32 | 0.6273 | 32.0 | 0.4 | 31.6 | 0.20% | 5.96% | 1.000% | 0.1398 | 0.2027 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 0 deviations | 32 | 0.9083 | 32.0 | 2.1 | 29.9 | 0.00% | 3.68% | 0.419% | 0.0913 | 0.1544 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 2 | 32 | 0.9809 | 32.0 | 0.6 | 31.4 | 0.00% | 4.67% | 0.576% | 0.1059 | 0.1739 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 3 | 32 | 0.9746 | 32.0 | 0.4 | 31.6 | 0.00% | 4.90% | 0.609% | 0.1096 | 0.1823 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 4 (the library's) | 32 | 0.9550 | 32.0 | 0.4 | 31.6 | 0.00% | 5.09% | 0.636% | 0.1083 | 0.1738 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 6 | 32 | 0.8789 | 32.0 | 0.4 | 31.6 | 0.00% | 5.42% | 0.705% | 0.1103 | 0.1669 | 61.76 | 0.71 |
| fused + 4 axes, clustered even, 16 rounds | 32 | 0.7573 | 32.0 | 0.6 | 31.4 | 0.00% | 6.41% | 0.900% | 0.1396 | 0.2084 | 61.75 | 0.88 |
| the same, by optimistic, 4 | 32 | 0.9552 | 32.0 | 0.4 | 31.6 | 0.00% | 5.11% | 0.636% | 0.1118 | 0.1768 | 61.75 | 0.88 |
| fused + 4 axes, clustered by length² to the mean, 8 | 32 | 0.9781 | 32.0 | 0.5 | 31.5 | 0.20% | 2.35% | 0.297% | 0.0685 | 0.1056 | 61.54 | 0.96 |
| the same, by optimistic, 4 | 32 | 0.9687 | 32.0 | 0.2 | 31.8 | 0.20% | 1.24% | 0.267% | 0.0687 | 0.0995 | 61.54 | 0.96 |
| fused + 4 axes, clustered by length² to the mean, 16 | 32 | 0.9778 | 32.0 | 0.4 | 31.6 | 0.20% | 1.57% | 0.299% | 0.0743 | 0.1154 | 61.52 | 1.07 |
| the same, by optimistic, 4 | 32 | 0.9686 | 32.0 | 0.2 | 31.8 | 0.20% | 1.24% | 0.267% | 0.0692 | 0.1048 | 61.52 | 1.07 |
| fused + 4 axes, clustered by length² to the axis, 8 | 32 | 0.9857 | 32.0 | 0.2 | 31.7 | 0.20% | 34.67% | 0.292% | 0.2404 | 0.3484 | 61.56 | 0.82 |
| the same, by optimistic, 4 | 32 | 0.9640 | 32.0 | 0.2 | 31.8 | 0.20% | 1.22% | 0.267% | 0.0709 | 0.0966 | 61.56 | 0.82 |
| fused + 4 axes, clustered by length² to the axis, 16 | 32 | 0.9843 | 32.0 | 0.2 | 31.7 | 0.20% | 29.90% | 0.292% | 0.2448 | 0.3379 | 61.56 | 1.00 |
| the same, by optimistic, 4 | 32 | 0.9650 | 32.0 | 0.2 | 31.8 | 0.20% | 1.39% | 0.266% | 0.0760 | 0.1060 | 61.56 | 1.00 |

At every list:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 632 | 0.9998 | 632.0 | 377.4 | 254.6 | 0.00% | 32.15% | 1.156% | 0.5032 | 0.7190 | 61.29 | 0.68 |
| fused, stops early | 632 | 0.9998 | 346.8 | 92.2 | 254.6 | 99.50% | 32.15% | 1.156% | 0.4142 | 0.6222 | 61.30 | 0.68 |
| fused + 1 axes | 632 | 0.9998 | 346.8 | 107.2 | 239.7 | 99.50% | 30.48% | 1.156% | 0.3655 | 0.5530 | 61.63 | 0.71 |
| fused + 2 axes | 632 | 0.9998 | 346.8 | 107.9 | 238.9 | 99.50% | 30.32% | 1.156% | 0.3572 | 0.5688 | 61.68 | 0.71 |
| fused + 4 axes | 632 | 0.9998 | 346.8 | 108.0 | 238.8 | 99.50% | 30.29% | 1.156% | 0.3780 | 0.5454 | 61.76 | 0.71 |
| fused + 4 axes, by upper bound | 632 | 0.9998 | 254.6 | 15.8 | 238.8 | 100.00% | 30.53% | 1.337% | 0.3859 | 0.5548 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 0 deviations | 632 | 0.9996 | 631.4 | 392.4 | 239.0 | 7.50% | 29.76% | 0.790% | 0.3654 | 0.5882 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 2 | 632 | 0.9996 | 585.9 | 347.1 | 238.8 | 35.30% | 29.74% | 0.771% | 0.3762 | 0.6002 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 3 | 632 | 0.9996 | 411.2 | 172.4 | 238.8 | 89.80% | 29.77% | 0.789% | 0.3560 | 0.5598 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 4 (the library's) | 632 | 0.9997 | 326.3 | 87.5 | 238.8 | 99.60% | 29.81% | 0.823% | 0.3246 | 0.5040 | 61.76 | 0.71 |
| fused + 4 axes, by optimistic, 6 | 632 | 0.9997 | 284.0 | 45.2 | 238.8 | 100.00% | 29.93% | 0.921% | 0.3590 | 0.5871 | 61.76 | 0.71 |
| fused + 4 axes, clustered even, 16 rounds | 632 | 0.9998 | 346.7 | 108.8 | 237.9 | 99.50% | 30.29% | 1.159% | 0.4028 | 0.6124 | 61.75 | 0.88 |
| the same, by optimistic, 4 | 632 | 0.9997 | 326.0 | 88.1 | 237.9 | 99.60% | 29.81% | 0.823% | 0.3418 | 0.5733 | 61.75 | 0.88 |
| fused + 4 axes, clustered by length² to the mean, 8 | 632 | 0.9998 | 613.6 | 101.3 | 512.3 | 88.20% | 37.01% | 0.410% | 0.4610 | 0.8846 | 61.54 | 0.96 |
| the same, by optimistic, 4 | 632 | 0.9998 | 597.1 | 84.9 | 512.3 | 98.20% | 36.98% | 0.397% | 0.4716 | 0.9034 | 61.54 | 0.96 |
| fused + 4 axes, clustered by length² to the mean, 16 | 632 | 0.9998 | 613.6 | 101.9 | 511.6 | 88.20% | 35.82% | 0.410% | 0.5084 | 0.8947 | 61.52 | 1.07 |
| the same, by optimistic, 4 | 632 | 0.9998 | 597.1 | 85.5 | 511.6 | 98.20% | 35.81% | 0.398% | 0.6123 | 0.9194 | 61.52 | 1.07 |
| fused + 4 axes, clustered by length² to the axis, 8 | 632 | 0.9998 | 611.8 | 98.9 | 512.9 | 95.50% | 60.54% | 0.400% | 0.7418 | 0.9962 | 61.56 | 0.82 |
| the same, by optimistic, 4 | 632 | 0.9997 | 596.1 | 83.2 | 512.9 | 99.90% | 60.36% | 0.401% | 0.6538 | 0.9071 | 61.56 | 0.82 |
| fused + 4 axes, clustered by length² to the axis, 16 | 632 | 0.9998 | 611.7 | 98.7 | 513.0 | 95.50% | 60.17% | 0.400% | 0.5963 | 0.8671 | 61.56 | 1.00 |
| the same, by optimistic, 4 | 632 | 0.9997 | 596.1 | 83.0 | 513.0 | 99.90% | 60.00% | 0.400% | 0.6516 | 0.9077 | 61.56 | 1.00 |

Stopped early or by axes, every query found what it did without, at 92, 32 and every probe. The axes took 0.033 s of the build.

The library's lists at a budget calibrated with:

| Calibrated with | Probes | Recall@10 | Codes scanned | p50 ms | p99 ms |
| :--- | ---: | ---: | ---: | ---: | ---: |
| the segment's own vectors (the default) | 128 | 0.9996 | 16.75% | 0.2316 | 0.3725 |
| half of the queries, held apart | 74 | 0.9946 | 10.80% | 0.1910 | 0.3312 |


At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 328 | 0.9974 | 0.0023 | 0.0003 | 1.2869 | 2.1904 | 58.76% | 7.947% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 612 | 0.9970 | 0.0016 | 0.0014 | 3.4777 | 4.1790 | 42.32% | 22.618% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 92 | 0.9972 | 0.0025 | 0.0003 | 0.4074 | 0.6108 | 25.15% | 1.881% | 60.9 + 512 |
| 2a + all upgrades | 92 | 0.9972 | 0.0025 | 0.0003 | 0.3229 | 0.4813 | 14.58% | 1.881% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 92 | 0.9974 | 0.0025 | 0.0001 | 0.2725 | 0.4015 | 24.81% | 1.020% | 64.1 + 512 |
| 2b + all upgrades | 92 | 0.9974 | 0.0025 | 0.0001 | 0.2276 | 0.3482 | 18.82% | 1.020% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2722 | 0.3998 | 25.01% | 1.136% | 60.9 + 512 |
| 4a 3 + signed list bounds | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2674 | 0.3955 | 24.93% | 1.136% | 60.9 + 512 |
| 4b 3 + direct product bound | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2501 | 0.3653 | 25.01% | 1.137% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2198 | 0.3305 | 13.93% | 1.136% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2565 | 0.3762 | 24.93% | 1.137% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2620 | 0.3990 | 24.57% | 1.137% | 61.3 + 512 |
| 4 upgraded: all | 92 | 0.9973 | 0.0025 | 0.0002 | 0.2198 | 0.3385 | 13.93% | 1.137% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 82 | 0.9970 | 0.0027 | 0.0003 | 0.1704 | 0.2979 | 11.68% | 0.809% | 61.8 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.7046 | 0.2952 | 0.0002 | 0.0265 | 0.0456 | 0.20% | 0.156% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.3583 | 0.6413 | 0.0004 | 0.0609 | 0.0773 | 0.49% | 0.437% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0835 | 0.1322 | 3.44% | 0.520% | 60.9 + 512 |
| 2a + all upgrades | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0703 | 0.1125 | 2.16% | 0.520% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 0.3766 | 0.6234 | 0.0000 | 0.0796 | 0.1344 | 3.44% | 0.432% | 64.1 + 512 |
| 2b + all upgrades | 8 | 0.3766 | 0.6234 | 0.0000 | 0.0693 | 0.1185 | 2.94% | 0.432% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0801 | 0.1335 | 3.44% | 0.443% | 60.9 + 512 |
| 4a 3 + signed list bounds | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0772 | 0.1228 | 3.44% | 0.443% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0728 | 0.1181 | 3.44% | 0.443% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0659 | 0.1076 | 2.10% | 0.443% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0722 | 0.1164 | 3.44% | 0.443% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0728 | 0.1145 | 3.44% | 0.443% | 61.3 + 512 |
| 4 upgraded: all | 8 | 0.3765 | 0.6234 | 0.0001 | 0.0650 | 0.1057 | 2.10% | 0.443% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 8 | 0.7850 | 0.2149 | 0.0001 | 0.0527 | 0.0879 | 1.38% | 0.320% | 61.8 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.8994 | 0.1003 | 0.0003 | 0.0848 | 0.1335 | 0.91% | 0.676% | 61.1 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.5345 | 0.4651 | 0.0004 | 0.1310 | 0.1716 | 1.44% | 1.183% | 98.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 0.7572 | 0.2425 | 0.0003 | 0.2016 | 0.2990 | 11.49% | 1.191% | 60.9 + 512 |
| 2a + all upgrades | 32 | 0.7572 | 0.2425 | 0.0003 | 0.1612 | 0.2410 | 6.72% | 1.192% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1627 | 0.2542 | 11.47% | 0.818% | 64.1 + 512 |
| 2b + all upgrades | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1364 | 0.2114 | 9.18% | 0.818% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1693 | 0.2580 | 11.48% | 0.897% | 60.9 + 512 |
| 4a 3 + signed list bounds | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1674 | 0.2531 | 11.48% | 0.897% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1573 | 0.2356 | 11.48% | 0.897% | 60.9 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1339 | 0.2052 | 6.49% | 0.897% | 61.3 + 512 |
| 4d 3 + signed lists + direct | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1608 | 0.2466 | 11.48% | 0.897% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1626 | 0.2522 | 11.46% | 0.897% | 61.3 + 512 |
| 4 upgraded: all | 32 | 0.7574 | 0.2425 | 0.0001 | 0.1375 | 0.2097 | 6.49% | 0.897% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 32 | 0.9550 | 0.0447 | 0.0003 | 0.1069 | 0.1732 | 5.09% | 0.636% | 61.8 + 512 |

The library's `search_lists`, matched (82 probes): recall 0.9970, p50 0.1859 ms, p99 0.3183 ms, 11.68% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.
The library's `search_lists`, calibrated (128 probes): recall 0.9997, p50 0.2254 ms, p99 0.3684 ms, 16.68% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9945 | 0.1308 | 0.1490 | 0.79% | 0.136% |
| 2.00% of neighbouring documents | λ | 0.9968 | 0.1407 | 0.1613 | 0.54% | 0.115% |
| 2.00% of scattered documents | document | 0.9953 | 0.1755 | 0.1990 | 0.81% | 0.136% |
| 2.00% of scattered documents | λ | 0.9965 | 0.1436 | 0.1793 | 0.54% | 0.117% |
| 5.00% of neighbouring documents | document | 0.9960 | 0.1298 | 0.1536 | 1.79% | 0.188% |
| 5.00% of neighbouring documents | λ | 0.9971 | 0.1466 | 0.1811 | 1.09% | 0.149% |
| 5.00% of scattered documents | document | 0.9961 | 0.2106 | 0.2748 | 1.78% | 0.190% |
| 5.00% of scattered documents | λ | 0.9972 | 0.1586 | 0.1922 | 1.09% | 0.153% |
| 20.00% of neighbouring documents | document | 0.9983 | 0.3341 | 0.4581 | 29.36% | 0.398% |
| 20.00% of neighbouring documents | λ | 0.9990 | 0.2351 | 0.3430 | 16.08% | 0.298% |
| 20.00% of scattered documents | document | 0.9988 | 0.3490 | 0.4745 | 29.22% | 0.397% |
| 20.00% of scattered documents | λ | 0.9996 | 0.2301 | 0.3443 | 16.04% | 0.301% |

The query's part across the centroid, quantized (variant 4's codes, 82 lists scanned whole, paired: the same queries, lists and codes):

| Query | ε | Pairs under their bound's true value | Of true neighbours | RMS error | Recall@10 | Reranked a query |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| exact float | 1.9 | 2.8377% | 2.3518% | 0.04713 | 0.9869 | 971.5 |
| 4 bits, to the nearest | 1.9 | 3.0463% | 2.5930% | 0.04790 | 0.9864 | 981.0 |
| 4 bits, at random | 1.9 | 3.2473% | 2.6935% | 0.04863 | 0.9852 | 989.2 |
| exact float | 2.5 | 0.5975% | 0.4121% | 0.04713 | 0.9933 | 1574.9 |
| 4 bits, to the nearest | 2.5 | 0.6709% | 0.5930% | 0.04790 | 0.9933 | 1585.3 |
| 4 bits, at random | 2.5 | 0.7463% | 0.5327% | 0.04863 | 0.9930 | 1594.4 |
| exact float | 3 | 0.1247% | 0.1206% | 0.04713 | 0.9947 | 2237.4 |
| 4 bits, to the nearest | 3 | 0.1472% | 0.1106% | 0.04790 | 0.9948 | 2248.3 |
| 4 bits, at random | 3 | 0.1711% | 0.1709% | 0.04863 | 0.9948 | 2259.3 |

_632 lists by direction; 157 s for this distribution._

## Lengths heavy-tailed, 1e-4 to 30, queries of another population

Bounds, orders and clusterings, at the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it):

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 135 | 0.9971 | 135.0 | 0.0 | 135.0 | 0.00% | 2.38% | 0.030% | 0.0815 | 0.1059 | 61.27 | 0.72 |
| fused, stops early | 135 | 0.9971 | 135.0 | 0.0 | 135.0 | 0.00% | 2.38% | 0.030% | 0.0799 | 0.0984 | 61.29 | 0.72 |
| fused + 1 axes | 135 | 0.9971 | 135.0 | 0.0 | 135.0 | 0.00% | 2.38% | 0.030% | 0.0803 | 0.1040 | 62.06 | 0.76 |
| fused + 2 axes | 135 | 0.9971 | 135.0 | 0.0 | 135.0 | 0.00% | 2.38% | 0.030% | 0.0941 | 0.1204 | 62.80 | 0.76 |
| fused + 4 axes | 135 | 0.9971 | 135.0 | 0.0 | 135.0 | 0.00% | 2.38% | 0.030% | 0.0936 | 0.1187 | 63.83 | 0.76 |
| fused + 4 axes, by upper bound | 158 | 0.9970 | 158.0 | 0.0 | 158.0 | 0.00% | 2.73% | 0.038% | 0.1028 | 0.1314 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 0 deviations | 257 | 0.9971 | 257.0 | 15.5 | 241.5 | 0.00% | 4.10% | 0.031% | 0.1506 | 0.1940 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 2 | 183 | 0.9972 | 183.0 | 1.6 | 181.4 | 0.00% | 3.13% | 0.030% | 0.1038 | 0.1398 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 3 | 161 | 0.9970 | 161.0 | 0.4 | 160.6 | 0.00% | 2.80% | 0.030% | 0.0920 | 0.1262 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 4 (the library's) | 144 | 0.9973 | 144.0 | 0.1 | 143.9 | 0.00% | 2.53% | 0.030% | 0.0818 | 0.1166 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 6 | 126 | 0.9970 | 126.0 | 0.0 | 126.0 | 0.00% | 2.24% | 0.031% | 0.0729 | 0.0977 | 63.83 | 0.76 |
| fused + 4 axes, clustered even, 16 rounds | 142 | 0.9970 | 142.0 | 0.0 | 142.0 | 0.00% | 2.50% | 0.030% | 0.0850 | 0.1072 | 63.90 | 0.84 |
| the same, by optimistic, 4 | 151 | 0.9971 | 151.0 | 0.1 | 150.9 | 0.00% | 2.65% | 0.030% | 0.0867 | 0.1144 | 63.90 | 0.84 |
| fused + 4 axes, clustered by length² to the mean, 8 | 102 | 0.9971 | 102.0 | 3.4 | 98.6 | 0.00% | 2.61% | 0.030% | 0.0985 | 0.1472 | 62.80 | 0.85 |
| the same, by optimistic, 4 | 101 | 0.9971 | 101.0 | 3.8 | 97.2 | 0.00% | 2.29% | 0.029% | 0.0813 | 0.1388 | 62.80 | 0.85 |
| fused + 4 axes, clustered by length² to the mean, 16 | 101 | 0.9970 | 101.0 | 3.7 | 97.3 | 0.00% | 2.64% | 0.030% | 0.0982 | 0.1377 | 62.86 | 0.88 |
| the same, by optimistic, 4 | 100 | 0.9970 | 100.0 | 4.1 | 95.9 | 0.00% | 2.32% | 0.029% | 0.0776 | 0.1346 | 62.86 | 0.88 |
| fused + 4 axes, clustered by length² to the axis, 8 | 96 | 0.9970 | 96.0 | 4.6 | 91.4 | 0.00% | 2.72% | 0.030% | 0.1053 | 0.1373 | 62.74 | 0.76 |
| the same, by optimistic, 4 | 97 | 0.9970 | 97.0 | 4.9 | 92.1 | 0.00% | 2.47% | 0.029% | 0.0786 | 0.1332 | 62.74 | 0.76 |
| fused + 4 axes, clustered by length² to the axis, 16 | 97 | 0.9971 | 97.0 | 4.7 | 92.3 | 0.00% | 2.71% | 0.030% | 0.1015 | 0.1344 | 62.73 | 0.86 |
| the same, by optimistic, 4 | 94 | 0.9971 | 94.0 | 4.8 | 89.2 | 0.00% | 2.42% | 0.029% | 0.0769 | 0.1293 | 62.73 | 0.86 |

At 32 probes:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 32 | 0.8749 | 32.0 | 0.0 | 32.0 | 0.00% | 0.74% | 0.024% | 0.0333 | 0.0448 | 61.27 | 0.72 |
| fused, stops early | 32 | 0.8749 | 32.0 | 0.0 | 32.0 | 0.00% | 0.74% | 0.024% | 0.0341 | 0.0466 | 61.29 | 0.72 |
| fused + 1 axes | 32 | 0.8749 | 32.0 | 0.0 | 32.0 | 0.00% | 0.74% | 0.024% | 0.0364 | 0.0501 | 62.06 | 0.76 |
| fused + 2 axes | 32 | 0.8749 | 32.0 | 0.0 | 32.0 | 0.00% | 0.74% | 0.024% | 0.0381 | 0.0509 | 62.80 | 0.76 |
| fused + 4 axes | 32 | 0.8749 | 32.0 | 0.0 | 32.0 | 0.00% | 0.74% | 0.024% | 0.0358 | 0.0537 | 63.83 | 0.76 |
| fused + 4 axes, by upper bound | 32 | 0.7288 | 32.0 | 0.0 | 32.0 | 0.00% | 0.71% | 0.029% | 0.0350 | 0.0495 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 0 deviations | 32 | 0.8498 | 32.0 | 0.0 | 32.0 | 0.00% | 0.75% | 0.023% | 0.0382 | 0.0592 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 2 | 32 | 0.8663 | 32.0 | 0.0 | 32.0 | 0.00% | 0.74% | 0.024% | 0.0380 | 0.0565 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 3 | 32 | 0.8708 | 32.0 | 0.0 | 32.0 | 0.00% | 0.74% | 0.024% | 0.0367 | 0.0545 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 4 (the library's) | 32 | 0.8743 | 32.0 | 0.0 | 32.0 | 0.00% | 0.74% | 0.024% | 0.0370 | 0.0539 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 6 | 32 | 0.8732 | 32.0 | 0.0 | 32.0 | 0.00% | 0.74% | 0.024% | 0.0372 | 0.0545 | 63.83 | 0.76 |
| fused + 4 axes, clustered even, 16 rounds | 32 | 0.8765 | 32.0 | 0.0 | 32.0 | 0.00% | 0.74% | 0.024% | 0.0385 | 0.0546 | 63.90 | 0.84 |
| the same, by optimistic, 4 | 32 | 0.8761 | 32.0 | 0.0 | 32.0 | 0.00% | 0.74% | 0.024% | 0.0430 | 0.0580 | 63.90 | 0.84 |
| fused + 4 axes, clustered by length² to the mean, 8 | 32 | 0.8838 | 32.0 | 0.0 | 32.0 | 0.00% | 1.56% | 0.026% | 0.0839 | 0.1385 | 62.80 | 0.85 |
| the same, by optimistic, 4 | 32 | 0.9143 | 32.0 | 0.2 | 31.8 | 0.00% | 1.27% | 0.025% | 0.0701 | 0.1409 | 62.80 | 0.85 |
| fused + 4 axes, clustered by length² to the mean, 16 | 32 | 0.8891 | 32.0 | 0.0 | 32.0 | 0.00% | 1.62% | 0.026% | 0.0924 | 0.1537 | 62.86 | 0.88 |
| the same, by optimistic, 4 | 32 | 0.9140 | 32.0 | 0.2 | 31.8 | 0.00% | 1.32% | 0.025% | 0.0731 | 0.1410 | 62.86 | 0.88 |
| fused + 4 axes, clustered by length² to the axis, 8 | 32 | 0.9029 | 32.0 | 0.1 | 31.9 | 0.00% | 1.79% | 0.026% | 0.1221 | 0.1631 | 62.74 | 0.76 |
| the same, by optimistic, 4 | 32 | 0.9216 | 32.0 | 0.3 | 31.7 | 0.00% | 1.53% | 0.025% | 0.0779 | 0.1515 | 62.74 | 0.76 |
| fused + 4 axes, clustered by length² to the axis, 16 | 32 | 0.9024 | 32.0 | 0.1 | 31.9 | 0.00% | 1.77% | 0.026% | 0.1087 | 0.1511 | 62.73 | 0.86 |
| the same, by optimistic, 4 | 32 | 0.9216 | 32.0 | 0.3 | 31.7 | 0.00% | 1.53% | 0.025% | 0.0757 | 0.1477 | 62.73 | 0.86 |

At every list:

| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| before: 4 | 632 | 1.0000 | 632.0 | 261.2 | 370.8 | 0.00% | 6.16% | 0.031% | 0.2880 | 0.3621 | 61.27 | 0.72 |
| fused, stops early | 632 | 1.0000 | 465.5 | 94.7 | 370.8 | 100.00% | 6.16% | 0.031% | 0.2442 | 0.3123 | 61.29 | 0.72 |
| fused + 1 axes | 632 | 1.0000 | 465.5 | 94.7 | 370.8 | 100.00% | 6.16% | 0.031% | 0.2405 | 0.3058 | 62.06 | 0.76 |
| fused + 2 axes | 632 | 1.0000 | 465.5 | 94.7 | 370.8 | 100.00% | 6.16% | 0.031% | 0.2318 | 0.2910 | 62.80 | 0.76 |
| fused + 4 axes | 632 | 1.0000 | 465.5 | 94.7 | 370.8 | 100.00% | 6.16% | 0.031% | 0.2170 | 0.2644 | 63.83 | 0.76 |
| fused + 4 axes, by upper bound | 632 | 1.0000 | 370.8 | 0.0 | 370.8 | 100.00% | 6.13% | 0.038% | 0.1846 | 0.2316 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 0 deviations | 632 | 1.0000 | 599.9 | 228.9 | 371.0 | 96.40% | 6.17% | 0.031% | 0.1750 | 0.2169 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 2 | 632 | 1.0000 | 517.8 | 146.9 | 370.9 | 100.00% | 6.17% | 0.031% | 0.1667 | 0.2382 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 3 | 632 | 1.0000 | 495.8 | 125.0 | 370.9 | 100.00% | 6.16% | 0.031% | 0.1700 | 0.2145 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 4 (the library's) | 632 | 1.0000 | 475.7 | 104.8 | 370.8 | 100.00% | 6.17% | 0.031% | 0.1702 | 0.2596 | 63.83 | 0.76 |
| fused + 4 axes, by optimistic, 6 | 632 | 1.0000 | 443.4 | 72.5 | 370.8 | 100.00% | 6.16% | 0.031% | 0.1694 | 0.2336 | 63.83 | 0.76 |
| fused + 4 axes, clustered even, 16 rounds | 632 | 1.0000 | 467.1 | 91.5 | 375.5 | 100.00% | 6.24% | 0.031% | 0.1714 | 0.2456 | 63.90 | 0.84 |
| the same, by optimistic, 4 | 632 | 1.0000 | 479.0 | 103.5 | 375.5 | 100.00% | 6.24% | 0.031% | 0.1757 | 0.2497 | 63.90 | 0.84 |
| fused + 4 axes, clustered by length² to the mean, 8 | 632 | 1.0000 | 514.7 | 245.5 | 269.3 | 98.70% | 5.27% | 0.031% | 0.1966 | 0.2718 | 62.80 | 0.85 |
| the same, by optimistic, 4 | 632 | 1.0000 | 405.4 | 136.1 | 269.4 | 100.00% | 4.99% | 0.029% | 0.1685 | 0.2410 | 62.80 | 0.85 |
| fused + 4 axes, clustered by length² to the mean, 16 | 632 | 1.0000 | 507.0 | 243.9 | 263.1 | 99.50% | 5.23% | 0.031% | 0.1770 | 0.2435 | 62.86 | 0.88 |
| the same, by optimistic, 4 | 632 | 1.0000 | 400.2 | 137.0 | 263.2 | 100.00% | 4.95% | 0.029% | 0.1573 | 0.2243 | 62.86 | 0.88 |
| fused + 4 axes, clustered by length² to the axis, 8 | 632 | 1.0000 | 503.4 | 263.0 | 240.4 | 98.50% | 5.03% | 0.030% | 0.1706 | 0.2117 | 62.74 | 0.76 |
| the same, by optimistic, 4 | 632 | 1.0000 | 386.4 | 145.9 | 240.5 | 100.00% | 4.78% | 0.029% | 0.1415 | 0.2068 | 62.74 | 0.76 |
| fused + 4 axes, clustered by length² to the axis, 16 | 632 | 1.0000 | 493.4 | 255.3 | 238.1 | 98.60% | 4.97% | 0.030% | 0.1628 | 0.2015 | 62.73 | 0.86 |
| the same, by optimistic, 4 | 632 | 1.0000 | 384.5 | 146.3 | 238.2 | 100.00% | 4.75% | 0.029% | 0.1417 | 0.2040 | 62.73 | 0.86 |

Stopped early or by axes, every query found what it did without, at 135, 32 and every probe. The axes took 0.043 s of the build.

The library's lists at a budget calibrated with:

| Calibrated with | Probes | Recall@10 | Codes scanned | p50 ms | p99 ms |
| :--- | ---: | ---: | ---: | ---: | ---: |
| the segment's own vectors (the default) | 192 | 0.9988 | 3.29% | 0.1066 | 0.1275 |
| half of the queries, held apart | 137 | 0.9948 | 2.42% | 0.0797 | 0.0928 |


At the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it; the fewest that reach as much as all do):

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 399 | 0.9970 | 0.0002 | 0.0028 | 0.2438 | 0.3194 | 1.19% | 0.536% | 61.5 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 407 | 0.9971 | 0.0019 | 0.0010 | 0.6184 | 0.7756 | 2.64% | 1.866% | 99.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 135 | 0.9970 | 0.0029 | 0.0001 | 0.2524 | 0.3059 | 25.59% | 0.053% | 60.8 + 512 |
| 2a + all upgrades | 135 | 0.9970 | 0.0029 | 0.0001 | 0.1204 | 0.1441 | 2.44% | 0.053% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 135 | 0.9971 | 0.0029 | 0.0000 | 0.2459 | 0.3038 | 25.59% | 0.045% | 64.1 + 512 |
| 2b + all upgrades | 135 | 0.9971 | 0.0029 | 0.0000 | 0.1138 | 0.1382 | 2.39% | 0.045% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 135 | 0.9971 | 0.0029 | 0.0000 | 0.2141 | 0.2503 | 25.59% | 0.030% | 60.8 + 512 |
| 4a 3 + signed list bounds | 135 | 0.9971 | 0.0029 | 0.0000 | 0.2050 | 0.2420 | 25.58% | 0.030% | 60.9 + 512 |
| 4b 3 + direct product bound | 135 | 0.9971 | 0.0029 | 0.0000 | 0.1682 | 0.2296 | 25.59% | 0.030% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 135 | 0.9971 | 0.0029 | 0.0000 | 0.0826 | 0.1062 | 2.38% | 0.030% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 135 | 0.9971 | 0.0029 | 0.0000 | 0.1575 | 0.1943 | 25.58% | 0.030% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 135 | 0.9971 | 0.0029 | 0.0000 | 0.0990 | 0.1118 | 6.92% | 0.030% | 61.3 + 512 |
| 4 upgraded: all | 135 | 0.9971 | 0.0029 | 0.0000 | 0.0730 | 0.0835 | 2.38% | 0.030% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 144 | 0.9973 | 0.0027 | 0.0000 | 0.0745 | 0.0860 | 2.53% | 0.030% | 63.8 + 512 |

At 8 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 8 | 0.3743 | 0.6235 | 0.0022 | 0.0117 | 0.0130 | 0.01% | 0.007% | 61.5 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 8 | 0.1653 | 0.8347 | 0.0000 | 0.0277 | 0.0375 | 0.03% | 0.027% | 99.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 8 | 0.5671 | 0.4329 | 0.0000 | 0.0279 | 0.0399 | 1.62% | 0.018% | 60.8 + 512 |
| 2a + all upgrades | 8 | 0.5671 | 0.4329 | 0.0000 | 0.0227 | 0.0341 | 0.36% | 0.018% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 8 | 0.5671 | 0.4329 | 0.0000 | 0.0307 | 0.0470 | 1.62% | 0.018% | 64.1 + 512 |
| 2b + all upgrades | 8 | 0.5671 | 0.4329 | 0.0000 | 0.0240 | 0.0366 | 0.36% | 0.018% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 8 | 0.5671 | 0.4329 | 0.0000 | 0.0298 | 0.0476 | 1.62% | 0.016% | 60.8 + 512 |
| 4a 3 + signed list bounds | 8 | 0.5671 | 0.4329 | 0.0000 | 0.0301 | 0.0477 | 1.62% | 0.016% | 60.9 + 512 |
| 4b 3 + direct product bound | 8 | 0.5671 | 0.4329 | 0.0000 | 0.0282 | 0.0449 | 1.62% | 0.016% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 8 | 0.5671 | 0.4329 | 0.0000 | 0.0239 | 0.0393 | 0.35% | 0.016% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 8 | 0.5671 | 0.4329 | 0.0000 | 0.0288 | 0.0423 | 1.62% | 0.016% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 8 | 0.5671 | 0.4329 | 0.0000 | 0.0265 | 0.0407 | 0.93% | 0.016% | 61.3 + 512 |
| 4 upgraded: all | 8 | 0.5671 | 0.4329 | 0.0000 | 0.0237 | 0.0385 | 0.35% | 0.016% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 8 | 0.5811 | 0.4189 | 0.0000 | 0.0229 | 0.0365 | 0.36% | 0.016% | 63.8 + 512 |

At 32 probes:

| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1a distance residual (Euclidean lists, x − c) | 32 | 0.6574 | 0.3399 | 0.0027 | 0.0179 | 0.0222 | 0.03% | 0.033% | 61.5 + 512 |
| 1b lifted to 257 dimensions (Euclidean lists, x − c) | 32 | 0.5382 | 0.4614 | 0.0004 | 0.0489 | 0.0554 | 0.12% | 0.122% | 99.2 + 512 |
| 2a same lists, translated x − c (as FAISS) | 32 | 0.8748 | 0.1251 | 0.0001 | 0.0550 | 0.0670 | 6.61% | 0.032% | 60.8 + 512 |
| 2a + all upgrades | 32 | 0.8748 | 0.1251 | 0.0001 | 0.0337 | 0.0445 | 0.76% | 0.032% | 61.3 + 512 |
| 2b same lists, translated x − mean, best query part | 32 | 0.8749 | 0.1251 | 0.0000 | 0.0543 | 0.0689 | 6.61% | 0.030% | 64.1 + 512 |
| 2b + all upgrades | 32 | 0.8749 | 0.1251 | 0.0000 | 0.0330 | 0.0438 | 0.74% | 0.030% | 64.5 + 512 |
| 3 original orthogonal x = λc + r | 32 | 0.8749 | 0.1251 | 0.0000 | 0.0542 | 0.0695 | 6.61% | 0.024% | 60.8 + 512 |
| 4a 3 + signed list bounds | 32 | 0.8749 | 0.1251 | 0.0000 | 0.0555 | 0.0788 | 6.61% | 0.024% | 60.9 + 512 |
| 4b 3 + direct product bound | 32 | 0.8749 | 0.1251 | 0.0000 | 0.0524 | 0.0784 | 6.61% | 0.024% | 60.8 + 512 |
| 4c 3 + blocks by λ, skipped | 32 | 0.8749 | 0.1251 | 0.0000 | 0.0414 | 0.0566 | 0.74% | 0.024% | 61.2 + 512 |
| 4d 3 + signed lists + direct | 32 | 0.8749 | 0.1251 | 0.0000 | 0.0614 | 0.0890 | 6.61% | 0.024% | 60.9 + 512 |
| 4e 3 + all, blocks in document order | 32 | 0.8749 | 0.1251 | 0.0000 | 0.0469 | 0.0646 | 2.48% | 0.024% | 61.3 + 512 |
| 4 upgraded: all | 32 | 0.8749 | 0.1251 | 0.0000 | 0.0379 | 0.0526 | 0.74% | 0.024% | 61.3 + 512 |
| 5 the library's: 4 + fused bounds, axes | 32 | 0.8743 | 0.1257 | 0.0000 | 0.0367 | 0.0552 | 0.74% | 0.024% | 63.8 + 512 |

The library's `search_lists`, matched (144 probes): recall 0.9973, p50 0.0825 ms, p99 0.1330 ms, 2.53% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.
The library's `search_lists`, calibrated (192 probes): recall 0.9990, p50 0.1033 ms, p99 0.1714 ms, 3.30% of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.

Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):

| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 2.00% of neighbouring documents | document | 0.9998 | 0.2132 | 0.2573 | 0.83% | 0.032% |
| 2.00% of neighbouring documents | λ | 0.9998 | 0.1636 | 0.1992 | 0.20% | 0.032% |
| 2.00% of scattered documents | document | 1.0000 | 0.2938 | 0.3584 | 0.74% | 0.029% |
| 2.00% of scattered documents | λ | 1.0000 | 0.1582 | 0.1789 | 0.21% | 0.029% |
| 5.00% of neighbouring documents | document | 0.9999 | 0.1811 | 0.2127 | 1.55% | 0.034% |
| 5.00% of neighbouring documents | λ | 0.9999 | 0.1754 | 0.1905 | 0.39% | 0.034% |
| 5.00% of scattered documents | document | 0.9999 | 0.2922 | 0.3573 | 1.43% | 0.032% |
| 5.00% of scattered documents | λ | 0.9999 | 0.1857 | 0.2140 | 0.40% | 0.032% |
| 20.00% of neighbouring documents | document | 0.9996 | 0.2417 | 0.3126 | 17.31% | 0.034% |
| 20.00% of neighbouring documents | λ | 0.9993 | 0.1680 | 0.2093 | 5.09% | 0.033% |
| 20.00% of scattered documents | document | 0.9995 | 0.2387 | 0.3066 | 16.69% | 0.035% |
| 20.00% of scattered documents | λ | 0.9994 | 0.1599 | 0.1878 | 5.08% | 0.034% |

The query's part across the centroid, quantized (variant 4's codes, 144 lists scanned whole, paired: the same queries, lists and codes):

| Query | ε | Pairs under their bound's true value | Of true neighbours | RMS error | Recall@10 | Reranked a query |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| exact float | 1.9 | 2.7685% | 2.4256% | 0.04688 | 0.9970 | 47.5 |
| 4 bits, to the nearest | 1.9 | 2.9792% | 2.7764% | 0.04767 | 0.9970 | 47.5 |
| 4 bits, at random | 1.9 | 3.1842% | 3.1472% | 0.04841 | 0.9968 | 47.6 |
| exact float | 2.5 | 0.5752% | 0.5012% | 0.04688 | 0.9974 | 54.4 |
| 4 bits, to the nearest | 2.5 | 0.6486% | 0.6214% | 0.04767 | 0.9975 | 54.5 |
| 4 bits, at random | 2.5 | 0.7237% | 0.6916% | 0.04841 | 0.9973 | 54.6 |
| exact float | 3 | 0.1182% | 0.1403% | 0.04688 | 0.9977 | 61.1 |
| 4 bits, to the nearest | 3 | 0.1404% | 0.1203% | 0.04767 | 0.9977 | 61.2 |
| 4 bits, at random | 3 | 0.1645% | 0.1704% | 0.04841 | 0.9977 | 61.1 |

_632 lists by direction; 90 s for this distribution._

