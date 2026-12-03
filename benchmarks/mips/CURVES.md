# Complete search sweeps

Each row is one requested k at one setting, with 200 warm-up calls and 400 timed calls. See [measurement protocol](README.md) and [summary](SUMMARY.md).

## MovieLens-20M

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 1.0000 | 34,876 | 0.0275 | 0.0572 |
| Hinny | auto | 100 | 0.9995 | 11,670 | 0.0843 | 0.1297 |
| Hinny | nprobe=1 | 10 | 0.2975 | 116,314 | 0.0086 | 0.0101 |
| Hinny | nprobe=1 | 100 | 0.2838 | 29,719 | 0.0322 | 0.0407 |
| Hinny | nprobe=2 | 10 | 0.4680 | 90,147 | 0.0106 | 0.0147 |
| Hinny | nprobe=2 | 100 | 0.3045 | 27,422 | 0.0352 | 0.0733 |
| Hinny | nprobe=3 | 10 | 0.6875 | 74,676 | 0.0129 | 0.0271 |
| Hinny | nprobe=3 | 100 | 0.4491 | 24,656 | 0.0394 | 0.0742 |
| Hinny | nprobe=4 | 10 | 0.7995 | 65,025 | 0.0141 | 0.0401 |
| Hinny | nprobe=4 | 100 | 0.5359 | 21,077 | 0.0442 | 0.0874 |
| Hinny | nprobe=6 | 10 | 0.8845 | 65,039 | 0.0147 | 0.0290 |
| Hinny | nprobe=6 | 100 | 0.5978 | 21,245 | 0.0452 | 0.0887 |
| Hinny | nprobe=8 | 10 | 0.9245 | 65,033 | 0.0148 | 0.0335 |
| Hinny | nprobe=8 | 100 | 0.6364 | 21,170 | 0.0458 | 0.0786 |
| Hinny | nprobe=12 | 10 | 0.9660 | 47,273 | 0.0201 | 0.0297 |
| Hinny | nprobe=12 | 100 | 0.7460 | 20,343 | 0.0486 | 0.0758 |
| Hinny | nprobe=16 | 10 | 0.9825 | 56,552 | 0.0170 | 0.0376 |
| Hinny | nprobe=16 | 100 | 0.8223 | 18,606 | 0.0518 | 0.1246 |
| Hinny | nprobe=24 | 10 | 0.9945 | 51,985 | 0.0190 | 0.0267 |
| Hinny | nprobe=24 | 100 | 0.9093 | 17,002 | 0.0586 | 0.0729 |
| Hinny | nprobe=32 | 10 | 0.9985 | 46,853 | 0.0207 | 0.0338 |
| Hinny | nprobe=32 | 100 | 0.9596 | 16,080 | 0.0622 | 0.0850 |
| Hinny | nprobe=48 | 10 | 1.0000 | 38,277 | 0.0249 | 0.0647 |
| Hinny | nprobe=48 | 100 | 0.9936 | 13,819 | 0.0721 | 0.0986 |
| Hinny | nprobe=64 | 10 | 1.0000 | 38,692 | 0.0255 | 0.0378 |
| Hinny | nprobe=64 | 100 | 0.9983 | 13,528 | 0.0738 | 0.1059 |
| Hinny | nprobe=96 | 10 | 1.0000 | 36,415 | 0.0266 | 0.0428 |
| Hinny | nprobe=96 | 100 | 0.9998 | 12,035 | 0.0830 | 0.1184 |
| Hinny | nprobe=128 | 10 | 1.0000 | 34,747 | 0.0277 | 0.0475 |
| Hinny | nprobe=128 | 100 | 0.9998 | 10,975 | 0.0915 | 0.1355 |
| Hinny | nprobe=192 | 10 | 1.0000 | 33,227 | 0.0289 | 0.0500 |
| Hinny | nprobe=192 | 100 | 0.9998 | 10,588 | 0.0936 | 0.1470 |
| Hinny | nprobe=231 | 10 | 1.0000 | 32,019 | 0.0303 | 0.0502 |
| Hinny | nprobe=231 | 100 | 0.9998 | 10,565 | 0.0940 | 0.1483 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.2135 | 212,009 | 0.0046 | 0.0064 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.1272 | 109,269 | 0.0082 | 0.0238 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 0.3255 | 136,934 | 0.0067 | 0.0219 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.2175 | 70,049 | 0.0125 | 0.0383 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 0.5030 | 108,904 | 0.0088 | 0.0145 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.3360 | 45,827 | 0.0183 | 0.0539 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 0.6850 | 70,221 | 0.0136 | 0.0224 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.4965 | 29,585 | 0.0314 | 0.0725 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 0.8130 | 42,784 | 0.0227 | 0.0348 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.6639 | 15,920 | 0.0582 | 0.1225 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 0.8675 | 22,495 | 0.0419 | 0.0813 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.8017 | 10,772 | 0.0909 | 0.1456 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 0.8730 | 12,607 | 0.0784 | 0.1013 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.8790 | 7,012 | 0.1400 | 0.1812 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 0.8335 | 6,633 | 0.1506 | 0.1713 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.8832 | 4,429 | 0.2254 | 0.2546 |
| RaBitQ FP16 | nprobe=164, k_factor=4 | 10 | 0.8295 | 5,137 | 0.1934 | 0.2242 |
| RaBitQ FP16 | nprobe=164, k_factor=4 | 100 | 0.8745 | 3,617 | 0.2752 | 0.3113 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.2135 | 154,991 | 0.0059 | 0.0142 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.1272 | 46,893 | 0.0196 | 0.0520 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 0.3255 | 109,877 | 0.0083 | 0.0185 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.2175 | 38,433 | 0.0230 | 0.0718 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 0.5035 | 77,717 | 0.0118 | 0.0230 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.3360 | 28,456 | 0.0298 | 0.1033 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 0.6985 | 48,529 | 0.0200 | 0.0343 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.4974 | 17,250 | 0.0494 | 0.1673 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 0.8470 | 28,193 | 0.0340 | 0.0610 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.6675 | 9,259 | 0.0980 | 0.2129 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 0.9280 | 16,461 | 0.0584 | 0.1042 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.8080 | 5,072 | 0.1955 | 0.3110 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 0.9645 | 10,087 | 0.0977 | 0.1240 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.9083 | 3,180 | 0.3133 | 0.4315 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 0.9630 | 5,738 | 0.1735 | 0.2030 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9700 | 2,217 | 0.4489 | 0.5287 |
| RaBitQ FP16 | nprobe=164, k_factor=16 | 10 | 0.9610 | 4,385 | 0.2170 | 0.4626 |
| RaBitQ FP16 | nprobe=164, k_factor=16 | 100 | 0.9780 | 1,949 | 0.5119 | 0.5736 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.2135 | 213,169 | 0.0045 | 0.0065 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.1272 | 100,913 | 0.0088 | 0.0279 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 0.3255 | 157,859 | 0.0062 | 0.0086 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.2175 | 74,886 | 0.0119 | 0.0347 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 0.5030 | 112,179 | 0.0087 | 0.0123 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.3360 | 52,413 | 0.0167 | 0.0415 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 0.6850 | 73,436 | 0.0132 | 0.0172 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.4965 | 30,475 | 0.0300 | 0.0674 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 0.8130 | 44,930 | 0.0219 | 0.0286 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.6639 | 18,292 | 0.0512 | 0.0851 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 0.8675 | 24,400 | 0.0403 | 0.0520 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.8017 | 11,139 | 0.0883 | 0.1279 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 0.8730 | 13,054 | 0.0761 | 0.0918 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.8790 | 7,101 | 0.1392 | 0.1781 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 0.8335 | 6,719 | 0.1490 | 0.1627 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.8832 | 4,474 | 0.2232 | 0.2502 |
| RaBitQ FP32 | nprobe=164, k_factor=4 | 10 | 0.8295 | 4,939 | 0.1938 | 0.3767 |
| RaBitQ FP32 | nprobe=164, k_factor=4 | 100 | 0.8745 | 3,398 | 0.2783 | 0.5576 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.2135 | 158,735 | 0.0057 | 0.0140 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.1272 | 48,153 | 0.0194 | 0.0454 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 0.3255 | 116,049 | 0.0080 | 0.0165 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.2175 | 38,928 | 0.0230 | 0.0668 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 0.5035 | 78,517 | 0.0116 | 0.0222 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.3360 | 28,006 | 0.0306 | 0.0971 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 0.6985 | 47,141 | 0.0205 | 0.0383 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.4974 | 17,763 | 0.0484 | 0.1550 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 0.8470 | 29,401 | 0.0329 | 0.0490 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.6675 | 9,716 | 0.0938 | 0.2068 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 0.9280 | 17,559 | 0.0562 | 0.0744 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8080 | 5,270 | 0.1899 | 0.2938 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 0.9645 | 10,314 | 0.0955 | 0.1216 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9083 | 3,257 | 0.3068 | 0.4172 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 0.9630 | 5,806 | 0.1717 | 0.1968 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9700 | 2,238 | 0.4452 | 0.5275 |
| RaBitQ FP32 | nprobe=164, k_factor=16 | 10 | 0.9610 | 4,589 | 0.2162 | 0.2483 |
| RaBitQ FP32 | nprobe=164, k_factor=16 | 100 | 0.9780 | 1,954 | 0.5111 | 0.5679 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.2135 | 210,368 | 0.0046 | 0.0060 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.1272 | 154,003 | 0.0060 | 0.0144 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.3250 | 184,051 | 0.0054 | 0.0069 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.2175 | 107,900 | 0.0079 | 0.0292 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.5015 | 164,719 | 0.0059 | 0.0100 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.3358 | 89,001 | 0.0100 | 0.0246 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.6770 | 135,042 | 0.0072 | 0.0098 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.4959 | 58,937 | 0.0163 | 0.0296 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.7815 | 111,434 | 0.0088 | 0.0122 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.6582 | 41,045 | 0.0246 | 0.0349 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.8260 | 78,913 | 0.0124 | 0.0165 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.7939 | 30,814 | 0.0323 | 0.0430 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.8435 | 55,464 | 0.0179 | 0.0231 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.8798 | 23,971 | 0.0417 | 0.0493 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.8420 | 35,162 | 0.0285 | 0.0320 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.9187 | 17,203 | 0.0569 | 0.0783 |
| PQ FP32 | nprobe=164, k_factor=4 | 10 | 0.8410 | 28,047 | 0.0353 | 0.0448 |
| PQ FP32 | nprobe=164, k_factor=4 | 100 | 0.9227 | 15,289 | 0.0649 | 0.0842 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.2135 | 188,214 | 0.0049 | 0.0100 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.1272 | 127,619 | 0.0074 | 0.0156 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 0.3255 | 153,813 | 0.0059 | 0.0116 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.2175 | 102,966 | 0.0089 | 0.0210 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 0.5035 | 123,686 | 0.0075 | 0.0134 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.3360 | 78,938 | 0.0113 | 0.0287 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 0.6985 | 91,271 | 0.0109 | 0.0162 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.4973 | 49,379 | 0.0179 | 0.0626 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 0.8455 | 72,456 | 0.0136 | 0.0193 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.6661 | 27,698 | 0.0336 | 0.0756 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 0.9280 | 54,880 | 0.0182 | 0.0225 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8015 | 15,255 | 0.0647 | 0.0960 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 0.9610 | 38,977 | 0.0255 | 0.0321 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.8993 | 11,789 | 0.0846 | 0.0999 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 0.9650 | 26,210 | 0.0382 | 0.0432 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9569 | 9,205 | 0.1081 | 0.1291 |
| PQ FP32 | nprobe=164, k_factor=16 | 10 | 0.9650 | 22,010 | 0.0452 | 0.0493 |
| PQ FP32 | nprobe=164, k_factor=16 | 100 | 0.9651 | 8,365 | 0.1203 | 0.1319 |
| IVFFlat | nprobe=1 | 10 | 0.2135 | 331,556 | 0.0029 | 0.0046 |
| IVFFlat | nprobe=1 | 100 | 0.1272 | 254,461 | 0.0036 | 0.0089 |
| IVFFlat | nprobe=2 | 10 | 0.3255 | 272,264 | 0.0035 | 0.0072 |
| IVFFlat | nprobe=2 | 100 | 0.2175 | 193,203 | 0.0047 | 0.0113 |
| IVFFlat | nprobe=4 | 10 | 0.5035 | 199,294 | 0.0044 | 0.0125 |
| IVFFlat | nprobe=4 | 100 | 0.3360 | 129,265 | 0.0066 | 0.0177 |
| IVFFlat | nprobe=8 | 10 | 0.6990 | 143,549 | 0.0062 | 0.0197 |
| IVFFlat | nprobe=8 | 100 | 0.4974 | 86,236 | 0.0106 | 0.0274 |
| IVFFlat | nprobe=16 | 10 | 0.8490 | 78,015 | 0.0112 | 0.0318 |
| IVFFlat | nprobe=16 | 100 | 0.6684 | 52,973 | 0.0172 | 0.0431 |
| IVFFlat | nprobe=32 | 10 | 0.9405 | 35,203 | 0.0259 | 0.0688 |
| IVFFlat | nprobe=32 | 100 | 0.8149 | 28,720 | 0.0327 | 0.0734 |
| IVFFlat | nprobe=64 | 10 | 0.9865 | 14,686 | 0.0625 | 0.1436 |
| IVFFlat | nprobe=64 | 100 | 0.9208 | 14,341 | 0.0670 | 0.1198 |
| IVFFlat | nprobe=128 | 10 | 1.0000 | 7,111 | 0.1407 | 0.1857 |
| IVFFlat | nprobe=128 | 100 | 0.9888 | 6,536 | 0.1525 | 0.1960 |
| IVFFlat | nprobe=164 | 10 | 1.0000 | 4,769 | 0.2042 | 0.2932 |
| IVFFlat | nprobe=164 | 100 | 1.0000 | 4,648 | 0.2082 | 0.3452 |
| HNSWFlat | efSearch=16 | 10 | 0.9090 | 117,650 | 0.0083 | 0.0113 |
| HNSWFlat | efSearch=16 | 100 | 0.6758 | 51,819 | 0.0190 | 0.0250 |
| HNSWFlat | efSearch=64 | 10 | 0.9915 | 36,746 | 0.0270 | 0.0337 |
| HNSWFlat | efSearch=64 | 100 | 0.9482 | 25,733 | 0.0386 | 0.0500 |
| HNSWFlat | efSearch=256 | 10 | 0.9995 | 8,513 | 0.1171 | 0.1466 |
| HNSWFlat | efSearch=256 | 100 | 0.9969 | 8,049 | 0.1243 | 0.1454 |
| HNSWFlat | efSearch=1024 | 10 | 1.0000 | 1,238 | 0.8034 | 0.8895 |
| HNSWFlat | efSearch=1024 | 100 | 0.9994 | 1,191 | 0.8226 | 1.1180 |
| USearch FP16 | expansion_search=16 | 10 | 0.9085 | 6,789 | 0.1428 | 0.2119 |
| USearch FP16 | expansion_search=16 | 100 | 0.9787 | 1,722 | 0.5787 | 0.8398 |
| USearch FP16 | expansion_search=64 | 10 | 0.9875 | 2,265 | 0.4260 | 0.8906 |
| USearch FP16 | expansion_search=64 | 100 | 0.9787 | 1,722 | 0.5848 | 0.8308 |
| USearch FP16 | expansion_search=256 | 10 | 0.9980 | 872 | 1.1447 | 1.5434 |
| USearch FP16 | expansion_search=256 | 100 | 0.9971 | 881 | 1.1486 | 1.4692 |
| USearch FP16 | expansion_search=1024 | 10 | 0.9995 | 384 | 2.6002 | 3.3850 |
| USearch FP16 | expansion_search=1024 | 100 | 0.9997 | 325 | 3.0269 | 4.8993 |
| FlatIP | exhaustive | 10 | 1.0000 | 3,833 | 0.2531 | 0.3632 |
| FlatIP | exhaustive | 100 | 1.0000 | 3,440 | 0.2831 | 0.3916 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.2075 | 178,261 | 0.0054 | 0.0100 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.1254 | 119,276 | 0.0077 | 0.0155 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.3090 | 150,823 | 0.0065 | 0.0082 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.2160 | 94,552 | 0.0102 | 0.0175 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.3795 | 126,394 | 0.0077 | 0.0103 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.2768 | 74,878 | 0.0126 | 0.0235 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.4335 | 108,726 | 0.0088 | 0.0138 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.3301 | 67,648 | 0.0145 | 0.0216 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.5000 | 90,995 | 0.0106 | 0.0165 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.4105 | 55,107 | 0.0176 | 0.0268 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.5345 | 78,169 | 0.0125 | 0.0165 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.4698 | 45,799 | 0.0212 | 0.0326 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.5740 | 56,450 | 0.0171 | 0.0243 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.5434 | 35,245 | 0.0271 | 0.0458 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.5940 | 46,284 | 0.0208 | 0.0297 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.5870 | 30,257 | 0.0322 | 0.0452 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.6140 | 32,567 | 0.0299 | 0.0401 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.6270 | 22,353 | 0.0438 | 0.0615 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.6110 | 25,617 | 0.0383 | 0.0485 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.6429 | 17,868 | 0.0551 | 0.0773 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.6010 | 17,364 | 0.0567 | 0.0713 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.6468 | 13,286 | 0.0740 | 0.0996 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.5980 | 13,356 | 0.0743 | 0.0883 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.6391 | 10,731 | 0.0922 | 0.1181 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.5935 | 8,944 | 0.1108 | 0.1364 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.6179 | 6,691 | 0.1405 | 0.3105 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.5860 | 6,622 | 0.1495 | 0.1765 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.6027 | 5,831 | 0.1702 | 0.2075 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=1 | 10 | 0.5820 | 4,760 | 0.1938 | 0.4051 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=1 | 100 | 0.5949 | 4,328 | 0.2282 | 0.2630 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.2105 | 143,578 | 0.0067 | 0.0103 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.1254 | 83,780 | 0.0107 | 0.0266 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 0.3300 | 114,946 | 0.0084 | 0.0140 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.2167 | 58,230 | 0.0151 | 0.0417 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 0.4200 | 98,441 | 0.0099 | 0.0160 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.2790 | 49,427 | 0.0179 | 0.0526 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 0.4970 | 100,724 | 0.0095 | 0.0166 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.3347 | 46,223 | 0.0188 | 0.0541 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 0.6000 | 77,420 | 0.0125 | 0.0185 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.4235 | 35,008 | 0.0259 | 0.0672 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 0.6755 | 65,417 | 0.0148 | 0.0215 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.4917 | 26,969 | 0.0339 | 0.0742 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 0.7555 | 50,288 | 0.0195 | 0.0257 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.5814 | 21,498 | 0.0446 | 0.0860 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 0.8010 | 40,040 | 0.0243 | 0.0351 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.6414 | 16,838 | 0.0572 | 0.1000 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 0.8470 | 28,894 | 0.0334 | 0.0485 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.7170 | 12,635 | 0.0770 | 0.1211 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 0.8605 | 23,112 | 0.0426 | 0.0562 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.7643 | 10,105 | 0.0964 | 0.1420 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 0.8730 | 15,541 | 0.0621 | 0.1216 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.8156 | 7,277 | 0.1339 | 0.2448 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 0.8775 | 11,868 | 0.0830 | 0.1105 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.8387 | 6,206 | 0.1573 | 0.2217 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 0.8760 | 7,910 | 0.1253 | 0.1478 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.8628 | 4,490 | 0.2134 | 0.3283 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 0.8730 | 6,046 | 0.1614 | 0.2830 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.8677 | 4,040 | 0.2452 | 0.2968 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=4 | 10 | 0.8700 | 4,617 | 0.2126 | 0.3058 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=4 | 100 | 0.8690 | 3,335 | 0.2993 | 0.3375 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.2105 | 119,824 | 0.0076 | 0.0178 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.1254 | 43,017 | 0.0212 | 0.0629 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 0.3310 | 94,690 | 0.0097 | 0.0208 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.2168 | 30,840 | 0.0293 | 0.0868 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 0.4230 | 76,004 | 0.0117 | 0.0282 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.2792 | 29,877 | 0.0290 | 0.0911 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 0.5020 | 62,968 | 0.0146 | 0.0329 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.3352 | 26,624 | 0.0320 | 0.1077 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 0.6140 | 51,818 | 0.0187 | 0.0386 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.4265 | 20,830 | 0.0405 | 0.1524 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 0.6935 | 40,170 | 0.0239 | 0.0441 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.4978 | 16,131 | 0.0530 | 0.1761 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 0.7840 | 28,217 | 0.0339 | 0.0583 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.5967 | 11,525 | 0.0770 | 0.1950 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 0.8345 | 26,691 | 0.0358 | 0.0573 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.6627 | 9,577 | 0.0955 | 0.2074 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 0.8940 | 20,295 | 0.0477 | 0.0763 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.7356 | 6,327 | 0.1512 | 0.2778 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 0.9150 | 15,821 | 0.0625 | 0.0948 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.7770 | 5,070 | 0.1930 | 0.3071 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 0.9395 | 12,254 | 0.0807 | 0.1040 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.8307 | 3,839 | 0.2573 | 0.3789 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 0.9505 | 9,837 | 0.1010 | 0.1296 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.8588 | 3,047 | 0.3234 | 0.4705 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 0.9575 | 6,448 | 0.1509 | 0.2095 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.8952 | 2,490 | 0.3974 | 0.5174 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 0.9570 | 5,613 | 0.1784 | 0.1975 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9090 | 2,090 | 0.4756 | 0.5750 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=16 | 10 | 0.9560 | 4,311 | 0.2303 | 0.2710 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=16 | 100 | 0.9161 | 1,854 | 0.5388 | 0.6299 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.2105 | 81,214 | 0.0110 | 0.0304 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 0.3310 | 62,011 | 0.0139 | 0.0546 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 0.4235 | 51,034 | 0.0168 | 0.0561 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 0.5030 | 45,276 | 0.0190 | 0.0582 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 0.6170 | 34,414 | 0.0255 | 0.0718 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 0.6990 | 25,371 | 0.0342 | 0.0907 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 0.7935 | 19,186 | 0.0492 | 0.1068 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 0.8415 | 14,264 | 0.0671 | 0.1306 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 0.9005 | 11,195 | 0.0841 | 0.1492 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 0.9245 | 8,908 | 0.1078 | 0.1699 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 0.9525 | 6,490 | 0.1518 | 0.2209 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 0.9635 | 5,517 | 0.1798 | 0.2441 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 0.9745 | 4,236 | 0.2326 | 0.3060 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 0.9755 | 3,543 | 0.2818 | 0.3302 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=64 | 10 | 0.9750 | 2,921 | 0.3401 | 0.4017 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=128 | 10 | 0.9770 | 2,456 | 0.4051 | 0.4783 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=128 | 10 | 0.9770 | 2,171 | 0.4596 | 0.5332 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=256 | 10 | 0.9790 | 1,658 | 0.6037 | 0.7141 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=256 | 10 | 0.9795 | 1,437 | 0.6949 | 0.8211 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=512 | 10 | 0.9805 | 916 | 1.0899 | 1.2553 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=1024 | 10 | 0.9810 | 606 | 1.6330 | 1.8758 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=2048 | 10 | 0.9820 | 409 | 2.3978 | 2.9012 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=2675 | 10 | 1.0000 | 358 | 2.7277 | 3.3771 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=32 | 100 | 0.9204 | 1,247 | 0.8015 | 0.9276 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=64 | 100 | 0.9237 | 779 | 1.2727 | 1.5024 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=128 | 100 | 0.9272 | 513 | 1.9062 | 2.7105 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=256 | 100 | 0.9379 | 370 | 2.6287 | 3.3947 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=268 | 100 | 0.9998 | 356 | 2.7445 | 3.3916 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.1410 | 72,693 | 0.0135 | 0.0170 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.0607 | 68,708 | 0.0145 | 0.0168 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.2360 | 67,880 | 0.0147 | 0.0183 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.1088 | 59,693 | 0.0163 | 0.0252 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.3005 | 60,003 | 0.0162 | 0.0363 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.1566 | 52,324 | 0.0189 | 0.0265 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.3590 | 57,717 | 0.0174 | 0.0238 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.1961 | 45,641 | 0.0217 | 0.0293 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.4260 | 48,996 | 0.0206 | 0.0244 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.2631 | 38,508 | 0.0255 | 0.0325 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.4665 | 45,074 | 0.0223 | 0.0331 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.3136 | 34,096 | 0.0288 | 0.0410 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.5260 | 36,834 | 0.0272 | 0.0312 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.3948 | 28,642 | 0.0348 | 0.0421 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.5515 | 31,731 | 0.0315 | 0.0443 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.4487 | 24,684 | 0.0402 | 0.0493 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.5855 | 25,524 | 0.0373 | 0.0900 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.5238 | 20,774 | 0.0461 | 0.0929 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.6025 | 21,337 | 0.0442 | 0.1171 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.5662 | 17,390 | 0.0552 | 0.1199 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.6250 | 16,081 | 0.0602 | 0.1025 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.6168 | 13,578 | 0.0724 | 0.0964 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.6290 | 12,727 | 0.0769 | 0.1239 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.6409 | 11,063 | 0.0885 | 0.1131 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.6420 | 9,345 | 0.1049 | 0.1538 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.6677 | 8,234 | 0.1199 | 0.1641 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.6465 | 4,688 | 0.1901 | 1.0631 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.6798 | 5,747 | 0.1637 | 0.3521 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.6430 | 4,910 | 0.2010 | 0.2681 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.6888 | 4,502 | 0.2197 | 0.2768 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.6420 | 3,867 | 0.2567 | 0.3013 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.6877 | 3,471 | 0.2820 | 0.3891 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.6375 | 1,892 | 0.4297 | 2.6585 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.6827 | 1,931 | 0.4586 | 1.5446 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.6245 | 1,414 | 0.6552 | 2.5638 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.6635 | 1,388 | 0.6802 | 2.4010 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.6085 | 732 | 1.2349 | 3.8315 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.6267 | 682 | 1.2865 | 4.6834 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=1 | 10 | 0.6095 | 644 | 1.4135 | 4.6896 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=1 | 100 | 0.6243 | 631 | 1.4550 | 4.4162 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.1410 | 44,334 | 0.0184 | 0.0377 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.0607 | 43,708 | 0.0226 | 0.0317 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.2370 | 46,459 | 0.0202 | 0.0797 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.1088 | 23,315 | 0.0266 | 0.0931 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.3085 | 41,719 | 0.0234 | 0.0335 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.1566 | 28,743 | 0.0287 | 0.0907 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.3735 | 31,595 | 0.0178 | 0.1137 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.1961 | 31,190 | 0.0315 | 0.0433 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.4565 | 32,224 | 0.0219 | 0.1694 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.2631 | 27,865 | 0.0355 | 0.0538 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.5190 | 30,633 | 0.0320 | 0.0413 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.3144 | 21,064 | 0.0390 | 0.3588 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 0.6095 | 26,592 | 0.0363 | 0.0554 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.3992 | 13,109 | 0.0477 | 0.3949 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 0.6595 | 25,967 | 0.0320 | 0.0973 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.4587 | 16,446 | 0.0557 | 0.1346 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 0.7340 | 21,146 | 0.0428 | 0.1208 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.5435 | 10,980 | 0.0863 | 0.1707 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 0.7775 | 15,870 | 0.0620 | 0.1026 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.5919 | 8,239 | 0.1054 | 0.5320 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 0.8230 | 11,579 | 0.0843 | 0.1114 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.6542 | 5,963 | 0.1333 | 0.4794 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 0.8510 | 9,998 | 0.0878 | 0.1601 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.6926 | 5,796 | 0.1648 | 0.3545 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 0.8745 | 5,709 | 0.1504 | 0.8565 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.7491 | 4,161 | 0.2134 | 0.8987 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 0.8880 | 4,801 | 0.1936 | 0.5829 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.7820 | 3,790 | 0.2581 | 0.4499 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 0.8975 | 3,203 | 0.2754 | 1.6918 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.8239 | 2,536 | 0.3294 | 1.6337 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 0.9035 | 2,443 | 0.3583 | 0.9794 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.8480 | 2,092 | 0.4394 | 1.6971 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 0.9060 | 2,086 | 0.4418 | 1.9841 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.8630 | 1,600 | 0.5410 | 2.1867 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 0.9070 | 1,331 | 0.6723 | 2.7616 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.8875 | 1,154 | 0.7694 | 3.2955 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 0.8970 | 635 | 1.3190 | 4.7658 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.8912 | 560 | 1.5650 | 5.3010 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=4 | 10 | 0.8965 | 463 | 1.8911 | 5.2230 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=4 | 100 | 0.8908 | 452 | 2.0125 | 5.0838 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.1410 | 53,249 | 0.0176 | 0.0268 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.0607 | 25,431 | 0.0372 | 0.0919 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.2370 | 46,711 | 0.0203 | 0.0367 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.1088 | 25,034 | 0.0390 | 0.0550 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.3085 | 40,758 | 0.0248 | 0.0311 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.1566 | 22,850 | 0.0430 | 0.0643 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.3735 | 39,631 | 0.0244 | 0.0308 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.1961 | 23,463 | 0.0425 | 0.0545 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.4565 | 37,572 | 0.0257 | 0.0346 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.2631 | 14,406 | 0.0486 | 0.1412 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.5205 | 18,964 | 0.0370 | 0.1253 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.3144 | 15,979 | 0.0598 | 0.1033 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 0.6135 | 22,567 | 0.0435 | 0.0569 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.3992 | 13,671 | 0.0705 | 0.1063 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 0.6665 | 16,371 | 0.0612 | 0.0725 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.4588 | 9,546 | 0.0977 | 0.1738 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 0.7450 | 11,850 | 0.0784 | 0.1624 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.5460 | 6,619 | 0.1428 | 0.2395 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 0.7960 | 9,412 | 0.1006 | 0.1663 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.5985 | 5,220 | 0.1568 | 0.3278 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 0.8480 | 5,961 | 0.1195 | 0.5959 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.6724 | 4,534 | 0.2047 | 0.4308 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 0.8810 | 5,607 | 0.1540 | 0.3831 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.7143 | 3,188 | 0.3025 | 0.4770 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 0.9145 | 5,188 | 0.1890 | 0.2673 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.7661 | 2,817 | 0.3478 | 0.5133 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 0.9355 | 4,103 | 0.2395 | 0.3023 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.7912 | 2,194 | 0.4477 | 0.5511 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 0.9555 | 3,052 | 0.3039 | 0.4332 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.8343 | 1,741 | 0.5418 | 1.0853 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 0.9660 | 2,158 | 0.4303 | 0.7880 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.8605 | 1,629 | 0.6061 | 0.7514 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 0.9710 | 2,781 | 0.3505 | 0.4900 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.8778 | 1,606 | 0.5896 | 1.0193 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 0.9780 | 1,730 | 0.5326 | 0.9564 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9103 | 598 | 1.4649 | 5.3843 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 0.9720 | 375 | 2.1548 | 9.0009 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9315 | 284 | 2.9529 | 9.1729 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=16 | 10 | 0.9720 | 340 | 2.3499 | 11.6293 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=16 | 100 | 0.9322 | 250 | 2.9488 | 16.3378 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.1410 | 26,580 | 0.0371 | 0.0465 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.2370 | 24,566 | 0.0401 | 0.0546 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.3085 | 17,329 | 0.0453 | 0.3455 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.3735 | 14,452 | 0.0478 | 0.2720 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.4565 | 10,008 | 0.0561 | 0.5338 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.5205 | 19,615 | 0.0490 | 0.0734 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 0.6135 | 15,236 | 0.0624 | 0.1141 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 0.6680 | 11,471 | 0.0811 | 0.1731 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 0.7470 | 8,198 | 0.1093 | 0.2748 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 0.7995 | 7,990 | 0.1194 | 0.1876 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 0.8500 | 5,888 | 0.1686 | 0.2348 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 0.8840 | 5,037 | 0.1974 | 0.2463 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 0.9200 | 3,918 | 0.2535 | 0.3048 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 0.9400 | 3,317 | 0.2835 | 0.4841 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 0.9615 | 3,025 | 0.3234 | 0.4871 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 0.9725 | 2,449 | 0.3962 | 0.8325 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 0.9785 | 2,129 | 0.4634 | 0.5841 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 0.9885 | 1,384 | 0.6626 | 1.2469 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 0.9895 | 857 | 1.1576 | 1.4012 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=64 | 10 | 0.9895 | 678 | 1.4307 | 1.9625 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=128 | 10 | 0.9910 | 682 | 1.4282 | 2.0489 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=128 | 10 | 0.9910 | 604 | 1.6347 | 2.0059 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=32 | 100 | 0.9355 | 481 | 2.0540 | 2.5577 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=64 | 100 | 0.9387 | 385 | 2.5680 | 3.3712 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=128 | 100 | 0.9416 | 295 | 3.3680 | 3.9620 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=256 | 100 | 0.9514 | 216 | 4.5497 | 6.4691 |
| RaBitQ FP16, matched bytes | nprobe=1172, k_factor=268 | 100 | 0.9998 | 208 | 4.7663 | 5.8327 |

## GloVe-200

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 0.9975 | 2,710 | 0.3622 | 0.5420 |
| Hinny | auto | 100 | 0.9971 | 1,542 | 0.6480 | 0.9740 |
| Hinny | nprobe=1 | 10 | 0.0380 | 62,367 | 0.0156 | 0.0218 |
| Hinny | nprobe=1 | 100 | 0.0278 | 20,656 | 0.0419 | 0.0961 |
| Hinny | nprobe=2 | 10 | 0.0645 | 44,251 | 0.0215 | 0.0399 |
| Hinny | nprobe=2 | 100 | 0.0483 | 19,557 | 0.0493 | 0.0649 |
| Hinny | nprobe=3 | 10 | 0.0870 | 42,967 | 0.0228 | 0.0313 |
| Hinny | nprobe=3 | 100 | 0.0680 | 17,257 | 0.0569 | 0.0791 |
| Hinny | nprobe=4 | 10 | 0.1155 | 37,032 | 0.0255 | 0.0514 |
| Hinny | nprobe=4 | 100 | 0.0930 | 15,475 | 0.0631 | 0.0908 |
| Hinny | nprobe=6 | 10 | 0.1965 | 32,090 | 0.0306 | 0.0455 |
| Hinny | nprobe=6 | 100 | 0.1563 | 12,882 | 0.0738 | 0.1398 |
| Hinny | nprobe=8 | 10 | 0.2380 | 26,688 | 0.0369 | 0.0559 |
| Hinny | nprobe=8 | 100 | 0.1928 | 11,569 | 0.0851 | 0.1122 |
| Hinny | nprobe=12 | 10 | 0.3195 | 22,170 | 0.0456 | 0.0653 |
| Hinny | nprobe=12 | 100 | 0.2593 | 9,788 | 0.1024 | 0.1346 |
| Hinny | nprobe=16 | 10 | 0.3900 | 19,701 | 0.0502 | 0.0908 |
| Hinny | nprobe=16 | 100 | 0.3165 | 8,775 | 0.1157 | 0.1470 |
| Hinny | nprobe=24 | 10 | 0.4785 | 16,081 | 0.0618 | 0.1041 |
| Hinny | nprobe=24 | 100 | 0.3954 | 7,188 | 0.1410 | 0.1816 |
| Hinny | nprobe=32 | 10 | 0.5420 | 14,918 | 0.0675 | 0.0946 |
| Hinny | nprobe=32 | 100 | 0.4496 | 6,270 | 0.1627 | 0.2205 |
| Hinny | nprobe=48 | 10 | 0.6390 | 11,534 | 0.0860 | 0.1326 |
| Hinny | nprobe=48 | 100 | 0.5477 | 4,328 | 0.2263 | 0.4371 |
| Hinny | nprobe=64 | 10 | 0.7005 | 8,356 | 0.1105 | 0.3496 |
| Hinny | nprobe=64 | 100 | 0.6189 | 3,676 | 0.2617 | 0.6572 |
| Hinny | nprobe=96 | 10 | 0.8055 | 6,811 | 0.1401 | 0.3446 |
| Hinny | nprobe=96 | 100 | 0.7222 | 2,970 | 0.3258 | 0.7383 |
| Hinny | nprobe=128 | 10 | 0.8585 | 5,459 | 0.1715 | 0.4525 |
| Hinny | nprobe=128 | 100 | 0.7922 | 2,678 | 0.3733 | 0.6831 |
| Hinny | nprobe=192 | 10 | 0.9310 | 4,347 | 0.2203 | 0.5020 |
| Hinny | nprobe=192 | 100 | 0.8858 | 2,018 | 0.4861 | 0.9300 |
| Hinny | nprobe=256 | 10 | 0.9610 | 3,356 | 0.2776 | 0.6332 |
| Hinny | nprobe=256 | 100 | 0.9459 | 1,631 | 0.6050 | 1.0762 |
| Hinny | nprobe=320 | 10 | 0.9835 | 2,735 | 0.3385 | 0.7482 |
| Hinny | nprobe=320 | 100 | 0.9809 | 1,468 | 0.6713 | 1.2128 |
| Hinny | nprobe=447 | 10 | 0.9995 | 2,425 | 0.3980 | 0.6438 |
| Hinny | nprobe=447 | 100 | 0.9996 | 1,377 | 0.7307 | 1.0670 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.3025 | 58,610 | 0.0157 | 0.0571 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.2406 | 16,180 | 0.0620 | 0.1278 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 0.4140 | 42,490 | 0.0218 | 0.0637 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.3268 | 12,528 | 0.0797 | 0.1331 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 0.4910 | 35,208 | 0.0274 | 0.0630 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.4254 | 9,291 | 0.1054 | 0.2043 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 0.5530 | 25,360 | 0.0384 | 0.0759 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.5108 | 8,414 | 0.1182 | 0.1770 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 0.6120 | 17,348 | 0.0573 | 0.0929 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.6064 | 6,515 | 0.1502 | 0.2274 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 0.6780 | 10,380 | 0.0952 | 0.1477 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.6851 | 4,950 | 0.1997 | 0.2744 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 0.7195 | 5,843 | 0.1709 | 0.2480 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.7494 | 3,430 | 0.2895 | 0.4076 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 0.7605 | 3,325 | 0.2983 | 0.4092 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.7973 | 2,279 | 0.4314 | 0.5715 |
| RaBitQ FP16 | nprobe=316, k_factor=4 | 10 | 0.7835 | 1,568 | 0.6195 | 0.9441 |
| RaBitQ FP16 | nprobe=316, k_factor=4 | 100 | 0.8210 | 1,215 | 0.8102 | 0.9866 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.3100 | 28,459 | 0.0336 | 0.0740 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.2407 | 9,795 | 0.0952 | 0.2156 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 0.4265 | 25,024 | 0.0384 | 0.0805 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.3276 | 6,048 | 0.1636 | 0.3295 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 0.5160 | 19,975 | 0.0487 | 0.0962 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.4294 | 4,250 | 0.2453 | 0.3783 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 0.5945 | 14,859 | 0.0654 | 0.1116 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.5217 | 3,256 | 0.3051 | 0.4641 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 0.6745 | 11,468 | 0.0866 | 0.1321 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.6320 | 2,591 | 0.3864 | 0.5121 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 0.7640 | 7,670 | 0.1292 | 0.1943 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.7359 | 2,066 | 0.4810 | 0.6516 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 0.8325 | 4,895 | 0.2038 | 0.2802 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.8313 | 1,752 | 0.5732 | 0.6582 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 0.8970 | 3,270 | 0.3050 | 0.4561 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9141 | 1,301 | 0.7659 | 0.9226 |
| RaBitQ FP16 | nprobe=316, k_factor=16 | 10 | 0.9370 | 1,386 | 0.6809 | 1.1487 |
| RaBitQ FP16 | nprobe=316, k_factor=16 | 100 | 0.9655 | 870 | 1.1322 | 1.4355 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.3025 | 74,109 | 0.0134 | 0.0172 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.2406 | 17,014 | 0.0607 | 0.0993 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 0.4140 | 50,196 | 0.0187 | 0.0542 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.3268 | 13,060 | 0.0755 | 0.1307 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 0.4910 | 42,372 | 0.0236 | 0.0338 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.4254 | 10,750 | 0.0931 | 0.1320 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 0.5530 | 27,913 | 0.0347 | 0.0733 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.5108 | 8,470 | 0.1175 | 0.1700 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 0.6120 | 18,185 | 0.0541 | 0.0956 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.6064 | 6,901 | 0.1445 | 0.1854 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 0.6780 | 11,322 | 0.0893 | 0.1101 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.6851 | 5,175 | 0.1932 | 0.2438 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 0.7195 | 6,288 | 0.1583 | 0.2987 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.7494 | 3,649 | 0.2714 | 0.3818 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 0.7605 | 3,602 | 0.2750 | 0.4890 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.7973 | 2,564 | 0.3905 | 0.4544 |
| RaBitQ FP32 | nprobe=316, k_factor=4 | 10 | 0.7835 | 1,754 | 0.5625 | 0.7413 |
| RaBitQ FP32 | nprobe=316, k_factor=4 | 100 | 0.8210 | 1,406 | 0.7030 | 0.9081 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.3100 | 34,053 | 0.0295 | 0.0384 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.2407 | 11,093 | 0.0821 | 0.1899 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 0.4265 | 28,275 | 0.0355 | 0.0442 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.3276 | 6,492 | 0.1524 | 0.2578 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 0.5160 | 21,061 | 0.0474 | 0.0693 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.4294 | 4,408 | 0.2406 | 0.3066 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 0.5945 | 15,967 | 0.0611 | 0.0950 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.5217 | 3,283 | 0.3099 | 0.3768 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 0.6745 | 12,118 | 0.0821 | 0.1083 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.6320 | 2,619 | 0.3846 | 0.4535 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 0.7640 | 8,366 | 0.1197 | 0.1449 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.7360 | 2,136 | 0.4710 | 0.5357 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 0.8325 | 5,177 | 0.1907 | 0.3198 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.8314 | 1,701 | 0.5906 | 0.6569 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 0.8970 | 3,102 | 0.3211 | 0.4399 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9142 | 1,300 | 0.7679 | 0.8597 |
| RaBitQ FP32 | nprobe=316, k_factor=16 | 10 | 0.9370 | 1,625 | 0.6107 | 0.7771 |
| RaBitQ FP32 | nprobe=316, k_factor=16 | 100 | 0.9656 | 916 | 1.0912 | 1.1826 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.2575 | 86,441 | 0.0114 | 0.0170 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.2379 | 22,095 | 0.0486 | 0.0633 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.3425 | 77,628 | 0.0128 | 0.0163 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.3175 | 18,997 | 0.0529 | 0.0727 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.3865 | 62,515 | 0.0157 | 0.0213 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.3977 | 17,399 | 0.0570 | 0.0798 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.4295 | 54,298 | 0.0184 | 0.0264 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.4563 | 15,388 | 0.0645 | 0.0815 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.4625 | 41,012 | 0.0244 | 0.0320 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.5195 | 13,561 | 0.0731 | 0.0967 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.4870 | 29,228 | 0.0347 | 0.0474 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.5635 | 11,053 | 0.0890 | 0.1290 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.5005 | 19,159 | 0.0533 | 0.0735 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.5937 | 8,385 | 0.1169 | 0.1707 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.5130 | 12,268 | 0.0817 | 0.1203 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.6167 | 6,559 | 0.1515 | 0.2029 |
| PQ FP32 | nprobe=316, k_factor=4 | 10 | 0.5205 | 7,497 | 0.1325 | 0.1585 |
| PQ FP32 | nprobe=316, k_factor=4 | 100 | 0.6291 | 4,887 | 0.2034 | 0.2362 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.3010 | 41,153 | 0.0238 | 0.0372 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.2407 | 13,632 | 0.0656 | 0.1754 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 0.4060 | 37,328 | 0.0267 | 0.0305 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.3276 | 6,032 | 0.1550 | 0.3567 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 0.4750 | 20,401 | 0.0459 | 0.1273 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.4285 | 5,669 | 0.1880 | 0.2459 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 0.5340 | 29,386 | 0.0338 | 0.0422 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.5155 | 5,119 | 0.1915 | 0.2679 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 0.5890 | 22,766 | 0.0424 | 0.0841 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.6120 | 4,232 | 0.2306 | 0.3319 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 0.6330 | 16,891 | 0.0572 | 0.1116 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.6930 | 4,489 | 0.2214 | 0.2597 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 0.6660 | 14,425 | 0.0706 | 0.0837 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.7593 | 3,792 | 0.2613 | 0.3306 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 0.6925 | 9,724 | 0.1026 | 0.1479 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.8084 | 3,037 | 0.3206 | 0.4420 |
| PQ FP32 | nprobe=316, k_factor=16 | 10 | 0.7070 | 6,293 | 0.1571 | 0.1930 |
| PQ FP32 | nprobe=316, k_factor=16 | 100 | 0.8378 | 2,584 | 0.3845 | 0.4603 |
| IVFFlat | nprobe=1 | 10 | 0.3100 | 78,598 | 0.0120 | 0.0261 |
| IVFFlat | nprobe=1 | 100 | 0.2407 | 50,407 | 0.0194 | 0.0388 |
| IVFFlat | nprobe=2 | 10 | 0.4270 | 52,816 | 0.0183 | 0.0327 |
| IVFFlat | nprobe=2 | 100 | 0.3276 | 36,134 | 0.0274 | 0.0456 |
| IVFFlat | nprobe=4 | 10 | 0.5175 | 31,471 | 0.0316 | 0.0530 |
| IVFFlat | nprobe=4 | 100 | 0.4294 | 23,732 | 0.0420 | 0.0656 |
| IVFFlat | nprobe=8 | 10 | 0.5985 | 17,482 | 0.0581 | 0.0921 |
| IVFFlat | nprobe=8 | 100 | 0.5219 | 14,920 | 0.0685 | 0.1059 |
| IVFFlat | nprobe=16 | 10 | 0.6850 | 9,648 | 0.1057 | 0.1748 |
| IVFFlat | nprobe=16 | 100 | 0.6331 | 8,525 | 0.1199 | 0.1793 |
| IVFFlat | nprobe=32 | 10 | 0.7805 | 5,040 | 0.2066 | 0.3097 |
| IVFFlat | nprobe=32 | 100 | 0.7409 | 4,454 | 0.2285 | 0.3459 |
| IVFFlat | nprobe=64 | 10 | 0.8610 | 2,646 | 0.3943 | 0.6907 |
| IVFFlat | nprobe=64 | 100 | 0.8435 | 2,634 | 0.3974 | 0.5129 |
| IVFFlat | nprobe=128 | 10 | 0.9445 | 1,498 | 0.6945 | 0.8884 |
| IVFFlat | nprobe=128 | 100 | 0.9375 | 1,478 | 0.7136 | 0.8504 |
| IVFFlat | nprobe=316 | 10 | 1.0000 | 803 | 1.2258 | 1.4579 |
| IVFFlat | nprobe=316 | 100 | 1.0000 | 785 | 1.2398 | 1.6278 |
| HNSWFlat | efSearch=16 | 10 | 0.6465 | 31,354 | 0.0304 | 0.0543 |
| HNSWFlat | efSearch=16 | 100 | 0.4207 | 20,895 | 0.0455 | 0.0776 |
| HNSWFlat | efSearch=64 | 10 | 0.8470 | 11,037 | 0.0910 | 0.1299 |
| HNSWFlat | efSearch=64 | 100 | 0.6732 | 9,074 | 0.1103 | 0.1501 |
| HNSWFlat | efSearch=256 | 10 | 0.9540 | 2,487 | 0.4029 | 0.5832 |
| HNSWFlat | efSearch=256 | 100 | 0.8704 | 2,533 | 0.4027 | 0.5271 |
| HNSWFlat | efSearch=1024 | 10 | 0.9930 | 586 | 1.7301 | 2.0382 |
| HNSWFlat | efSearch=1024 | 100 | 0.9637 | 586 | 1.7368 | 2.0162 |
| USearch FP16 | expansion_search=16 | 10 | 0.6435 | 5,253 | 0.1831 | 0.3327 |
| USearch FP16 | expansion_search=16 | 100 | 0.7487 | 718 | 1.1252 | 4.7404 |
| USearch FP16 | expansion_search=64 | 10 | 0.8550 | 1,478 | 0.6442 | 1.2336 |
| USearch FP16 | expansion_search=64 | 100 | 0.7487 | 903 | 1.0914 | 1.8482 |
| USearch FP16 | expansion_search=256 | 10 | 0.9475 | 553 | 1.7665 | 4.8215 |
| USearch FP16 | expansion_search=256 | 100 | 0.8672 | 238 | 4.1356 | 10.7053 |
| USearch FP16 | expansion_search=1024 | 10 | 0.9905 | 82 | 12.6749 | 22.0770 |
| USearch FP16 | expansion_search=1024 | 100 | 0.9649 | 165 | 6.2633 | 8.2277 |
| FlatIP | exhaustive | 10 | 1.0000 | 866 | 1.1413 | 1.5443 |
| FlatIP | exhaustive | 100 | 1.0000 | 832 | 1.1885 | 1.4192 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.2440 | 68,886 | 0.0118 | 0.0640 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.2218 | 32,381 | 0.0283 | 0.0825 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.3240 | 55,874 | 0.0171 | 0.0413 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.2890 | 25,889 | 0.0362 | 0.1003 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.3545 | 48,227 | 0.0183 | 0.0542 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.3306 | 23,519 | 0.0395 | 0.1217 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.3750 | 47,024 | 0.0202 | 0.0673 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.3547 | 20,986 | 0.0437 | 0.1275 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.3975 | 37,905 | 0.0256 | 0.0378 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.3849 | 18,734 | 0.0505 | 0.1349 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.4130 | 28,775 | 0.0312 | 0.1149 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.4035 | 16,453 | 0.0566 | 0.1488 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.4225 | 22,517 | 0.0421 | 0.1194 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.4309 | 14,067 | 0.0668 | 0.1475 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.4350 | 18,547 | 0.0499 | 0.1390 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.4486 | 11,661 | 0.0818 | 0.1470 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.4375 | 12,751 | 0.0725 | 0.1958 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.4667 | 9,252 | 0.1025 | 0.2057 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.4545 | 10,472 | 0.0900 | 0.2128 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.4774 | 7,065 | 0.1366 | 0.2358 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.4695 | 6,978 | 0.1360 | 0.2447 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.4884 | 5,192 | 0.1871 | 0.3085 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.4725 | 4,902 | 0.2015 | 0.3071 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.4934 | 3,880 | 0.2544 | 0.3617 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.4810 | 3,200 | 0.3091 | 0.4442 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.5019 | 2,786 | 0.3583 | 0.4982 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.4845 | 2,521 | 0.3969 | 0.4994 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.5052 | 2,254 | 0.4427 | 0.5400 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.4845 | 1,763 | 0.5594 | 0.7339 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.5053 | 1,570 | 0.6319 | 0.7725 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.4830 | 1,341 | 0.7451 | 0.8927 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.5042 | 1,315 | 0.7481 | 0.9337 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=1 | 10 | 0.4810 | 1,190 | 0.8292 | 0.9919 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=1 | 100 | 0.5045 | 1,142 | 0.8683 | 0.9934 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.3000 | 43,488 | 0.0215 | 0.0496 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.2406 | 14,038 | 0.0737 | 0.1165 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 0.4095 | 39,051 | 0.0244 | 0.0527 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.3267 | 10,351 | 0.0969 | 0.1435 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 0.4550 | 31,314 | 0.0311 | 0.0549 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.3857 | 9,156 | 0.1092 | 0.1583 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 0.4870 | 28,553 | 0.0339 | 0.0619 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.4250 | 8,394 | 0.1187 | 0.1793 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 0.5295 | 24,269 | 0.0399 | 0.0775 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.4754 | 7,518 | 0.1326 | 0.1825 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 0.5535 | 21,290 | 0.0463 | 0.0732 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.5095 | 7,165 | 0.1390 | 0.1987 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 0.5890 | 18,071 | 0.0550 | 0.0918 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.5663 | 6,309 | 0.1572 | 0.2265 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 0.6165 | 14,254 | 0.0690 | 0.1035 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.6039 | 5,620 | 0.1744 | 0.2680 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 0.6510 | 10,809 | 0.0910 | 0.1396 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.6492 | 4,718 | 0.2096 | 0.2869 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 0.6830 | 8,480 | 0.1166 | 0.1724 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.6841 | 4,226 | 0.2358 | 0.3132 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 0.7070 | 6,538 | 0.1528 | 0.2131 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.7249 | 3,407 | 0.2915 | 0.3795 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 0.7195 | 4,944 | 0.2048 | 0.2436 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.7500 | 2,852 | 0.3464 | 0.4544 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 0.7410 | 3,580 | 0.2761 | 0.3724 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.7816 | 2,496 | 0.3964 | 0.5366 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 0.7585 | 3,087 | 0.3203 | 0.4687 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.8001 | 2,170 | 0.4552 | 0.6041 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 0.7720 | 2,200 | 0.4445 | 0.5890 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.8154 | 1,564 | 0.6334 | 0.7987 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 0.7785 | 1,596 | 0.6169 | 0.7581 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.8221 | 1,220 | 0.8116 | 0.9708 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=4 | 10 | 0.7795 | 1,340 | 0.7331 | 1.0000 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=4 | 100 | 0.8236 | 1,148 | 0.8609 | 1.0267 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.3095 | 28,617 | 0.0346 | 0.0597 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.2407 | 9,083 | 0.0999 | 0.2465 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 0.4265 | 22,374 | 0.0432 | 0.0799 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.3276 | 5,595 | 0.1787 | 0.3542 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 0.4785 | 20,000 | 0.0487 | 0.0909 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.3881 | 4,341 | 0.2456 | 0.3682 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 0.5150 | 17,984 | 0.0551 | 0.0850 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.4294 | 3,861 | 0.2671 | 0.4154 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 0.5605 | 15,462 | 0.0635 | 0.1119 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.4839 | 3,142 | 0.3212 | 0.4680 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 0.5910 | 13,253 | 0.0726 | 0.1180 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.5216 | 3,027 | 0.3335 | 0.4467 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 0.6350 | 11,647 | 0.0844 | 0.1332 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.5871 | 2,565 | 0.3861 | 0.5434 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 0.6705 | 10,413 | 0.0936 | 0.1713 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.6317 | 2,474 | 0.4039 | 0.5654 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 0.7175 | 9,123 | 0.1088 | 0.1418 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.6892 | 2,095 | 0.4724 | 0.6940 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 0.7565 | 7,497 | 0.1316 | 0.2338 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.7365 | 2,056 | 0.4872 | 0.5774 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 0.8005 | 5,636 | 0.1755 | 0.2676 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.7963 | 1,715 | 0.5796 | 0.7524 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 0.8255 | 4,849 | 0.2059 | 0.2729 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.8318 | 1,599 | 0.6250 | 0.7918 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 0.8690 | 3,629 | 0.2761 | 0.3437 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.8823 | 1,342 | 0.7258 | 1.1024 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 0.8960 | 2,997 | 0.3317 | 0.5222 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9152 | 1,246 | 0.7977 | 0.9940 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 0.9190 | 1,907 | 0.4975 | 0.8370 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9462 | 971 | 0.9846 | 1.4424 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 0.9305 | 1,807 | 0.5477 | 0.6548 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9605 | 990 | 1.0024 | 1.3035 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=16 | 10 | 0.9330 | 1,571 | 0.6240 | 0.8049 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=16 | 100 | 0.9638 | 863 | 1.1359 | 1.5398 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.3100 | 14,252 | 0.0717 | 0.1148 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 0.4270 | 10,519 | 0.0996 | 0.1289 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 0.4805 | 8,867 | 0.1144 | 0.1520 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 0.5175 | 8,281 | 0.1209 | 0.1820 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 0.5650 | 7,433 | 0.1335 | 0.1773 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 0.5985 | 6,677 | 0.1510 | 0.1927 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 0.6465 | 5,859 | 0.1686 | 0.2509 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 0.6845 | 4,976 | 0.1945 | 0.3402 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 0.7355 | 3,996 | 0.2323 | 0.4465 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 0.7765 | 4,013 | 0.2443 | 0.3728 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 0.8250 | 3,398 | 0.2914 | 0.3855 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 0.8530 | 2,434 | 0.3776 | 0.7153 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 0.9010 | 1,927 | 0.4792 | 0.8519 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 0.9345 | 1,773 | 0.5351 | 0.8775 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 0.9650 | 1,607 | 0.6091 | 0.8688 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 0.9805 | 1,387 | 0.7126 | 0.8934 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=64 | 10 | 0.9835 | 1,133 | 0.8327 | 1.5204 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=128 | 10 | 0.9930 | 838 | 1.1238 | 1.9253 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=32 | 100 | 0.9882 | 623 | 1.5784 | 2.1857 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=64 | 100 | 0.9962 | 385 | 2.4809 | 3.8499 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.2090 | 21,993 | 0.0445 | 0.0734 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.1229 | 18,799 | 0.0507 | 0.0993 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.2725 | 20,974 | 0.0459 | 0.0731 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.1800 | 17,324 | 0.0566 | 0.0936 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.3000 | 20,753 | 0.0469 | 0.0898 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.2172 | 16,742 | 0.0596 | 0.0743 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.3225 | 19,891 | 0.0492 | 0.0569 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.2448 | 14,836 | 0.0634 | 0.1396 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.3465 | 18,026 | 0.0536 | 0.0793 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.2823 | 14,895 | 0.0667 | 0.0758 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.3585 | 15,290 | 0.0591 | 0.1472 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.3058 | 12,678 | 0.0747 | 0.1534 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.3805 | 15,107 | 0.0633 | 0.1172 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.3419 | 11,921 | 0.0811 | 0.1315 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.3940 | 14,532 | 0.0683 | 0.0808 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.3649 | 9,755 | 0.0886 | 0.2229 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.4080 | 10,720 | 0.0868 | 0.2012 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.3947 | 7,085 | 0.1367 | 0.3100 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.4180 | 9,164 | 0.0995 | 0.2031 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.4133 | 7,315 | 0.1224 | 0.3241 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.4305 | 7,005 | 0.1281 | 0.2659 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.4365 | 6,503 | 0.1450 | 0.2888 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.4420 | 6,648 | 0.1445 | 0.2664 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.4520 | 5,961 | 0.1642 | 0.2356 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.4575 | 5,096 | 0.1869 | 0.4257 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.4707 | 4,216 | 0.2209 | 0.4119 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.4675 | 3,959 | 0.2498 | 0.2928 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.4817 | 3,788 | 0.2618 | 0.3049 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.4795 | 3,094 | 0.3188 | 0.4225 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.4959 | 2,888 | 0.3441 | 0.3916 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.4840 | 2,410 | 0.4126 | 0.4705 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.5054 | 2,334 | 0.4258 | 0.4951 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.4825 | 1,989 | 0.4971 | 0.5779 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.5097 | 1,954 | 0.5086 | 0.6296 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.4875 | 1,401 | 0.7054 | 0.8840 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.5155 | 1,277 | 0.7741 | 0.9185 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.4935 | 685 | 1.4086 | 2.0843 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.5178 | 669 | 1.4810 | 1.7493 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.4980 | 380 | 2.6001 | 3.1167 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.5166 | 357 | 2.6729 | 3.7871 |
| RaBitQ FP16, matched bytes | nprobe=3610, k_factor=1 | 10 | 0.4955 | 218 | 4.5354 | 5.8482 |
| RaBitQ FP16, matched bytes | nprobe=3610, k_factor=1 | 100 | 0.5118 | 213 | 4.6243 | 6.0722 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.2310 | 21,127 | 0.0454 | 0.0999 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.1230 | 18,492 | 0.0522 | 0.0740 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.3130 | 19,735 | 0.0483 | 0.0988 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.1811 | 15,927 | 0.0600 | 0.0939 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.3550 | 20,158 | 0.0493 | 0.0565 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.2200 | 14,261 | 0.0676 | 0.0985 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.3835 | 19,398 | 0.0511 | 0.0621 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.2505 | 13,003 | 0.0750 | 0.1071 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.4250 | 17,810 | 0.0555 | 0.0690 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.2944 | 9,000 | 0.1041 | 0.1845 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.4485 | 16,501 | 0.0600 | 0.0707 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.3241 | 10,417 | 0.0966 | 0.1495 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 0.4880 | 15,259 | 0.0653 | 0.0710 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.3730 | 8,851 | 0.1133 | 0.1457 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 0.5135 | 13,868 | 0.0718 | 0.0786 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.4066 | 8,255 | 0.1214 | 0.1458 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 0.5495 | 12,033 | 0.0824 | 0.0937 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.4543 | 7,415 | 0.1352 | 0.1571 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 0.5715 | 10,544 | 0.0943 | 0.1111 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.4894 | 6,622 | 0.1514 | 0.1697 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 0.6055 | 8,451 | 0.1174 | 0.1319 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.5379 | 5,206 | 0.1911 | 0.2437 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 0.6280 | 6,519 | 0.1494 | 0.2377 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.5740 | 4,237 | 0.2295 | 0.3923 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 0.6585 | 5,213 | 0.1896 | 0.2298 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.6220 | 3,758 | 0.2637 | 0.3171 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 0.6870 | 4,166 | 0.2384 | 0.2763 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.6571 | 2,982 | 0.3249 | 0.4977 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 0.7165 | 3,032 | 0.3244 | 0.4025 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.6997 | 2,361 | 0.4214 | 0.4975 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 0.7355 | 2,390 | 0.4137 | 0.4888 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.7300 | 2,006 | 0.4976 | 0.5352 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 0.7445 | 2,000 | 0.4966 | 0.5749 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.7502 | 1,698 | 0.5867 | 0.6403 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 0.7555 | 1,374 | 0.7242 | 0.7892 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.7831 | 1,199 | 0.8313 | 0.8974 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 0.7730 | 728 | 1.3652 | 1.5188 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.8143 | 626 | 1.5628 | 2.0253 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 0.7875 | 373 | 2.6181 | 3.5318 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.8295 | 337 | 2.9171 | 3.8583 |
| RaBitQ FP16, matched bytes | nprobe=3610, k_factor=4 | 10 | 0.7880 | 209 | 4.7279 | 5.4590 |
| RaBitQ FP16, matched bytes | nprobe=3610, k_factor=4 | 100 | 0.8317 | 192 | 5.1020 | 6.5191 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.2320 | 19,357 | 0.0500 | 0.0743 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.1230 | 14,911 | 0.0645 | 0.1027 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.3145 | 17,597 | 0.0546 | 0.0894 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.1811 | 11,821 | 0.0782 | 0.1546 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.3565 | 13,914 | 0.0675 | 0.1322 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.2200 | 10,793 | 0.0865 | 0.1697 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.3875 | 14,462 | 0.0677 | 0.1174 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.2505 | 10,140 | 0.0948 | 0.1570 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.4320 | 13,811 | 0.0715 | 0.1036 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.2944 | 8,614 | 0.1117 | 0.1833 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.4575 | 12,861 | 0.0761 | 0.1213 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.3241 | 7,381 | 0.1296 | 0.2255 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 0.5005 | 11,432 | 0.0848 | 0.1434 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.3731 | 6,274 | 0.1519 | 0.2417 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 0.5315 | 10,601 | 0.0925 | 0.1501 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.4071 | 5,181 | 0.1909 | 0.2999 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 0.5710 | 8,612 | 0.1141 | 0.1643 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.4561 | 4,165 | 0.2421 | 0.3372 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 0.6015 | 8,357 | 0.1189 | 0.1419 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.4929 | 3,558 | 0.2915 | 0.3563 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 0.6435 | 6,736 | 0.1469 | 0.1733 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.5450 | 2,938 | 0.3446 | 0.4282 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 0.6765 | 5,460 | 0.1809 | 0.2701 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.5848 | 2,558 | 0.3944 | 0.4687 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 0.7175 | 4,632 | 0.2141 | 0.2588 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.6412 | 2,185 | 0.4586 | 0.5406 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 0.7550 | 3,291 | 0.2812 | 0.4949 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.6832 | 1,792 | 0.5398 | 0.8910 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 0.7975 | 2,916 | 0.3416 | 0.3754 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.7389 | 1,530 | 0.6520 | 0.8370 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 0.8270 | 2,315 | 0.4309 | 0.4705 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.7794 | 1,347 | 0.7460 | 0.8136 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 0.8425 | 1,938 | 0.5120 | 0.6556 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.8092 | 1,187 | 0.8441 | 0.9191 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 0.8680 | 1,332 | 0.7457 | 0.8459 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.8632 | 883 | 1.1326 | 1.2287 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 0.9065 | 624 | 1.4776 | 3.0253 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9222 | 524 | 1.8810 | 2.4983 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 0.9330 | 361 | 2.7400 | 3.4686 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9591 | 303 | 3.2504 | 4.1466 |
| RaBitQ FP16, matched bytes | nprobe=3610, k_factor=16 | 10 | 0.9365 | 213 | 4.6941 | 5.7445 |
| RaBitQ FP16, matched bytes | nprobe=3610, k_factor=16 | 100 | 0.9677 | 199 | 4.9795 | 6.3636 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.2320 | 19,000 | 0.0511 | 0.0675 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.3145 | 15,993 | 0.0597 | 0.0969 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.3565 | 13,908 | 0.0692 | 0.1138 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.3875 | 12,008 | 0.0800 | 0.1306 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.4320 | 10,222 | 0.0939 | 0.1488 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.4580 | 8,996 | 0.1084 | 0.1620 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 0.5010 | 7,558 | 0.1317 | 0.2475 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 0.5320 | 7,477 | 0.1363 | 0.1705 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 0.5715 | 6,264 | 0.1601 | 0.1870 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 0.6035 | 4,561 | 0.2036 | 0.3549 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 0.6465 | 4,370 | 0.2275 | 0.2938 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 0.6810 | 3,992 | 0.2498 | 0.2935 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 0.7245 | 2,862 | 0.3342 | 0.6167 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 0.7645 | 2,629 | 0.3782 | 0.4567 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 0.8110 | 2,098 | 0.4744 | 0.5531 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 0.8425 | 1,782 | 0.5593 | 0.6425 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 0.8625 | 1,549 | 0.6409 | 0.7289 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 0.8940 | 1,126 | 0.8832 | 0.9787 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 0.9405 | 646 | 1.5406 | 1.6976 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 0.9800 | 359 | 2.7668 | 3.1107 |
| RaBitQ FP16, matched bytes | nprobe=3610, k_factor=64 | 10 | 0.9875 | 211 | 4.6721 | 6.6145 |
| RaBitQ FP16, matched bytes | nprobe=3610, k_factor=128 | 10 | 0.9970 | 184 | 5.3759 | 7.1215 |
| RaBitQ FP16, matched bytes | nprobe=3610, k_factor=32 | 100 | 0.9889 | 192 | 5.1477 | 5.8907 |
| RaBitQ FP16, matched bytes | nprobe=3610, k_factor=64 | 100 | 0.9964 | 116 | 8.9460 | 14.8383 |

## Clustered 1×

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 1.0000 | 26,032 | 0.0368 | 0.0743 |
| Hinny | auto | 100 | 0.9996 | 14,048 | 0.0692 | 0.1064 |
| Hinny | nprobe=1 | 10 | 0.9975 | 33,913 | 0.0287 | 0.0528 |
| Hinny | nprobe=1 | 100 | 0.9979 | 15,866 | 0.0606 | 0.1062 |
| Hinny | nprobe=2 | 10 | 1.0000 | 30,063 | 0.0309 | 0.0731 |
| Hinny | nprobe=2 | 100 | 0.9996 | 14,586 | 0.0664 | 0.1171 |
| Hinny | nprobe=3 | 10 | 1.0000 | 28,050 | 0.0339 | 0.0805 |
| Hinny | nprobe=3 | 100 | 0.9996 | 13,375 | 0.0714 | 0.1563 |
| Hinny | nprobe=4 | 10 | 1.0000 | 26,647 | 0.0360 | 0.0801 |
| Hinny | nprobe=4 | 100 | 0.9996 | 8,037 | 0.0820 | 0.3069 |
| Hinny | nprobe=6 | 10 | 1.0000 | 21,339 | 0.0452 | 0.0877 |
| Hinny | nprobe=6 | 100 | 0.9996 | 11,433 | 0.0843 | 0.1410 |
| Hinny | nprobe=8 | 10 | 1.0000 | 19,199 | 0.0493 | 0.1119 |
| Hinny | nprobe=8 | 100 | 0.9996 | 10,821 | 0.0893 | 0.1385 |
| Hinny | nprobe=12 | 10 | 1.0000 | 17,153 | 0.0562 | 0.1124 |
| Hinny | nprobe=12 | 100 | 0.9996 | 9,819 | 0.0980 | 0.1608 |
| Hinny | nprobe=16 | 10 | 1.0000 | 16,099 | 0.0610 | 0.0898 |
| Hinny | nprobe=16 | 100 | 0.9996 | 9,844 | 0.0996 | 0.1388 |
| Hinny | nprobe=24 | 10 | 1.0000 | 14,192 | 0.0693 | 0.0968 |
| Hinny | nprobe=24 | 100 | 0.9996 | 9,240 | 0.1066 | 0.1406 |
| Hinny | nprobe=32 | 10 | 1.0000 | 12,636 | 0.0780 | 0.1052 |
| Hinny | nprobe=32 | 100 | 0.9996 | 8,296 | 0.1193 | 0.1520 |
| Hinny | nprobe=48 | 10 | 1.0000 | 8,826 | 0.1013 | 0.1647 |
| Hinny | nprobe=48 | 100 | 0.9996 | 4,275 | 0.1849 | 1.0444 |
| Hinny | nprobe=64 | 10 | 1.0000 | 8,361 | 0.1181 | 0.1572 |
| Hinny | nprobe=64 | 100 | 0.9996 | 5,928 | 0.1667 | 0.2035 |
| Hinny | nprobe=96 | 10 | 1.0000 | 6,519 | 0.1520 | 0.1880 |
| Hinny | nprobe=96 | 100 | 0.9996 | 4,830 | 0.2052 | 0.2435 |
| Hinny | nprobe=128 | 10 | 1.0000 | 5,275 | 0.1852 | 0.2511 |
| Hinny | nprobe=128 | 100 | 0.9996 | 3,338 | 0.2585 | 0.6423 |
| Hinny | nprobe=192 | 10 | 1.0000 | 4,029 | 0.2357 | 0.4707 |
| Hinny | nprobe=192 | 100 | 0.9996 | 3,468 | 0.2823 | 0.3706 |
| Hinny | nprobe=256 | 10 | 1.0000 | 1,717 | 0.5233 | 1.3441 |
| Hinny | nprobe=256 | 100 | 0.9996 | 2,032 | 0.4524 | 0.7639 |
| Hinny | nprobe=320 | 10 | 1.0000 | 1,752 | 0.4183 | 3.3559 |
| Hinny | nprobe=320 | 100 | 0.9996 | 989 | 0.7353 | 9.3110 |
| Hinny | nprobe=632 | 10 | 1.0000 | 955 | 0.7872 | 5.0028 |
| Hinny | nprobe=632 | 100 | 0.9996 | 1,407 | 0.6491 | 1.1399 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.8445 | 60,133 | 0.0166 | 0.0188 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.9997 | 15,752 | 0.0647 | 0.0774 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 0.8450 | 47,751 | 0.0209 | 0.0254 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.9997 | 13,237 | 0.0754 | 0.0925 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 0.8455 | 37,362 | 0.0271 | 0.0310 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.9997 | 10,964 | 0.0909 | 0.1056 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 0.8465 | 25,383 | 0.0392 | 0.0490 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.9997 | 8,831 | 0.1133 | 0.1372 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 0.8470 | 17,206 | 0.0581 | 0.0642 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.9997 | 6,896 | 0.1464 | 0.1669 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 0.8470 | 10,307 | 0.0968 | 0.1109 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.9997 | 4,972 | 0.2008 | 0.2539 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 0.8470 | 5,748 | 0.1717 | 0.2149 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.9997 | 3,337 | 0.2955 | 0.4557 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 0.8475 | 3,126 | 0.3165 | 0.3781 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.9997 | 2,249 | 0.4426 | 0.4967 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 10 | 0.8455 | 973 | 1.0107 | 1.3440 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 100 | 0.9997 | 847 | 1.1630 | 1.4628 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 1.0000 | 26,755 | 0.0368 | 0.0604 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.9997 | 8,239 | 0.1135 | 0.2618 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 1.0000 | 23,113 | 0.0422 | 0.0668 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.9997 | 5,730 | 0.1708 | 0.2819 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 1.0000 | 18,865 | 0.0527 | 0.0891 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.9997 | 3,735 | 0.2637 | 0.4272 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 1.0000 | 14,190 | 0.0691 | 0.1394 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.9997 | 3,141 | 0.3167 | 0.3964 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 1.0000 | 11,147 | 0.0906 | 0.1195 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.9997 | 2,487 | 0.3987 | 0.4970 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 1.0000 | 7,506 | 0.1329 | 0.1815 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.9997 | 1,937 | 0.5059 | 0.6688 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 1.0000 | 4,461 | 0.2191 | 0.3099 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.9997 | 1,590 | 0.6250 | 0.7167 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 1.0000 | 2,779 | 0.3577 | 0.4493 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9997 | 1,203 | 0.8289 | 0.9416 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 10 | 1.0000 | 886 | 1.0861 | 1.7715 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 100 | 0.9997 | 599 | 1.6050 | 2.2986 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.8445 | 55,588 | 0.0177 | 0.0240 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 1.0000 | 13,405 | 0.0758 | 0.0912 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 0.8450 | 46,074 | 0.0214 | 0.0263 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 1.0000 | 11,276 | 0.0883 | 0.1073 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 0.8455 | 35,588 | 0.0281 | 0.0335 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 1.0000 | 9,560 | 0.1043 | 0.1257 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 0.8465 | 25,599 | 0.0393 | 0.0458 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 1.0000 | 7,995 | 0.1254 | 0.1432 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 0.8470 | 16,738 | 0.0597 | 0.0682 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 1.0000 | 5,374 | 0.1707 | 0.3445 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 0.8470 | 9,507 | 0.1007 | 0.2070 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 1.0000 | 4,777 | 0.2094 | 0.2665 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 0.8470 | 5,247 | 0.1862 | 0.3379 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 1.0000 | 2,984 | 0.3186 | 0.5322 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 0.8475 | 2,409 | 0.3726 | 0.7305 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 1.0000 | 1,928 | 0.4882 | 0.7819 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 10 | 0.8455 | 966 | 1.0145 | 1.4842 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 100 | 1.0000 | 766 | 1.2697 | 1.8069 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 1.0000 | 23,580 | 0.0416 | 0.0636 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 1.0000 | 8,322 | 0.1228 | 0.2140 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 1.0000 | 20,363 | 0.0478 | 0.0775 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 1.0000 | 4,909 | 0.2037 | 0.2977 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 1.0000 | 16,492 | 0.0591 | 0.1286 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 1.0000 | 3,220 | 0.3110 | 0.3712 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 1.0000 | 14,061 | 0.0719 | 0.0836 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 1.0000 | 2,551 | 0.3810 | 0.5208 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 1.0000 | 9,699 | 0.1017 | 0.1804 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 1.0000 | 2,236 | 0.4444 | 0.5285 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 1.0000 | 7,169 | 0.1390 | 0.1981 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 1.0000 | 1,814 | 0.5456 | 0.6797 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 1.0000 | 4,505 | 0.2206 | 0.2659 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 1.0000 | 1,511 | 0.6619 | 0.7069 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 1.0000 | 2,794 | 0.3572 | 0.4001 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 1.0000 | 1,127 | 0.8856 | 0.9704 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 10 | 1.0000 | 920 | 1.0733 | 1.2873 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 100 | 1.0000 | 577 | 1.6991 | 2.4036 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.6220 | 59,379 | 0.0164 | 0.0304 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 1.0000 | 14,549 | 0.0701 | 0.0905 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.6220 | 55,392 | 0.0177 | 0.0311 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 1.0000 | 14,379 | 0.0697 | 0.0855 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.6220 | 52,430 | 0.0190 | 0.0223 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 1.0000 | 13,881 | 0.0720 | 0.0866 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.6220 | 41,178 | 0.0242 | 0.0300 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 1.0000 | 12,817 | 0.0779 | 0.1018 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.6220 | 32,674 | 0.0303 | 0.0406 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 1.0000 | 11,155 | 0.0887 | 0.1180 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.6220 | 22,336 | 0.0436 | 0.0727 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 1.0000 | 9,174 | 0.1076 | 0.1404 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.6220 | 15,913 | 0.0625 | 0.0816 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 1.0000 | 7,393 | 0.1344 | 0.1604 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.6220 | 9,670 | 0.1023 | 0.1322 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 1.0000 | 5,264 | 0.1876 | 0.2266 |
| PQ FP32 | nprobe=447, k_factor=4 | 10 | 0.6220 | 3,336 | 0.2891 | 0.5089 |
| PQ FP32 | nprobe=447, k_factor=4 | 100 | 1.0000 | 2,597 | 0.3834 | 0.4341 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.9910 | 31,145 | 0.0323 | 0.0379 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 1.0000 | 11,892 | 0.0875 | 0.1559 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 0.9910 | 30,319 | 0.0330 | 0.0410 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 1.0000 | 6,701 | 0.1508 | 0.2357 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 0.9910 | 27,617 | 0.0362 | 0.0450 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 1.0000 | 4,101 | 0.2458 | 0.3090 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 0.9910 | 24,028 | 0.0415 | 0.0498 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 1.0000 | 3,897 | 0.2544 | 0.3088 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 0.9910 | 20,024 | 0.0499 | 0.0662 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 1.0000 | 3,604 | 0.2708 | 0.4118 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 0.9910 | 14,058 | 0.0696 | 0.1350 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 1.0000 | 3,178 | 0.3044 | 0.4747 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 0.9910 | 10,387 | 0.0927 | 0.2050 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 1.0000 | 2,517 | 0.3703 | 0.6337 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 0.9910 | 6,550 | 0.1494 | 0.2268 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 1.0000 | 2,283 | 0.4287 | 0.5388 |
| PQ FP32 | nprobe=447, k_factor=16 | 10 | 0.9910 | 2,908 | 0.3382 | 0.5000 |
| PQ FP32 | nprobe=447, k_factor=16 | 100 | 1.0000 | 1,446 | 0.6688 | 1.0789 |
| IVFFlat | nprobe=1 | 10 | 1.0000 | 54,310 | 0.0168 | 0.0501 |
| IVFFlat | nprobe=1 | 100 | 1.0000 | 40,617 | 0.0239 | 0.0540 |
| IVFFlat | nprobe=2 | 10 | 1.0000 | 38,105 | 0.0239 | 0.0681 |
| IVFFlat | nprobe=2 | 100 | 1.0000 | 28,366 | 0.0314 | 0.0958 |
| IVFFlat | nprobe=4 | 10 | 1.0000 | 24,443 | 0.0395 | 0.0741 |
| IVFFlat | nprobe=4 | 100 | 1.0000 | 21,783 | 0.0447 | 0.0852 |
| IVFFlat | nprobe=8 | 10 | 1.0000 | 14,299 | 0.0661 | 0.1407 |
| IVFFlat | nprobe=8 | 100 | 1.0000 | 11,998 | 0.0787 | 0.1664 |
| IVFFlat | nprobe=16 | 10 | 1.0000 | 7,223 | 0.1305 | 0.2557 |
| IVFFlat | nprobe=16 | 100 | 1.0000 | 5,958 | 0.1460 | 0.3924 |
| IVFFlat | nprobe=32 | 10 | 1.0000 | 3,589 | 0.2505 | 0.6360 |
| IVFFlat | nprobe=32 | 100 | 1.0000 | 3,772 | 0.2490 | 0.5390 |
| IVFFlat | nprobe=64 | 10 | 1.0000 | 2,211 | 0.4430 | 0.6550 |
| IVFFlat | nprobe=64 | 100 | 1.0000 | 2,085 | 0.4622 | 0.7863 |
| IVFFlat | nprobe=128 | 10 | 1.0000 | 1,111 | 0.8791 | 1.1799 |
| IVFFlat | nprobe=128 | 100 | 1.0000 | 1,101 | 0.8907 | 1.1780 |
| IVFFlat | nprobe=447 | 10 | 1.0000 | 314 | 3.0904 | 4.0037 |
| IVFFlat | nprobe=447 | 100 | 1.0000 | 309 | 3.1126 | 3.9382 |
| HNSWFlat | efSearch=16 | 10 | 0.9405 | 34,571 | 0.0268 | 0.0518 |
| HNSWFlat | efSearch=16 | 100 | 0.8186 | 24,054 | 0.0381 | 0.0724 |
| HNSWFlat | efSearch=64 | 10 | 0.9910 | 14,954 | 0.0635 | 0.1175 |
| HNSWFlat | efSearch=64 | 100 | 0.9432 | 12,734 | 0.0749 | 0.1129 |
| HNSWFlat | efSearch=256 | 10 | 0.9950 | 3,789 | 0.2610 | 0.3334 |
| HNSWFlat | efSearch=256 | 100 | 0.9620 | 3,738 | 0.2646 | 0.3526 |
| HNSWFlat | efSearch=1024 | 10 | 0.9955 | 624 | 1.5917 | 1.8572 |
| HNSWFlat | efSearch=1024 | 100 | 0.9671 | 627 | 1.5874 | 1.8038 |
| USearch FP16 | expansion_search=16 | 10 | 0.9025 | 4,933 | 0.1884 | 0.4175 |
| USearch FP16 | expansion_search=16 | 100 | 0.9605 | 2,316 | 0.4015 | 0.9833 |
| USearch FP16 | expansion_search=64 | 10 | 0.9930 | 3,366 | 0.2795 | 0.5024 |
| USearch FP16 | expansion_search=64 | 100 | 0.9605 | 2,797 | 0.3405 | 0.5873 |
| USearch FP16 | expansion_search=256 | 10 | 0.9990 | 1,032 | 0.9510 | 1.3989 |
| USearch FP16 | expansion_search=256 | 100 | 0.9707 | 1,050 | 0.9256 | 1.4476 |
| USearch FP16 | expansion_search=1024 | 10 | 0.9990 | 235 | 4.2174 | 5.3923 |
| USearch FP16 | expansion_search=1024 | 100 | 0.9741 | 216 | 4.5106 | 6.5010 |
| FlatIP | exhaustive | 10 | 1.0000 | 347 | 2.8059 | 3.7649 |
| FlatIP | exhaustive | 100 | 1.0000 | 338 | 2.8387 | 4.0097 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.4300 | 35,885 | 0.0277 | 0.0843 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.7733 | 15,670 | 0.0569 | 0.1014 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.4310 | 31,510 | 0.0273 | 0.0480 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.7732 | 15,737 | 0.0633 | 0.0825 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.4315 | 29,487 | 0.0325 | 0.0431 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.7730 | 15,958 | 0.0637 | 0.0740 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.4305 | 24,029 | 0.0424 | 0.0534 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.7731 | 12,877 | 0.0777 | 0.0952 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.4310 | 18,476 | 0.0525 | 0.0809 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.7733 | 9,871 | 0.0897 | 0.2421 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.4305 | 16,853 | 0.0558 | 0.0730 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.7733 | 9,203 | 0.0986 | 0.1643 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.4300 | 10,213 | 0.0794 | 0.1802 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.7736 | 7,511 | 0.1199 | 0.2878 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.4295 | 8,987 | 0.0958 | 0.4218 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.7734 | 6,491 | 0.1363 | 0.2185 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.4300 | 6,459 | 0.1239 | 0.4002 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.7734 | 5,169 | 0.1814 | 0.3370 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.4300 | 5,613 | 0.1683 | 0.4563 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.7738 | 4,259 | 0.2210 | 0.5407 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.4285 | 3,687 | 0.2423 | 1.4740 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.7734 | 3,104 | 0.2878 | 1.6342 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.4295 | 3,161 | 0.3043 | 0.4762 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.7732 | 2,721 | 0.3544 | 0.7680 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.4295 | 2,154 | 0.4397 | 1.5887 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.7729 | 1,840 | 0.4712 | 2.4660 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.4315 | 1,721 | 0.5608 | 1.8206 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.7725 | 1,528 | 0.6188 | 1.6483 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.4320 | 1,131 | 0.8271 | 2.5279 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.7723 | 1,119 | 0.8395 | 1.7568 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.4305 | 1,368 | 0.6941 | 0.9253 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.7729 | 1,616 | 0.6149 | 0.6791 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 10 | 0.4320 | 1,423 | 0.7006 | 0.7331 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 100 | 0.7730 | 1,336 | 0.7462 | 0.7867 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 10 | 0.4320 | 1,007 | 0.9862 | 1.0993 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 100 | 0.7728 | 989 | 1.0056 | 1.0686 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.8380 | 50,392 | 0.0195 | 0.0274 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.9997 | 13,669 | 0.0722 | 0.1296 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 0.8400 | 39,362 | 0.0248 | 0.0399 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.9997 | 11,946 | 0.0830 | 0.1165 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 0.8385 | 36,305 | 0.0275 | 0.0380 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.9997 | 10,744 | 0.0922 | 0.1188 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 0.8380 | 31,458 | 0.0320 | 0.0384 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.9997 | 10,750 | 0.0926 | 0.1106 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 0.8385 | 27,469 | 0.0364 | 0.0429 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.9997 | 9,704 | 0.1031 | 0.1274 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 0.8390 | 23,989 | 0.0417 | 0.0481 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.9997 | 8,602 | 0.1167 | 0.1376 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 0.8400 | 18,860 | 0.0523 | 0.0686 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.9997 | 6,498 | 0.1469 | 0.2723 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 0.8405 | 15,180 | 0.0641 | 0.1007 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.9997 | 6,482 | 0.1557 | 0.1826 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 0.8390 | 12,209 | 0.0816 | 0.0964 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.9997 | 5,811 | 0.1725 | 0.2018 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 0.8380 | 10,123 | 0.0986 | 0.1105 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.9997 | 4,368 | 0.2117 | 0.3944 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 0.8395 | 7,035 | 0.1404 | 0.1693 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.9997 | 4,181 | 0.2395 | 0.2679 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 0.8380 | 5,815 | 0.1710 | 0.1910 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.9997 | 3,390 | 0.2945 | 0.3350 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 0.8380 | 4,107 | 0.2422 | 0.2709 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.9997 | 2,742 | 0.3644 | 0.4086 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 0.8375 | 3,120 | 0.3186 | 0.3621 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.9997 | 2,209 | 0.4509 | 0.5121 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 0.8395 | 2,204 | 0.4498 | 0.5048 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.9997 | 1,747 | 0.5726 | 0.6136 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 0.8390 | 1,714 | 0.5808 | 0.6306 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.9997 | 1,367 | 0.7299 | 0.8273 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 10 | 0.8390 | 1,373 | 0.7256 | 0.7923 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 100 | 0.9997 | 1,158 | 0.8631 | 0.9113 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 10 | 0.8390 | 921 | 1.0615 | 1.3538 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 100 | 0.9997 | 803 | 1.2032 | 1.8110 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.9995 | 22,035 | 0.0409 | 0.0928 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.9997 | 7,386 | 0.1254 | 0.2864 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 0.9995 | 18,556 | 0.0495 | 0.1097 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.9997 | 5,145 | 0.1927 | 0.2999 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 0.9995 | 17,797 | 0.0544 | 0.0935 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.9997 | 3,796 | 0.2605 | 0.4177 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 0.9995 | 16,363 | 0.0589 | 0.1067 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.9997 | 3,242 | 0.2896 | 0.4478 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 0.9995 | 15,272 | 0.0653 | 0.1102 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.9997 | 2,931 | 0.3151 | 0.5428 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 0.9995 | 11,186 | 0.0794 | 0.2071 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.9997 | 2,766 | 0.3439 | 0.5176 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 0.9995 | 11,852 | 0.0840 | 0.1326 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.9997 | 1,756 | 0.5488 | 0.8105 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 0.9995 | 7,131 | 0.1415 | 0.1953 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.9997 | 1,129 | 0.5998 | 10.4582 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 0.9995 | 1,885 | 0.1743 | 8.8973 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.9997 | 521 | 0.6942 | 18.1676 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 0.9995 | 5,263 | 0.1943 | 0.3518 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.9997 | 1,643 | 0.5864 | 0.7873 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 0.9995 | 4,477 | 0.2117 | 0.3297 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.9997 | 1,584 | 0.6018 | 0.8790 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 0.9995 | 4,634 | 0.2149 | 0.2490 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.9997 | 1,355 | 0.7390 | 1.0324 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 0.9995 | 3,171 | 0.3114 | 0.4374 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.9997 | 1,290 | 0.7643 | 0.9516 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 0.9995 | 2,571 | 0.3820 | 0.5599 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9997 | 1,242 | 0.8059 | 0.8460 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 0.9995 | 2,034 | 0.4884 | 0.5550 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9997 | 1,019 | 0.9761 | 1.0692 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 0.9995 | 1,443 | 0.6635 | 1.2013 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9997 | 849 | 1.1606 | 1.5923 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 10 | 0.9995 | 1,296 | 0.7663 | 0.9213 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 100 | 0.9997 | 753 | 1.3182 | 1.5214 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 10 | 0.9995 | 920 | 1.0640 | 1.4580 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 100 | 0.9997 | 618 | 1.5971 | 1.7612 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 1.0000 | 12,779 | 0.0820 | 0.1199 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 1.0000 | 9,462 | 0.1053 | 0.1393 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 1.0000 | 8,191 | 0.1185 | 0.2071 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 1.0000 | 8,111 | 0.1238 | 0.1444 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 1.0000 | 7,065 | 0.1415 | 0.1623 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 1.0000 | 6,541 | 0.1532 | 0.1765 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 1.0000 | 5,674 | 0.1775 | 0.2019 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 1.0000 | 4,870 | 0.2033 | 0.2582 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 1.0000 | 3,893 | 0.2494 | 0.3479 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 1.0000 | 3,654 | 0.2679 | 0.4193 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 1.0000 | 3,336 | 0.3003 | 0.3303 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 1.0000 | 2,942 | 0.3410 | 0.3655 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 1.0000 | 2,287 | 0.4339 | 0.5032 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 1.0000 | 1,889 | 0.5264 | 0.6231 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 1.0000 | 1,485 | 0.6645 | 0.8960 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 1.0000 | 1,112 | 0.8478 | 1.2788 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=64 | 10 | 1.0000 | 978 | 0.9791 | 1.2997 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 10 | 1.0000 | 804 | 1.2349 | 1.4064 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.3045 | 15,904 | 0.0624 | 0.0716 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.4058 | 13,110 | 0.0750 | 0.1172 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.3955 | 14,012 | 0.0681 | 0.1493 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.6277 | 12,133 | 0.0809 | 0.1165 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.4195 | 13,048 | 0.0713 | 0.1457 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.7257 | 11,283 | 0.0852 | 0.1538 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.4355 | 13,195 | 0.0725 | 0.1301 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.7587 | 11,188 | 0.0865 | 0.1397 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.4445 | 12,888 | 0.0754 | 0.1156 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.7719 | 10,946 | 0.0899 | 0.1204 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.4400 | 12,540 | 0.0785 | 0.1085 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.7734 | 10,816 | 0.0917 | 0.1080 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.4435 | 11,708 | 0.0851 | 0.0945 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.7738 | 9,935 | 0.1001 | 0.1154 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.4445 | 10,943 | 0.0913 | 0.1088 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.7736 | 9,269 | 0.1073 | 0.1252 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.4440 | 9,657 | 0.1029 | 0.1194 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.7736 | 8,132 | 0.1221 | 0.1492 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.4425 | 8,454 | 0.1174 | 0.1347 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.7735 | 6,967 | 0.1422 | 0.1788 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.4410 | 6,964 | 0.1418 | 0.1750 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.7739 | 6,230 | 0.1601 | 0.1767 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.4415 | 5,395 | 0.1770 | 0.2420 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.7740 | 5,039 | 0.1960 | 0.2495 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.4420 | 4,471 | 0.2205 | 0.2714 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.7742 | 3,900 | 0.2536 | 0.3024 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.4420 | 3,434 | 0.2870 | 0.3562 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.7742 | 2,933 | 0.3261 | 0.5069 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.4415 | 2,432 | 0.3999 | 0.5567 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.7743 | 2,387 | 0.4140 | 0.4818 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.4395 | 2,041 | 0.4870 | 0.5412 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.7742 | 1,997 | 0.4924 | 0.6842 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.4385 | 1,721 | 0.5735 | 0.7021 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.7742 | 1,704 | 0.5855 | 0.6233 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.4400 | 1,153 | 0.8553 | 0.9910 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.7737 | 1,159 | 0.8599 | 0.9197 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.4395 | 630 | 1.5736 | 1.9508 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.7738 | 586 | 1.6194 | 2.5135 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.4430 | 339 | 2.9416 | 3.1746 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.7731 | 323 | 3.0424 | 3.5034 |
| RaBitQ FP16, matched bytes | nprobe=4829, k_factor=1 | 10 | 0.4400 | 144 | 6.8793 | 7.7249 |
| RaBitQ FP16, matched bytes | nprobe=4829, k_factor=1 | 100 | 0.7732 | 132 | 7.5509 | 11.2451 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.4505 | 13,959 | 0.0708 | 0.0866 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.4260 | 12,643 | 0.0778 | 0.0967 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.6795 | 14,048 | 0.0711 | 0.0865 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.7012 | 11,134 | 0.0889 | 0.1133 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.7785 | 13,603 | 0.0730 | 0.0913 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.8610 | 10,641 | 0.0929 | 0.1158 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.8240 | 13,360 | 0.0745 | 0.0935 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.9457 | 10,131 | 0.0973 | 0.1231 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.8445 | 12,621 | 0.0788 | 0.0918 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.9915 | 9,293 | 0.1051 | 0.1316 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.8455 | 12,181 | 0.0816 | 0.0929 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.9987 | 8,432 | 0.1185 | 0.1444 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 0.8455 | 10,646 | 0.0917 | 0.1422 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.9997 | 7,137 | 0.1392 | 0.1746 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 0.8480 | 10,033 | 0.0986 | 0.1209 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.9997 | 6,508 | 0.1523 | 0.1942 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 0.8455 | 8,558 | 0.1131 | 0.2046 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.9997 | 5,968 | 0.1665 | 0.1906 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 0.8465 | 7,999 | 0.1237 | 0.1463 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.9997 | 5,194 | 0.1905 | 0.2221 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 0.8455 | 6,523 | 0.1523 | 0.1793 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.9997 | 4,601 | 0.2168 | 0.2488 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 0.8475 | 5,583 | 0.1778 | 0.2085 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.9997 | 3,874 | 0.2558 | 0.3085 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 0.8470 | 4,180 | 0.2372 | 0.2845 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.9997 | 3,086 | 0.3136 | 0.4942 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 0.8475 | 3,396 | 0.2924 | 0.3363 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.9997 | 2,668 | 0.3728 | 0.4145 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 0.8475 | 2,630 | 0.3785 | 0.4189 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.9997 | 1,967 | 0.4934 | 0.7594 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 0.8475 | 1,906 | 0.5047 | 0.8856 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.9997 | 1,657 | 0.5991 | 0.6747 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 0.8480 | 1,673 | 0.5833 | 0.9601 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.9997 | 1,456 | 0.6830 | 0.7556 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 0.8480 | 1,154 | 0.8582 | 1.0390 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.9997 | 1,049 | 0.9531 | 0.9990 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 0.8480 | 617 | 1.6065 | 1.8168 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.9997 | 550 | 1.7629 | 2.7879 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 0.8490 | 316 | 3.0757 | 4.2420 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.9997 | 298 | 3.3007 | 3.9543 |
| RaBitQ FP16, matched bytes | nprobe=4829, k_factor=4 | 10 | 0.8460 | 141 | 7.0642 | 7.6465 |
| RaBitQ FP16, matched bytes | nprobe=4829, k_factor=4 | 100 | 0.9997 | 137 | 7.2479 | 7.8143 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.4700 | 13,438 | 0.0738 | 0.0866 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.4260 | 11,077 | 0.0885 | 0.1160 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.7435 | 12,273 | 0.0812 | 0.0974 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.7012 | 9,867 | 0.0999 | 0.1339 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.8845 | 11,576 | 0.0864 | 0.1057 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.8610 | 9,111 | 0.1078 | 0.1413 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.9560 | 11,131 | 0.0895 | 0.1042 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.9457 | 8,740 | 0.1120 | 0.1449 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.9955 | 10,713 | 0.0928 | 0.1096 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.9915 | 7,958 | 0.1223 | 0.1623 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.9995 | 10,289 | 0.0969 | 0.1082 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.9987 | 7,132 | 0.1375 | 0.1821 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 0.9995 | 9,416 | 0.1057 | 0.1245 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.9997 | 5,952 | 0.1656 | 0.2227 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 0.9995 | 8,574 | 0.1157 | 0.1420 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.9997 | 5,125 | 0.1931 | 0.2597 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 0.9995 | 7,665 | 0.1291 | 0.1594 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.9997 | 3,946 | 0.2531 | 0.3159 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 0.9995 | 6,858 | 0.1449 | 0.1684 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.9997 | 3,302 | 0.3028 | 0.3610 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 0.9995 | 5,741 | 0.1736 | 0.2044 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.9997 | 2,658 | 0.3757 | 0.4180 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 0.9995 | 4,970 | 0.2005 | 0.2245 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.9997 | 2,351 | 0.4239 | 0.4666 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 0.9995 | 3,942 | 0.2524 | 0.2841 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.9997 | 1,953 | 0.5099 | 0.5554 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 0.9995 | 3,194 | 0.3116 | 0.3483 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.9997 | 1,680 | 0.5930 | 0.6455 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 0.9995 | 2,423 | 0.4113 | 0.4505 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.9997 | 1,371 | 0.7265 | 0.7803 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 0.9995 | 1,919 | 0.5171 | 0.5873 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.9997 | 1,166 | 0.8551 | 0.9126 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 0.9995 | 1,627 | 0.6124 | 0.6693 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.9997 | 1,033 | 0.9662 | 1.0362 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 0.9995 | 1,109 | 0.9004 | 0.9718 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9997 | 776 | 1.2868 | 1.3619 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 0.9995 | 605 | 1.6452 | 1.7895 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9997 | 473 | 2.1058 | 2.2551 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 0.9995 | 299 | 3.3312 | 3.7351 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9997 | 246 | 3.9613 | 4.8279 |
| RaBitQ FP16, matched bytes | nprobe=4829, k_factor=16 | 10 | 0.9995 | 125 | 7.8545 | 9.6188 |
| RaBitQ FP16, matched bytes | nprobe=4829, k_factor=16 | 100 | 0.9997 | 122 | 8.0547 | 10.7544 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.4700 | 12,247 | 0.0794 | 0.1170 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.7435 | 11,277 | 0.0868 | 0.1209 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.8845 | 10,665 | 0.0923 | 0.1142 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.9560 | 10,116 | 0.0966 | 0.1237 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.9960 | 9,353 | 0.1042 | 0.1363 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 1.0000 | 8,371 | 0.1177 | 0.1513 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 1.0000 | 6,874 | 0.1454 | 0.1791 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 1.0000 | 6,050 | 0.1668 | 0.1957 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 1.0000 | 5,069 | 0.1937 | 0.2658 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 1.0000 | 4,647 | 0.2137 | 0.2538 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 1.0000 | 3,917 | 0.2538 | 0.2813 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 1.0000 | 3,451 | 0.2871 | 0.3337 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 1.0000 | 2,789 | 0.3542 | 0.4394 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 1.0000 | 2,314 | 0.4204 | 0.5817 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 1.0000 | 1,757 | 0.5448 | 0.7532 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 1.0000 | 1,328 | 0.7023 | 1.0608 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 1.0000 | 1,041 | 0.9576 | 1.3945 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 1.0000 | 869 | 1.1014 | 1.6698 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 1.0000 | 521 | 1.9171 | 2.3945 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 1.0000 | 291 | 3.4086 | 3.8873 |
| RaBitQ FP16, matched bytes | nprobe=4829, k_factor=64 | 10 | 1.0000 | 133 | 7.4624 | 8.8234 |

## Per-vector 10×

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 1.0000 | 13,021 | 0.0741 | 0.1176 |
| Hinny | auto | 100 | 0.9855 | 1,199 | 0.7604 | 3.1950 |
| Hinny | nprobe=1 | 10 | 0.9945 | 15,512 | 0.0595 | 0.1273 |
| Hinny | nprobe=1 | 100 | 0.9493 | 4,389 | 0.1619 | 0.7981 |
| Hinny | nprobe=2 | 10 | 1.0000 | 9,869 | 0.0694 | 0.5683 |
| Hinny | nprobe=2 | 100 | 0.9554 | 3,435 | 0.2058 | 1.9332 |
| Hinny | nprobe=3 | 10 | 1.0000 | 9,893 | 0.0708 | 0.6299 |
| Hinny | nprobe=3 | 100 | 0.9568 | 3,940 | 0.1835 | 1.4358 |
| Hinny | nprobe=4 | 10 | 1.0000 | 9,604 | 0.0758 | 0.4013 |
| Hinny | nprobe=4 | 100 | 0.9581 | 3,395 | 0.2249 | 2.0716 |
| Hinny | nprobe=6 | 10 | 1.0000 | 8,295 | 0.0891 | 0.5845 |
| Hinny | nprobe=6 | 100 | 0.9600 | 4,079 | 0.2203 | 0.6505 |
| Hinny | nprobe=8 | 10 | 1.0000 | 8,753 | 0.0920 | 0.2571 |
| Hinny | nprobe=8 | 100 | 0.9613 | 3,509 | 0.2423 | 1.4631 |
| Hinny | nprobe=12 | 10 | 1.0000 | 7,181 | 0.1073 | 0.7374 |
| Hinny | nprobe=12 | 100 | 0.9633 | 2,822 | 0.2776 | 2.2466 |
| Hinny | nprobe=16 | 10 | 1.0000 | 6,264 | 0.1233 | 0.6138 |
| Hinny | nprobe=16 | 100 | 0.9649 | 2,948 | 0.2730 | 1.8139 |
| Hinny | nprobe=24 | 10 | 1.0000 | 5,225 | 0.1491 | 0.3991 |
| Hinny | nprobe=24 | 100 | 0.9682 | 2,519 | 0.3336 | 3.4758 |
| Hinny | nprobe=32 | 10 | 1.0000 | 4,658 | 0.1748 | 0.6911 |
| Hinny | nprobe=32 | 100 | 0.9708 | 2,275 | 0.3782 | 1.9522 |
| Hinny | nprobe=48 | 10 | 1.0000 | 3,996 | 0.2198 | 0.6260 |
| Hinny | nprobe=48 | 100 | 0.9742 | 1,685 | 0.4426 | 5.6036 |
| Hinny | nprobe=64 | 10 | 1.0000 | 2,891 | 0.2650 | 2.2003 |
| Hinny | nprobe=64 | 100 | 0.9765 | 1,377 | 0.5405 | 4.8216 |
| Hinny | nprobe=96 | 10 | 1.0000 | 1,525 | 0.3621 | 5.9708 |
| Hinny | nprobe=96 | 100 | 0.9813 | 992 | 0.5896 | 13.4783 |
| Hinny | nprobe=128 | 10 | 1.0000 | 1,772 | 0.4149 | 4.5587 |
| Hinny | nprobe=128 | 100 | 0.9851 | 1,185 | 0.7372 | 3.7272 |
| Hinny | nprobe=192 | 10 | 1.0000 | 1,559 | 0.5728 | 2.7472 |
| Hinny | nprobe=192 | 100 | 0.9940 | 988 | 0.8791 | 3.9894 |
| Hinny | nprobe=256 | 10 | 1.0000 | 1,189 | 0.7206 | 3.7996 |
| Hinny | nprobe=256 | 100 | 0.9994 | 818 | 1.0631 | 5.8768 |
| Hinny | nprobe=320 | 10 | 1.0000 | 1,663 | 0.6014 | 0.7601 |
| Hinny | nprobe=320 | 100 | 0.9999 | 1,374 | 0.7127 | 1.0073 |
| Hinny | nprobe=632 | 10 | 1.0000 | 1,408 | 0.6585 | 1.1018 |
| Hinny | nprobe=632 | 100 | 0.9999 | 1,202 | 0.8086 | 1.2031 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.9990 | 60,769 | 0.0163 | 0.0200 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.9528 | 16,935 | 0.0597 | 0.0899 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 1.0000 | 52,109 | 0.0189 | 0.0267 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.9598 | 13,292 | 0.0746 | 0.0942 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 1.0000 | 39,810 | 0.0253 | 0.0292 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.9666 | 10,904 | 0.0907 | 0.1136 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 1.0000 | 27,214 | 0.0366 | 0.0452 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.9724 | 8,951 | 0.1118 | 0.1327 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 1.0000 | 17,398 | 0.0573 | 0.0658 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.9777 | 6,992 | 0.1434 | 0.1645 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 1.0000 | 10,572 | 0.0940 | 0.1096 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.9829 | 5,184 | 0.1927 | 0.2151 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 1.0000 | 5,957 | 0.1661 | 0.1949 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.9890 | 3,548 | 0.2807 | 0.3138 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 1.0000 | 3,211 | 0.3091 | 0.3471 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.9932 | 2,291 | 0.4355 | 0.4846 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 10 | 1.0000 | 998 | 0.9935 | 1.0955 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 100 | 0.9951 | 871 | 1.1431 | 1.2333 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.9990 | 31,500 | 0.0318 | 0.0387 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.9528 | 10,918 | 0.0835 | 0.1519 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 1.0000 | 26,311 | 0.0377 | 0.0503 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.9598 | 6,642 | 0.1520 | 0.2264 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 1.0000 | 20,236 | 0.0495 | 0.0587 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.9667 | 4,170 | 0.2418 | 0.2832 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 1.0000 | 16,084 | 0.0629 | 0.0755 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.9725 | 3,301 | 0.3025 | 0.3400 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 1.0000 | 11,454 | 0.0871 | 0.1114 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.9778 | 2,654 | 0.3767 | 0.4103 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 1.0000 | 7,718 | 0.1293 | 0.1502 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.9836 | 2,070 | 0.4818 | 0.5503 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 1.0000 | 4,866 | 0.2050 | 0.2351 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.9906 | 1,522 | 0.6303 | 1.0157 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 1.0000 | 2,727 | 0.3577 | 0.6085 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9959 | 1,230 | 0.8104 | 0.9092 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 10 | 1.0000 | 941 | 1.0537 | 1.2233 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 100 | 0.9993 | 618 | 1.6168 | 1.7605 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.9990 | 40,396 | 0.0235 | 0.0549 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.9528 | 12,509 | 0.0779 | 0.1669 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 1.0000 | 49,337 | 0.0199 | 0.0282 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.9598 | 12,173 | 0.0821 | 0.1003 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 1.0000 | 36,577 | 0.0273 | 0.0336 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.9666 | 10,099 | 0.0988 | 0.1185 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 1.0000 | 26,855 | 0.0373 | 0.0438 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.9724 | 8,225 | 0.1217 | 0.1453 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 1.0000 | 17,319 | 0.0575 | 0.0686 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.9777 | 6,628 | 0.1513 | 0.1721 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 1.0000 | 10,522 | 0.0942 | 0.1102 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.9829 | 4,964 | 0.2015 | 0.2344 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 1.0000 | 5,945 | 0.1666 | 0.1950 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.9890 | 3,477 | 0.2867 | 0.3210 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 1.0000 | 3,211 | 0.3092 | 0.3507 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.9932 | 2,257 | 0.4420 | 0.4848 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 10 | 1.0000 | 1,001 | 0.9901 | 1.0856 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 100 | 0.9951 | 861 | 1.1539 | 1.2711 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.9990 | 27,603 | 0.0362 | 0.0449 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.9528 | 9,387 | 0.0969 | 0.1775 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 1.0000 | 23,256 | 0.0428 | 0.0582 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.9598 | 5,713 | 0.1756 | 0.2576 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 1.0000 | 19,545 | 0.0512 | 0.0634 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.9667 | 3,569 | 0.2837 | 0.3265 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 1.0000 | 15,198 | 0.0665 | 0.0790 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.9725 | 2,965 | 0.3367 | 0.3785 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 1.0000 | 10,956 | 0.0914 | 0.1118 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.9778 | 2,426 | 0.4120 | 0.4518 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 1.0000 | 7,583 | 0.1317 | 0.1542 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.9836 | 1,968 | 0.5083 | 0.5585 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 1.0000 | 4,805 | 0.2072 | 0.2420 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9906 | 1,563 | 0.6390 | 0.6853 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 1.0000 | 2,811 | 0.3539 | 0.3885 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9959 | 1,168 | 0.8518 | 0.9547 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 10 | 1.0000 | 941 | 1.0525 | 1.2107 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9994 | 606 | 1.6421 | 1.8441 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.9620 | 57,636 | 0.0169 | 0.0337 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.9528 | 15,950 | 0.0646 | 0.1047 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.9630 | 55,232 | 0.0176 | 0.0323 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.9598 | 14,803 | 0.0672 | 0.0946 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.9630 | 53,337 | 0.0186 | 0.0226 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.9665 | 14,079 | 0.0701 | 0.0994 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.9630 | 43,213 | 0.0225 | 0.0386 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.9718 | 12,997 | 0.0757 | 0.1237 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.9630 | 33,804 | 0.0288 | 0.0495 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.9758 | 11,216 | 0.0865 | 0.1604 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.9630 | 25,280 | 0.0393 | 0.0473 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.9791 | 9,794 | 0.1014 | 0.1248 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.9630 | 16,577 | 0.0599 | 0.0762 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.9827 | 7,626 | 0.1296 | 0.1631 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.9630 | 9,944 | 0.0998 | 0.1272 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.9849 | 5,333 | 0.1844 | 0.2542 |
| PQ FP32 | nprobe=447, k_factor=4 | 10 | 0.9630 | 3,498 | 0.2814 | 0.3630 |
| PQ FP32 | nprobe=447, k_factor=4 | 100 | 0.9856 | 2,597 | 0.3797 | 0.4592 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.9990 | 32,341 | 0.0310 | 0.0472 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.9528 | 12,321 | 0.0737 | 0.1519 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 1.0000 | 30,829 | 0.0324 | 0.0486 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.9598 | 6,928 | 0.1445 | 0.2426 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 1.0000 | 27,509 | 0.0359 | 0.0591 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.9667 | 4,229 | 0.2380 | 0.3526 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 1.0000 | 23,733 | 0.0414 | 0.0622 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.9725 | 4,020 | 0.2453 | 0.3385 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 1.0000 | 20,143 | 0.0488 | 0.0757 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.9778 | 3,978 | 0.2505 | 0.2966 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 1.0000 | 15,646 | 0.0635 | 0.0770 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.9836 | 3,691 | 0.2700 | 0.3120 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 1.0000 | 11,199 | 0.0878 | 0.1117 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9898 | 3,247 | 0.3071 | 0.3388 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 1.0000 | 7,769 | 0.1283 | 0.1490 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9941 | 2,414 | 0.4036 | 0.6138 |
| PQ FP32 | nprobe=447, k_factor=16 | 10 | 1.0000 | 3,196 | 0.3115 | 0.3412 |
| PQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9960 | 1,558 | 0.6355 | 0.7599 |
| IVFFlat | nprobe=1 | 10 | 0.9990 | 62,602 | 0.0159 | 0.0230 |
| IVFFlat | nprobe=1 | 100 | 0.9528 | 44,523 | 0.0228 | 0.0302 |
| IVFFlat | nprobe=2 | 10 | 1.0000 | 44,887 | 0.0225 | 0.0311 |
| IVFFlat | nprobe=2 | 100 | 0.9598 | 34,082 | 0.0290 | 0.0433 |
| IVFFlat | nprobe=4 | 10 | 1.0000 | 28,225 | 0.0348 | 0.0462 |
| IVFFlat | nprobe=4 | 100 | 0.9667 | 23,477 | 0.0424 | 0.0562 |
| IVFFlat | nprobe=8 | 10 | 1.0000 | 15,546 | 0.0636 | 0.0922 |
| IVFFlat | nprobe=8 | 100 | 0.9725 | 13,932 | 0.0709 | 0.1081 |
| IVFFlat | nprobe=16 | 10 | 1.0000 | 8,674 | 0.1158 | 0.1397 |
| IVFFlat | nprobe=16 | 100 | 0.9778 | 7,901 | 0.1265 | 0.1582 |
| IVFFlat | nprobe=32 | 10 | 1.0000 | 4,250 | 0.2287 | 0.3314 |
| IVFFlat | nprobe=32 | 100 | 0.9838 | 4,310 | 0.2306 | 0.2796 |
| IVFFlat | nprobe=64 | 10 | 1.0000 | 2,277 | 0.4352 | 0.5271 |
| IVFFlat | nprobe=64 | 100 | 0.9908 | 2,276 | 0.4366 | 0.5046 |
| IVFFlat | nprobe=128 | 10 | 1.0000 | 1,147 | 0.8613 | 1.1290 |
| IVFFlat | nprobe=128 | 100 | 0.9962 | 1,144 | 0.8659 | 1.0328 |
| IVFFlat | nprobe=447 | 10 | 1.0000 | 333 | 2.9701 | 3.4179 |
| IVFFlat | nprobe=447 | 100 | 1.0000 | 331 | 2.9879 | 3.3550 |
| HNSWFlat | efSearch=16 | 10 | 0.9695 | 31,525 | 0.0291 | 0.0627 |
| HNSWFlat | efSearch=16 | 100 | 0.6532 | 22,168 | 0.0408 | 0.0949 |
| HNSWFlat | efSearch=64 | 10 | 0.9980 | 13,537 | 0.0691 | 0.1493 |
| HNSWFlat | efSearch=64 | 100 | 0.6854 | 11,816 | 0.0797 | 0.1596 |
| HNSWFlat | efSearch=256 | 10 | 0.9995 | 2,608 | 0.3690 | 0.6181 |
| HNSWFlat | efSearch=256 | 100 | 0.7281 | 2,637 | 0.3692 | 0.5794 |
| HNSWFlat | efSearch=1024 | 10 | 1.0000 | 544 | 1.8079 | 2.1105 |
| HNSWFlat | efSearch=1024 | 100 | 0.7702 | 490 | 1.9886 | 2.6430 |
| USearch FP16 | expansion_search=16 | 10 | 0.9700 | 4,918 | 0.1933 | 0.3710 |
| USearch FP16 | expansion_search=16 | 100 | 0.7582 | 1,806 | 0.5342 | 0.9574 |
| USearch FP16 | expansion_search=64 | 10 | 1.0000 | 3,079 | 0.3138 | 0.5366 |
| USearch FP16 | expansion_search=64 | 100 | 0.7582 | 1,902 | 0.5120 | 0.9083 |
| USearch FP16 | expansion_search=256 | 10 | 1.0000 | 537 | 1.8411 | 2.4474 |
| USearch FP16 | expansion_search=256 | 100 | 0.7873 | 616 | 1.6192 | 2.0617 |
| USearch FP16 | expansion_search=1024 | 10 | 1.0000 | 150 | 6.5384 | 8.2359 |
| USearch FP16 | expansion_search=1024 | 100 | 0.8270 | 137 | 6.9855 | 10.2209 |
| FlatIP | exhaustive | 10 | 1.0000 | 367 | 2.6929 | 2.9893 |
| FlatIP | exhaustive | 100 | 1.0000 | 354 | 2.7742 | 3.7976 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.8035 | 78,286 | 0.0127 | 0.0140 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.9416 | 35,343 | 0.0283 | 0.0349 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.8040 | 63,763 | 0.0156 | 0.0180 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.9418 | 28,340 | 0.0346 | 0.0475 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.8050 | 54,224 | 0.0183 | 0.0246 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.9391 | 27,210 | 0.0368 | 0.0452 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.8050 | 48,290 | 0.0206 | 0.0254 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.9363 | 25,175 | 0.0397 | 0.0475 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.8045 | 36,438 | 0.0271 | 0.0346 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.9315 | 21,201 | 0.0473 | 0.0551 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.8050 | 32,564 | 0.0305 | 0.0365 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.9271 | 18,121 | 0.0554 | 0.0658 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.8050 | 24,146 | 0.0410 | 0.0533 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.9200 | 15,122 | 0.0662 | 0.0782 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.8050 | 19,801 | 0.0500 | 0.0656 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.9153 | 13,198 | 0.0758 | 0.0863 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.8045 | 14,667 | 0.0678 | 0.0762 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.9079 | 10,114 | 0.0978 | 0.1331 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.8050 | 11,566 | 0.0859 | 0.0975 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.9025 | 8,582 | 0.1163 | 0.1377 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.8055 | 8,042 | 0.1229 | 0.1473 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.8954 | 6,557 | 0.1517 | 0.1734 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.8060 | 6,197 | 0.1597 | 0.1861 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.8910 | 5,220 | 0.1901 | 0.2178 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.8050 | 4,330 | 0.2288 | 0.2615 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.8848 | 3,804 | 0.2609 | 0.2896 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.8045 | 3,306 | 0.2994 | 0.3460 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.8809 | 2,990 | 0.3312 | 0.3753 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.8050 | 2,272 | 0.4356 | 0.4977 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.8769 | 2,099 | 0.4705 | 0.5448 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.8055 | 1,601 | 0.5832 | 1.0053 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.8743 | 1,627 | 0.6095 | 0.6801 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 10 | 0.8065 | 1,402 | 0.7048 | 0.7887 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 100 | 0.8735 | 1,331 | 0.7432 | 0.8400 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 10 | 0.8055 | 1,016 | 0.9757 | 1.1050 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 100 | 0.8727 | 979 | 1.0132 | 1.1073 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.9990 | 57,106 | 0.0175 | 0.0200 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.9528 | 16,367 | 0.0621 | 0.0783 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 1.0000 | 45,520 | 0.0217 | 0.0325 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.9598 | 13,633 | 0.0728 | 0.0939 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 1.0000 | 41,834 | 0.0238 | 0.0278 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.9638 | 12,080 | 0.0826 | 0.0985 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 1.0000 | 36,390 | 0.0275 | 0.0315 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.9667 | 11,261 | 0.0879 | 0.1036 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 1.0000 | 29,407 | 0.0338 | 0.0424 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.9700 | 10,043 | 0.0994 | 0.1156 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 1.0000 | 26,390 | 0.0381 | 0.0425 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.9722 | 8,757 | 0.1147 | 0.1369 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 1.0000 | 20,970 | 0.0478 | 0.0538 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.9748 | 7,726 | 0.1306 | 0.1541 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 1.0000 | 17,175 | 0.0578 | 0.0695 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.9772 | 6,813 | 0.1470 | 0.1766 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 1.0000 | 13,011 | 0.0765 | 0.0879 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.9799 | 5,790 | 0.1724 | 0.2064 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 1.0000 | 10,396 | 0.0955 | 0.1136 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.9822 | 5,107 | 0.1953 | 0.2275 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 1.0000 | 7,248 | 0.1353 | 0.1940 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.9856 | 4,163 | 0.2398 | 0.2705 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 1.0000 | 5,812 | 0.1690 | 0.2083 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.9878 | 3,521 | 0.2823 | 0.3244 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 1.0000 | 4,193 | 0.2357 | 0.2680 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.9904 | 2,786 | 0.3567 | 0.4035 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 1.0000 | 3,207 | 0.3091 | 0.3475 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.9919 | 2,294 | 0.4333 | 0.4873 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 1.0000 | 1,928 | 0.4748 | 0.9175 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.9933 | 1,643 | 0.5880 | 0.8143 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 1.0000 | 1,604 | 0.6000 | 0.8785 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.9935 | 1,239 | 0.7684 | 1.0283 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 10 | 1.0000 | 1,329 | 0.7287 | 1.2279 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 100 | 0.9936 | 1,154 | 0.8603 | 0.9549 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 10 | 1.0000 | 1,002 | 0.9864 | 1.0984 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 100 | 0.9936 | 875 | 1.1321 | 1.2787 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.9990 | 28,357 | 0.0351 | 0.0422 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.9528 | 11,034 | 0.0835 | 0.1588 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 1.0000 | 24,633 | 0.0405 | 0.0513 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.9598 | 6,545 | 0.1536 | 0.2197 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 1.0000 | 22,113 | 0.0449 | 0.0578 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.9638 | 4,874 | 0.2068 | 0.2595 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 1.0000 | 19,790 | 0.0506 | 0.0638 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.9667 | 4,246 | 0.2379 | 0.2673 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 1.0000 | 17,560 | 0.0573 | 0.0713 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.9701 | 3,674 | 0.2720 | 0.3070 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 1.0000 | 15,445 | 0.0655 | 0.0756 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.9725 | 3,282 | 0.3034 | 0.3465 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 1.0000 | 12,941 | 0.0779 | 0.0912 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.9752 | 2,907 | 0.3430 | 0.3795 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 1.0000 | 11,342 | 0.0882 | 0.1101 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.9778 | 2,646 | 0.3781 | 0.4203 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 1.0000 | 9,213 | 0.1089 | 0.1243 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.9810 | 2,340 | 0.4276 | 0.4748 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 1.0000 | 7,695 | 0.1295 | 0.1503 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.9837 | 2,118 | 0.4712 | 0.5144 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 1.0000 | 5,968 | 0.1670 | 0.1870 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.9878 | 1,838 | 0.5427 | 0.6033 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 1.0000 | 4,820 | 0.2059 | 0.2330 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.9903 | 1,651 | 0.6044 | 0.6618 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 1.0000 | 3,563 | 0.2781 | 0.3181 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.9937 | 1,407 | 0.7094 | 0.7693 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 1.0000 | 2,844 | 0.3499 | 0.3847 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9956 | 1,190 | 0.8276 | 1.0526 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 1.0000 | 1,930 | 0.5054 | 0.7121 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9980 | 1,002 | 0.9897 | 1.1497 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 1.0000 | 1,427 | 0.6597 | 1.0582 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9984 | 862 | 1.1508 | 1.3197 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 10 | 1.0000 | 1,283 | 0.7722 | 0.8720 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 100 | 0.9987 | 761 | 1.3076 | 1.4054 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 10 | 1.0000 | 931 | 1.0388 | 1.4718 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 100 | 0.9988 | 586 | 1.6158 | 2.3274 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.9990 | 13,474 | 0.0700 | 0.1112 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 1.0000 | 10,031 | 0.0995 | 0.1263 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 1.0000 | 8,865 | 0.1125 | 0.1401 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 1.0000 | 8,078 | 0.1234 | 0.1435 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 1.0000 | 7,219 | 0.1378 | 0.1584 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 1.0000 | 6,447 | 0.1536 | 0.2083 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 1.0000 | 5,318 | 0.1831 | 0.2955 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 1.0000 | 5,041 | 0.1981 | 0.2377 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 1.0000 | 4,486 | 0.2235 | 0.2497 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 1.0000 | 4,001 | 0.2499 | 0.2773 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 1.0000 | 3,349 | 0.2986 | 0.3307 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 1.0000 | 2,887 | 0.3456 | 0.3765 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 1.0000 | 2,328 | 0.4285 | 0.4693 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 1.0000 | 1,869 | 0.5162 | 0.7734 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 1.0000 | 1,520 | 0.6532 | 0.7155 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 1.0000 | 1,159 | 0.8261 | 1.1982 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=64 | 10 | 1.0000 | 1,050 | 0.9466 | 1.0379 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 10 | 1.0000 | 814 | 1.2185 | 1.3322 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.4065 | 14,007 | 0.0660 | 0.1021 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.4067 | 13,139 | 0.0744 | 0.1177 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.6155 | 13,018 | 0.0685 | 0.1087 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.6512 | 9,137 | 0.1142 | 0.1537 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.7270 | 11,792 | 0.0763 | 0.1104 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.8026 | 10,411 | 0.0901 | 0.1283 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.7775 | 13,638 | 0.0717 | 0.1079 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.8843 | 11,081 | 0.0877 | 0.1390 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.8010 | 12,881 | 0.0753 | 0.1299 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.9358 | 11,074 | 0.0886 | 0.1210 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.8025 | 12,526 | 0.0774 | 0.1117 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.9434 | 10,565 | 0.0929 | 0.1412 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.8025 | 10,979 | 0.0869 | 0.1303 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.9429 | 9,040 | 0.1067 | 0.1705 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.8030 | 9,912 | 0.0965 | 0.1524 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.9402 | 7,884 | 0.1172 | 0.1887 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.8025 | 7,657 | 0.1280 | 0.1936 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.9341 | 7,399 | 0.1309 | 0.2107 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.8025 | 8,762 | 0.1133 | 0.1247 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.9295 | 6,912 | 0.1399 | 0.2023 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.8035 | 4,809 | 0.1929 | 0.7223 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.9219 | 5,175 | 0.1813 | 0.3034 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.8030 | 5,558 | 0.1754 | 0.2677 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.9163 | 4,847 | 0.2026 | 0.3032 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.8030 | 3,726 | 0.2579 | 0.3450 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.9076 | 3,389 | 0.3122 | 0.3679 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.8030 | 2,879 | 0.3534 | 0.4096 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.9017 | 2,979 | 0.3300 | 0.4678 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.8020 | 2,546 | 0.3877 | 0.4878 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.8952 | 2,379 | 0.4137 | 0.4966 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.8030 | 2,047 | 0.4812 | 0.5774 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.8900 | 1,920 | 0.5152 | 0.6226 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.8035 | 1,710 | 0.5775 | 0.6747 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.8866 | 1,620 | 0.6097 | 0.7197 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.8030 | 1,148 | 0.8621 | 1.0020 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.8810 | 1,111 | 0.8906 | 1.0081 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.8020 | 618 | 1.6020 | 1.8145 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.8761 | 607 | 1.6318 | 1.8435 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.8015 | 322 | 3.0784 | 3.5170 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.8737 | 311 | 3.1584 | 3.8871 |
| RaBitQ FP16, matched bytes | nprobe=4718, k_factor=1 | 10 | 0.8025 | 142 | 7.0076 | 7.9046 |
| RaBitQ FP16, matched bytes | nprobe=4718, k_factor=1 | 100 | 0.8736 | 137 | 7.2342 | 8.3009 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.4245 | 14,588 | 0.0682 | 0.0771 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.4070 | 12,611 | 0.0776 | 0.1105 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.6715 | 14,075 | 0.0708 | 0.0843 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.6524 | 11,340 | 0.0878 | 0.1143 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.8375 | 13,745 | 0.0721 | 0.0953 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.8055 | 10,855 | 0.0917 | 0.1113 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.9310 | 13,371 | 0.0744 | 0.0897 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.8904 | 10,117 | 0.0973 | 0.1222 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.9900 | 12,859 | 0.0762 | 0.0971 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.9486 | 9,377 | 0.1041 | 0.1272 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.9995 | 12,506 | 0.0795 | 0.0897 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.9626 | 8,413 | 0.1190 | 0.1413 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 1.0000 | 10,580 | 0.0911 | 0.1627 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.9712 | 7,517 | 0.1332 | 0.1549 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 1.0000 | 10,434 | 0.0953 | 0.1205 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.9764 | 6,824 | 0.1457 | 0.1644 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 1.0000 | 9,240 | 0.1074 | 0.1223 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.9808 | 5,877 | 0.1686 | 0.2032 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 1.0000 | 6,873 | 0.1324 | 0.2135 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.9841 | 4,604 | 0.2018 | 0.3168 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 1.0000 | 5,987 | 0.1604 | 0.2370 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.9884 | 4,503 | 0.2203 | 0.2568 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 1.0000 | 5,579 | 0.1776 | 0.2059 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.9910 | 3,669 | 0.2555 | 0.3055 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 1.0000 | 4,200 | 0.2348 | 0.2807 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.9929 | 3,111 | 0.3185 | 0.3816 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 1.0000 | 3,366 | 0.2943 | 0.3461 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.9942 | 2,590 | 0.3832 | 0.4369 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 1.0000 | 2,553 | 0.3878 | 0.4418 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.9952 | 2,076 | 0.4773 | 0.5348 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 1.0000 | 2,056 | 0.4801 | 0.5568 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.9957 | 1,707 | 0.5819 | 0.6456 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 1.0000 | 1,710 | 0.5779 | 0.6444 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.9953 | 1,461 | 0.6786 | 0.7549 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 1.0000 | 1,145 | 0.8643 | 0.9739 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.9951 | 1,019 | 0.9698 | 1.0952 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 1.0000 | 597 | 1.6331 | 2.3534 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.9945 | 568 | 1.7419 | 1.9735 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 1.0000 | 317 | 3.1312 | 3.5262 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.9940 | 304 | 3.2645 | 3.6527 |
| RaBitQ FP16, matched bytes | nprobe=4718, k_factor=4 | 10 | 1.0000 | 133 | 7.4137 | 9.7566 |
| RaBitQ FP16, matched bytes | nprobe=4718, k_factor=4 | 100 | 0.9937 | 132 | 7.5264 | 8.6541 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.4245 | 13,474 | 0.0730 | 0.1015 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.4070 | 11,154 | 0.0883 | 0.1105 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.6715 | 13,020 | 0.0770 | 0.0848 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.6524 | 10,331 | 0.0962 | 0.1224 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.8375 | 11,933 | 0.0835 | 0.0989 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.8055 | 9,717 | 0.1016 | 0.1300 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.9310 | 11,744 | 0.0846 | 0.1033 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.8904 | 9,198 | 0.1068 | 0.1427 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.9900 | 11,026 | 0.0901 | 0.1021 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.9486 | 8,278 | 0.1172 | 0.1630 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.9995 | 10,426 | 0.0954 | 0.1146 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.9626 | 7,329 | 0.1338 | 0.1832 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 1.0000 | 9,519 | 0.1041 | 0.1351 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.9712 | 6,105 | 0.1604 | 0.2148 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 1.0000 | 8,859 | 0.1123 | 0.1299 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.9764 | 5,126 | 0.1917 | 0.2533 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 1.0000 | 7,754 | 0.1280 | 0.1450 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.9809 | 4,029 | 0.2492 | 0.3084 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 1.0000 | 6,586 | 0.1504 | 0.1780 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.9843 | 2,961 | 0.3309 | 0.4820 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 1.0000 | 5,733 | 0.1729 | 0.2029 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.9888 | 2,529 | 0.3879 | 0.5458 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 1.0000 | 4,950 | 0.2008 | 0.2295 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.9917 | 2,333 | 0.4276 | 0.4781 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 1.0000 | 3,759 | 0.2635 | 0.3132 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.9943 | 1,944 | 0.5120 | 0.5705 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 1.0000 | 3,164 | 0.3139 | 0.3545 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.9960 | 1,695 | 0.5880 | 0.6392 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 1.0000 | 2,382 | 0.4179 | 0.4688 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.9976 | 1,359 | 0.7326 | 0.8265 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 1.0000 | 1,898 | 0.5231 | 0.6055 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.9986 | 1,136 | 0.8771 | 0.9649 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 1.0000 | 1,607 | 0.6156 | 0.6981 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.9988 | 962 | 0.9922 | 1.4008 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 1.0000 | 1,069 | 0.9212 | 1.1084 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9990 | 758 | 1.3077 | 1.5169 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 1.0000 | 585 | 1.6824 | 2.0766 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9990 | 457 | 2.1652 | 2.5668 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 1.0000 | 320 | 3.0876 | 3.4939 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9990 | 280 | 3.5332 | 3.9284 |
| RaBitQ FP16, matched bytes | nprobe=4718, k_factor=16 | 10 | 1.0000 | 146 | 6.7453 | 7.6276 |
| RaBitQ FP16, matched bytes | nprobe=4718, k_factor=16 | 100 | 0.9989 | 136 | 7.2897 | 8.1479 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.4245 | 12,561 | 0.0786 | 0.0980 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.6715 | 11,582 | 0.0857 | 0.1086 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.8375 | 10,955 | 0.0904 | 0.1143 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.9310 | 10,138 | 0.0972 | 0.1275 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.9900 | 9,441 | 0.1037 | 0.1338 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.9995 | 8,406 | 0.1178 | 0.1518 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 1.0000 | 6,931 | 0.1443 | 0.1762 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 1.0000 | 6,078 | 0.1665 | 0.1888 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 1.0000 | 5,258 | 0.1896 | 0.2219 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 1.0000 | 4,717 | 0.2114 | 0.2374 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 1.0000 | 4,036 | 0.2468 | 0.2713 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 1.0000 | 3,566 | 0.2792 | 0.3079 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 1.0000 | 2,889 | 0.3438 | 0.3850 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 1.0000 | 2,446 | 0.4067 | 0.4562 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 1.0000 | 1,918 | 0.5172 | 0.5831 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 1.0000 | 1,594 | 0.6235 | 0.6885 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 1.0000 | 1,371 | 0.7248 | 0.8053 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 1.0000 | 973 | 1.0218 | 1.1333 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 1.0000 | 546 | 1.7874 | 2.5618 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 1.0000 | 302 | 3.2583 | 3.8904 |
| RaBitQ FP16, matched bytes | nprobe=4718, k_factor=64 | 10 | 1.0000 | 137 | 7.2876 | 8.3739 |

## Per-vector 100×

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 1.0000 | 30,389 | 0.0314 | 0.0507 |
| Hinny | auto | 100 | 0.9976 | 1,477 | 0.6738 | 0.8601 |
| Hinny | nprobe=1 | 10 | 1.0000 | 38,269 | 0.0246 | 0.0463 |
| Hinny | nprobe=1 | 100 | 0.6169 | 17,108 | 0.0566 | 0.0869 |
| Hinny | nprobe=2 | 10 | 1.0000 | 36,504 | 0.0261 | 0.0465 |
| Hinny | nprobe=2 | 100 | 0.6280 | 14,211 | 0.0688 | 0.0956 |
| Hinny | nprobe=3 | 10 | 1.0000 | 33,940 | 0.0280 | 0.0492 |
| Hinny | nprobe=3 | 100 | 0.6364 | 12,326 | 0.0798 | 0.1076 |
| Hinny | nprobe=4 | 10 | 1.0000 | 30,982 | 0.0307 | 0.0566 |
| Hinny | nprobe=4 | 100 | 0.6430 | 11,231 | 0.0866 | 0.1407 |
| Hinny | nprobe=6 | 10 | 1.0000 | 27,438 | 0.0340 | 0.0583 |
| Hinny | nprobe=6 | 100 | 0.6516 | 9,612 | 0.1011 | 0.1303 |
| Hinny | nprobe=8 | 10 | 1.0000 | 25,714 | 0.0375 | 0.0563 |
| Hinny | nprobe=8 | 100 | 0.6610 | 9,026 | 0.1100 | 0.1368 |
| Hinny | nprobe=12 | 10 | 1.0000 | 22,500 | 0.0430 | 0.0605 |
| Hinny | nprobe=12 | 100 | 0.6770 | 7,642 | 0.1304 | 0.1587 |
| Hinny | nprobe=16 | 10 | 1.0000 | 18,739 | 0.0514 | 0.0756 |
| Hinny | nprobe=16 | 100 | 0.6887 | 6,645 | 0.1479 | 0.1977 |
| Hinny | nprobe=24 | 10 | 1.0000 | 15,554 | 0.0630 | 0.0816 |
| Hinny | nprobe=24 | 100 | 0.7155 | 5,548 | 0.1776 | 0.2669 |
| Hinny | nprobe=32 | 10 | 1.0000 | 12,961 | 0.0757 | 0.0960 |
| Hinny | nprobe=32 | 100 | 0.7372 | 4,698 | 0.2110 | 0.2629 |
| Hinny | nprobe=48 | 10 | 1.0000 | 10,491 | 0.0939 | 0.1128 |
| Hinny | nprobe=48 | 100 | 0.7720 | 4,029 | 0.2463 | 0.3401 |
| Hinny | nprobe=64 | 10 | 1.0000 | 7,937 | 0.1202 | 0.2241 |
| Hinny | nprobe=64 | 100 | 0.8013 | 3,357 | 0.2964 | 0.4055 |
| Hinny | nprobe=96 | 10 | 1.0000 | 6,751 | 0.1462 | 0.1703 |
| Hinny | nprobe=96 | 100 | 0.8354 | 2,743 | 0.3621 | 0.4624 |
| Hinny | nprobe=128 | 10 | 1.0000 | 5,592 | 0.1770 | 0.2030 |
| Hinny | nprobe=128 | 100 | 0.8615 | 2,347 | 0.4257 | 0.5249 |
| Hinny | nprobe=192 | 10 | 1.0000 | 4,004 | 0.2452 | 0.3249 |
| Hinny | nprobe=192 | 100 | 0.9162 | 1,899 | 0.5251 | 0.6413 |
| Hinny | nprobe=256 | 10 | 1.0000 | 3,372 | 0.2941 | 0.3467 |
| Hinny | nprobe=256 | 100 | 0.9805 | 1,623 | 0.6157 | 0.7304 |
| Hinny | nprobe=320 | 10 | 1.0000 | 2,252 | 0.4082 | 0.6912 |
| Hinny | nprobe=320 | 100 | 0.9973 | 1,064 | 0.9394 | 1.2325 |
| Hinny | nprobe=632 | 10 | 1.0000 | 1,181 | 0.8194 | 1.2056 |
| Hinny | nprobe=632 | 100 | 0.9998 | 707 | 1.3917 | 1.8552 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.9950 | 51,609 | 0.0183 | 0.0560 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.6201 | 15,374 | 0.0656 | 0.1191 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 1.0000 | 44,464 | 0.0211 | 0.0577 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.6511 | 13,205 | 0.0749 | 0.1048 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 1.0000 | 38,364 | 0.0260 | 0.0330 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.6856 | 10,736 | 0.0930 | 0.1140 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 1.0000 | 26,785 | 0.0371 | 0.0500 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.7264 | 7,231 | 0.1277 | 0.2086 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 1.0000 | 11,236 | 0.0829 | 0.1685 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.7729 | 6,337 | 0.1522 | 0.2628 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 1.0000 | 9,678 | 0.1004 | 0.1612 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.8182 | 5,111 | 0.1953 | 0.2225 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 1.0000 | 5,844 | 0.1672 | 0.1994 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.8600 | 3,445 | 0.2865 | 0.3403 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 1.0000 | 3,002 | 0.3242 | 0.4751 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.8893 | 2,146 | 0.4575 | 0.5993 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 10 | 1.0000 | 904 | 1.0314 | 1.7907 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 100 | 0.9021 | 840 | 1.1598 | 1.3929 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.9950 | 29,894 | 0.0335 | 0.0484 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.6201 | 10,700 | 0.0878 | 0.1571 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 1.0000 | 24,201 | 0.0410 | 0.0573 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.6511 | 6,448 | 0.1546 | 0.2393 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 1.0000 | 20,630 | 0.0486 | 0.0583 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.6857 | 4,168 | 0.2426 | 0.2855 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 1.0000 | 15,556 | 0.0636 | 0.0938 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.7274 | 3,232 | 0.3069 | 0.3934 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 1.0000 | 11,151 | 0.0891 | 0.1130 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.7776 | 2,634 | 0.3775 | 0.4350 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 1.0000 | 7,543 | 0.1302 | 0.1741 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.8324 | 2,063 | 0.4823 | 0.5973 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 1.0000 | 4,817 | 0.2041 | 0.2377 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.8907 | 1,628 | 0.6130 | 0.7029 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 1.0000 | 2,692 | 0.3663 | 0.4569 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9416 | 1,209 | 0.8233 | 0.9292 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 10 | 1.0000 | 935 | 1.0410 | 1.2315 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 100 | 0.9785 | 612 | 1.6091 | 1.8406 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.9950 | 51,744 | 0.0191 | 0.0231 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.6201 | 13,600 | 0.0756 | 0.0997 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 1.0000 | 49,077 | 0.0202 | 0.0244 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.6511 | 12,037 | 0.0828 | 0.1003 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 1.0000 | 37,348 | 0.0265 | 0.0349 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.6856 | 10,048 | 0.0993 | 0.1271 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 1.0000 | 26,667 | 0.0373 | 0.0459 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.7264 | 8,343 | 0.1200 | 0.1447 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 1.0000 | 17,186 | 0.0577 | 0.0685 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.7729 | 6,577 | 0.1516 | 0.1750 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 1.0000 | 7,699 | 0.1218 | 0.2742 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.8182 | 4,831 | 0.2043 | 0.2574 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 1.0000 | 5,814 | 0.1686 | 0.2068 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.8600 | 3,436 | 0.2900 | 0.3271 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 1.0000 | 3,125 | 0.3116 | 0.3861 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.8893 | 2,138 | 0.4618 | 0.5789 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 10 | 1.0000 | 969 | 1.0040 | 1.2009 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 100 | 0.9021 | 842 | 1.1636 | 1.3594 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.9950 | 26,790 | 0.0374 | 0.0458 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.6201 | 9,452 | 0.0975 | 0.1702 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 1.0000 | 22,976 | 0.0434 | 0.0554 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.6511 | 5,659 | 0.1754 | 0.2693 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 1.0000 | 19,188 | 0.0521 | 0.0627 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.6857 | 3,327 | 0.2896 | 0.4820 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 1.0000 | 15,276 | 0.0655 | 0.0803 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.7274 | 2,946 | 0.3394 | 0.3780 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 1.0000 | 11,128 | 0.0897 | 0.1063 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.7776 | 2,430 | 0.4106 | 0.4643 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 1.0000 | 7,443 | 0.1329 | 0.1654 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8324 | 1,964 | 0.5077 | 0.5665 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 1.0000 | 4,728 | 0.2080 | 0.2456 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.8907 | 1,574 | 0.6338 | 0.6954 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 1.0000 | 2,718 | 0.3570 | 0.4313 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9416 | 1,183 | 0.8432 | 0.9245 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 10 | 1.0000 | 931 | 1.0508 | 1.2288 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9786 | 598 | 1.6483 | 1.9188 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.9950 | 68,114 | 0.0146 | 0.0164 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.6201 | 16,542 | 0.0632 | 0.0802 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 1.0000 | 57,851 | 0.0173 | 0.0210 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.6511 | 15,249 | 0.0671 | 0.0769 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 1.0000 | 56,960 | 0.0174 | 0.0231 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.6854 | 15,017 | 0.0663 | 0.0843 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 1.0000 | 44,940 | 0.0220 | 0.0266 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.7240 | 13,275 | 0.0751 | 0.0934 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 1.0000 | 32,882 | 0.0302 | 0.0372 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.7630 | 11,319 | 0.0869 | 0.1221 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 1.0000 | 24,470 | 0.0402 | 0.0579 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.7955 | 9,489 | 0.1033 | 0.1370 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 1.0000 | 15,686 | 0.0625 | 0.0893 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.8218 | 7,475 | 0.1319 | 0.1579 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 1.0000 | 9,655 | 0.1023 | 0.1324 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.8393 | 5,040 | 0.1926 | 0.3063 |
| PQ FP32 | nprobe=447, k_factor=4 | 10 | 1.0000 | 3,118 | 0.2972 | 0.5584 |
| PQ FP32 | nprobe=447, k_factor=4 | 100 | 0.8417 | 2,554 | 0.3880 | 0.4527 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.9950 | 33,562 | 0.0302 | 0.0381 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.6201 | 13,507 | 0.0684 | 0.1205 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 1.0000 | 31,347 | 0.0315 | 0.0524 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.6511 | 7,491 | 0.1322 | 0.2144 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 1.0000 | 27,715 | 0.0360 | 0.0480 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.6857 | 4,521 | 0.2242 | 0.2810 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 1.0000 | 23,754 | 0.0410 | 0.0728 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.7274 | 4,077 | 0.2424 | 0.3206 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 1.0000 | 21,067 | 0.0471 | 0.0582 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.7773 | 3,979 | 0.2480 | 0.3161 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 1.0000 | 15,810 | 0.0629 | 0.0755 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8304 | 3,808 | 0.2603 | 0.3060 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 1.0000 | 11,088 | 0.0891 | 0.1083 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.8831 | 3,305 | 0.3009 | 0.3451 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 1.0000 | 7,652 | 0.1300 | 0.1478 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9236 | 2,675 | 0.3696 | 0.4475 |
| PQ FP32 | nprobe=447, k_factor=16 | 10 | 1.0000 | 3,090 | 0.3195 | 0.3784 |
| PQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9460 | 1,596 | 0.6225 | 0.6984 |
| IVFFlat | nprobe=1 | 10 | 0.9950 | 56,714 | 0.0167 | 0.0395 |
| IVFFlat | nprobe=1 | 100 | 0.6201 | 44,196 | 0.0231 | 0.0318 |
| IVFFlat | nprobe=2 | 10 | 1.0000 | 42,828 | 0.0226 | 0.0443 |
| IVFFlat | nprobe=2 | 100 | 0.6511 | 32,463 | 0.0303 | 0.0495 |
| IVFFlat | nprobe=4 | 10 | 1.0000 | 28,439 | 0.0343 | 0.0535 |
| IVFFlat | nprobe=4 | 100 | 0.6857 | 22,201 | 0.0436 | 0.0673 |
| IVFFlat | nprobe=8 | 10 | 1.0000 | 16,169 | 0.0607 | 0.0871 |
| IVFFlat | nprobe=8 | 100 | 0.7274 | 14,225 | 0.0700 | 0.0958 |
| IVFFlat | nprobe=16 | 10 | 1.0000 | 8,914 | 0.1120 | 0.1409 |
| IVFFlat | nprobe=16 | 100 | 0.7778 | 8,163 | 0.1220 | 0.1580 |
| IVFFlat | nprobe=32 | 10 | 1.0000 | 4,634 | 0.2149 | 0.2635 |
| IVFFlat | nprobe=32 | 100 | 0.8332 | 4,091 | 0.2382 | 0.3488 |
| IVFFlat | nprobe=64 | 10 | 1.0000 | 2,240 | 0.4390 | 0.5889 |
| IVFFlat | nprobe=64 | 100 | 0.8941 | 2,040 | 0.4745 | 0.6581 |
| IVFFlat | nprobe=128 | 10 | 1.0000 | 1,070 | 0.9137 | 1.1858 |
| IVFFlat | nprobe=128 | 100 | 0.9509 | 1,012 | 0.9304 | 1.6901 |
| IVFFlat | nprobe=447 | 10 | 1.0000 | 317 | 3.1049 | 3.9454 |
| IVFFlat | nprobe=447 | 100 | 1.0000 | 334 | 2.9489 | 3.4807 |
| HNSWFlat | efSearch=16 | 10 | 0.9825 | 29,263 | 0.0314 | 0.0690 |
| HNSWFlat | efSearch=16 | 100 | 0.5887 | 21,349 | 0.0440 | 0.0778 |
| HNSWFlat | efSearch=64 | 10 | 0.9950 | 12,090 | 0.0813 | 0.1227 |
| HNSWFlat | efSearch=64 | 100 | 0.6694 | 10,019 | 0.0970 | 0.1512 |
| HNSWFlat | efSearch=256 | 10 | 0.9990 | 2,446 | 0.3969 | 0.6188 |
| HNSWFlat | efSearch=256 | 100 | 0.7949 | 2,349 | 0.4113 | 0.6184 |
| HNSWFlat | efSearch=1024 | 10 | 1.0000 | 609 | 1.6286 | 1.8353 |
| HNSWFlat | efSearch=1024 | 100 | 0.8614 | 601 | 1.6535 | 1.9247 |
| USearch FP16 | expansion_search=16 | 10 | 0.9800 | 1,015 | 0.5555 | 8.3625 |
| USearch FP16 | expansion_search=16 | 100 | 0.7305 | 266 | 2.3441 | 20.9778 |
| USearch FP16 | expansion_search=64 | 10 | 1.0000 | 767 | 0.9629 | 7.5781 |
| USearch FP16 | expansion_search=64 | 100 | 0.7305 | 787 | 1.2172 | 1.9508 |
| USearch FP16 | expansion_search=256 | 10 | 1.0000 | 377 | 2.5540 | 4.2591 |
| USearch FP16 | expansion_search=256 | 100 | 0.8176 | 362 | 2.7135 | 3.9639 |
| USearch FP16 | expansion_search=1024 | 10 | 1.0000 | 121 | 8.1147 | 10.1671 |
| USearch FP16 | expansion_search=1024 | 100 | 0.8959 | 117 | 8.4025 | 11.6333 |
| FlatIP | exhaustive | 10 | 1.0000 | 307 | 3.2588 | 4.0835 |
| FlatIP | exhaustive | 100 | 1.0000 | 290 | 3.4256 | 4.4051 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.8835 | 63,155 | 0.0156 | 0.0202 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.6200 | 32,271 | 0.0302 | 0.0417 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.8895 | 58,254 | 0.0169 | 0.0206 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.6481 | 25,803 | 0.0384 | 0.0596 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.8885 | 49,931 | 0.0195 | 0.0252 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.6626 | 23,766 | 0.0413 | 0.0678 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.8890 | 41,456 | 0.0238 | 0.0342 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.6733 | 21,956 | 0.0454 | 0.0557 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.8885 | 33,953 | 0.0296 | 0.0349 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.6873 | 19,079 | 0.0524 | 0.0647 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.8895 | 29,165 | 0.0344 | 0.0411 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.6934 | 17,411 | 0.0577 | 0.0665 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.8890 | 22,435 | 0.0444 | 0.0528 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.6976 | 14,348 | 0.0695 | 0.0799 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.8880 | 18,672 | 0.0531 | 0.0640 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.6982 | 12,899 | 0.0774 | 0.0917 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.8880 | 13,946 | 0.0702 | 0.0852 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.6931 | 10,352 | 0.0955 | 0.1140 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.8880 | 11,046 | 0.0887 | 0.1076 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.6885 | 8,271 | 0.1190 | 0.1557 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.8885 | 7,780 | 0.1260 | 0.1562 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.6812 | 6,099 | 0.1607 | 0.2057 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.8885 | 5,914 | 0.1659 | 0.2175 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.6760 | 5,168 | 0.1901 | 0.2270 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.8890 | 4,255 | 0.2286 | 0.2754 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.6692 | 3,529 | 0.2700 | 0.5089 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.8885 | 3,096 | 0.3137 | 0.4810 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.6644 | 2,342 | 0.4050 | 0.6322 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.8885 | 2,178 | 0.4455 | 0.5462 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.6590 | 2,051 | 0.4745 | 0.5626 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.8885 | 1,683 | 0.5778 | 0.6980 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.6531 | 1,553 | 0.6253 | 0.7617 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 10 | 0.8885 | 1,308 | 0.7360 | 1.0846 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 100 | 0.6501 | 1,298 | 0.7512 | 0.8938 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 10 | 0.8880 | 962 | 0.9997 | 1.4441 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 100 | 0.6474 | 909 | 1.0416 | 1.6683 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.9950 | 53,797 | 0.0183 | 0.0269 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.6201 | 15,293 | 0.0660 | 0.0870 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 1.0000 | 42,692 | 0.0231 | 0.0314 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.6511 | 12,080 | 0.0811 | 0.1126 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 1.0000 | 36,660 | 0.0266 | 0.0363 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.6701 | 10,847 | 0.0904 | 0.1289 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 1.0000 | 32,122 | 0.0297 | 0.0769 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.6856 | 10,631 | 0.0935 | 0.1126 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 1.0000 | 28,329 | 0.0351 | 0.0413 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.7101 | 9,616 | 0.1035 | 0.1319 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 1.0000 | 23,917 | 0.0421 | 0.0488 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.7267 | 8,647 | 0.1152 | 0.1417 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 1.0000 | 19,435 | 0.0514 | 0.0612 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.7517 | 7,531 | 0.1315 | 0.1658 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 1.0000 | 16,165 | 0.0614 | 0.0748 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.7738 | 6,721 | 0.1481 | 0.1809 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 1.0000 | 12,137 | 0.0818 | 0.1037 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.7985 | 5,744 | 0.1731 | 0.2020 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 1.0000 | 10,021 | 0.0987 | 0.1158 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.8186 | 5,068 | 0.1964 | 0.2286 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 1.0000 | 7,331 | 0.1336 | 0.1601 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.8431 | 4,121 | 0.2411 | 0.2751 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 1.0000 | 5,764 | 0.1699 | 0.2051 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.8575 | 3,530 | 0.2816 | 0.3208 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 1.0000 | 4,006 | 0.2433 | 0.3088 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.8775 | 2,755 | 0.3574 | 0.4210 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 1.0000 | 3,143 | 0.3109 | 0.3667 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.8869 | 2,207 | 0.4468 | 0.5248 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 1.0000 | 2,160 | 0.4526 | 0.5417 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.8962 | 1,528 | 0.6388 | 0.8830 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 1.0000 | 1,527 | 0.6365 | 0.9229 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.8973 | 1,337 | 0.7335 | 0.8559 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 10 | 1.0000 | 1,343 | 0.7243 | 0.8638 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 100 | 0.8977 | 1,121 | 0.8712 | 1.0148 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 10 | 1.0000 | 971 | 0.9979 | 1.1881 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 100 | 0.8973 | 853 | 1.1475 | 1.3414 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.9950 | 26,678 | 0.0370 | 0.0519 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.6201 | 10,114 | 0.0920 | 0.1543 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 1.0000 | 21,643 | 0.0452 | 0.0740 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.6511 | 6,300 | 0.1588 | 0.2340 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 1.0000 | 19,686 | 0.0505 | 0.0647 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.6701 | 4,910 | 0.2055 | 0.2566 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 1.0000 | 18,454 | 0.0538 | 0.0666 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.6857 | 3,953 | 0.2529 | 0.3075 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 1.0000 | 15,899 | 0.0625 | 0.0826 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.7105 | 3,605 | 0.2760 | 0.3193 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 1.0000 | 14,957 | 0.0669 | 0.0783 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.7273 | 3,305 | 0.3021 | 0.3595 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 1.0000 | 12,144 | 0.0817 | 0.1061 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.7536 | 2,837 | 0.3522 | 0.3989 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 1.0000 | 10,940 | 0.0907 | 0.1104 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.7776 | 2,723 | 0.3663 | 0.4194 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 1.0000 | 8,841 | 0.1121 | 0.1372 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.8069 | 2,210 | 0.4504 | 0.5072 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 1.0000 | 7,440 | 0.1335 | 0.1562 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.8322 | 2,085 | 0.4767 | 0.5639 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 1.0000 | 5,492 | 0.1772 | 0.2293 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.8691 | 1,769 | 0.5653 | 0.6209 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 1.0000 | 4,561 | 0.2157 | 0.2572 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.8917 | 1,568 | 0.6226 | 0.9552 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 1.0000 | 3,326 | 0.2950 | 0.3670 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.9240 | 1,398 | 0.7141 | 0.7841 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 1.0000 | 2,755 | 0.3563 | 0.4217 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9419 | 1,242 | 0.8020 | 0.8915 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 1.0000 | 1,978 | 0.4952 | 0.5864 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9634 | 1,013 | 0.9820 | 1.0863 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 1.0000 | 1,542 | 0.6355 | 0.7468 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9717 | 865 | 1.1443 | 1.2808 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 10 | 1.0000 | 1,258 | 0.7749 | 0.9176 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 100 | 0.9761 | 764 | 1.2979 | 1.4553 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 10 | 1.0000 | 934 | 1.0412 | 1.2372 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 100 | 0.9780 | 617 | 1.5980 | 1.7984 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.9950 | 13,125 | 0.0728 | 0.1075 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 1.0000 | 9,543 | 0.1056 | 0.1285 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 1.0000 | 8,666 | 0.1157 | 0.1399 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 1.0000 | 7,979 | 0.1248 | 0.1492 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 1.0000 | 7,027 | 0.1414 | 0.1698 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 1.0000 | 6,410 | 0.1549 | 0.1836 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 1.0000 | 5,661 | 0.1764 | 0.2016 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 1.0000 | 5,222 | 0.1908 | 0.2213 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 1.0000 | 4,517 | 0.2209 | 0.2523 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 1.0000 | 3,565 | 0.2571 | 0.5372 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 1.0000 | 3,319 | 0.2997 | 0.3389 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 1.0000 | 2,925 | 0.3393 | 0.3851 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 1.0000 | 2,329 | 0.4257 | 0.4809 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 1.0000 | 1,940 | 0.5084 | 0.5861 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 1.0000 | 1,483 | 0.6655 | 0.7740 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 1.0000 | 1,195 | 0.8248 | 0.9456 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=64 | 10 | 1.0000 | 984 | 0.9793 | 1.5988 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 10 | 1.0000 | 795 | 1.2336 | 1.4211 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=32 | 100 | 0.9920 | 461 | 2.1541 | 2.3821 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.4790 | 15,527 | 0.0640 | 0.0787 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.3045 | 13,641 | 0.0735 | 0.0859 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.7095 | 15,215 | 0.0657 | 0.0814 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.4656 | 13,372 | 0.0739 | 0.0907 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.8220 | 15,124 | 0.0644 | 0.1042 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.5471 | 12,507 | 0.0793 | 0.0954 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.8585 | 14,464 | 0.0686 | 0.0853 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.5877 | 12,187 | 0.0814 | 0.1036 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.8845 | 13,854 | 0.0715 | 0.0960 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.6277 | 11,684 | 0.0847 | 0.1117 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.8890 | 13,235 | 0.0751 | 0.0900 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.6518 | 11,067 | 0.0898 | 0.1045 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.8910 | 12,151 | 0.0816 | 0.0936 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.6817 | 9,962 | 0.0994 | 0.1212 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.8910 | 11,028 | 0.0893 | 0.1092 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.7009 | 9,165 | 0.1070 | 0.1419 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.8910 | 9,684 | 0.1014 | 0.1310 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.7236 | 8,223 | 0.1203 | 0.1476 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.8920 | 8,641 | 0.1136 | 0.1354 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.7363 | 7,282 | 0.1358 | 0.1646 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.8920 | 7,025 | 0.1396 | 0.1707 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.7412 | 6,072 | 0.1623 | 0.1912 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.8910 | 5,905 | 0.1661 | 0.2119 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.7391 | 5,181 | 0.1904 | 0.2219 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.8910 | 4,512 | 0.2162 | 0.2577 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.7303 | 4,020 | 0.2428 | 0.2956 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.8910 | 3,531 | 0.2754 | 0.3324 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.7202 | 3,225 | 0.3039 | 0.3598 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.8920 | 2,622 | 0.3723 | 0.4590 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.7065 | 2,445 | 0.3991 | 0.4937 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.8915 | 2,070 | 0.4671 | 0.5814 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.6969 | 1,951 | 0.4983 | 0.6192 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.8920 | 1,692 | 0.5732 | 0.7364 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.6909 | 1,609 | 0.6025 | 0.7463 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.8915 | 1,129 | 0.8580 | 1.0779 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.6765 | 1,082 | 0.8912 | 1.1230 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.8920 | 596 | 1.6078 | 2.0396 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.6599 | 585 | 1.6510 | 2.0598 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.8905 | 312 | 3.0756 | 3.9537 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.6525 | 303 | 3.1796 | 4.0994 |
| RaBitQ FP16, matched bytes | nprobe=4526, k_factor=1 | 10 | 0.8905 | 141 | 6.8433 | 8.9508 |
| RaBitQ FP16, matched bytes | nprobe=4526, k_factor=1 | 100 | 0.6503 | 130 | 7.4483 | 9.6481 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.4895 | 14,971 | 0.0662 | 0.0772 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.3045 | 12,440 | 0.0797 | 0.0981 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.7470 | 14,397 | 0.0685 | 0.0848 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.4656 | 11,375 | 0.0875 | 0.1098 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.8885 | 13,921 | 0.0713 | 0.0907 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.5472 | 10,816 | 0.0914 | 0.1189 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.9425 | 13,709 | 0.0726 | 0.0886 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.5877 | 10,155 | 0.0962 | 0.1252 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.9865 | 13,151 | 0.0754 | 0.0873 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.6280 | 9,293 | 0.1038 | 0.1360 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.9965 | 12,364 | 0.0800 | 0.0953 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.6532 | 8,435 | 0.1192 | 0.1448 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 1.0000 | 11,272 | 0.0878 | 0.1147 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.6868 | 7,457 | 0.1340 | 0.1596 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 1.0000 | 10,509 | 0.0941 | 0.1148 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.7131 | 6,885 | 0.1443 | 0.1716 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 1.0000 | 8,983 | 0.1102 | 0.1373 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.7491 | 5,718 | 0.1719 | 0.2429 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 1.0000 | 8,093 | 0.1214 | 0.1469 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.7790 | 5,463 | 0.1816 | 0.2128 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 1.0000 | 6,391 | 0.1510 | 0.2679 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.8152 | 3,924 | 0.2275 | 0.7694 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 1.0000 | 5,429 | 0.1795 | 0.2476 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.8415 | 3,848 | 0.2550 | 0.3501 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 1.0000 | 4,096 | 0.2315 | 0.4012 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.8737 | 3,212 | 0.3063 | 0.3665 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 1.0000 | 3,489 | 0.2798 | 0.3386 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.8937 | 2,690 | 0.3646 | 0.4304 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 1.0000 | 2,588 | 0.3734 | 0.4678 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.9121 | 2,085 | 0.4689 | 0.5581 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 1.0000 | 2,032 | 0.4795 | 0.5966 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.9195 | 1,707 | 0.5685 | 0.6861 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 1.0000 | 1,706 | 0.5676 | 0.7016 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.9256 | 1,388 | 0.7034 | 0.9537 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 1.0000 | 1,088 | 0.8800 | 1.1194 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.9240 | 955 | 1.0202 | 1.2914 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 1.0000 | 590 | 1.6208 | 2.2774 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.9125 | 548 | 1.7634 | 2.2606 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 1.0000 | 314 | 3.0578 | 3.9303 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.9046 | 300 | 3.2286 | 4.0686 |
| RaBitQ FP16, matched bytes | nprobe=4526, k_factor=4 | 10 | 1.0000 | 144 | 6.7376 | 8.6259 |
| RaBitQ FP16, matched bytes | nprobe=4526, k_factor=4 | 100 | 0.9019 | 142 | 6.7969 | 8.8983 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.4895 | 13,648 | 0.0734 | 0.0905 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.3045 | 10,792 | 0.0917 | 0.1193 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.7470 | 12,267 | 0.0811 | 0.0993 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.4656 | 10,018 | 0.0994 | 0.1287 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.8885 | 11,863 | 0.0839 | 0.1018 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.5472 | 9,391 | 0.1045 | 0.1420 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.9425 | 11,525 | 0.0864 | 0.1080 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.5877 | 8,932 | 0.1087 | 0.1571 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.9865 | 11,084 | 0.0897 | 0.1013 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.6280 | 8,180 | 0.1166 | 0.1796 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.9965 | 10,511 | 0.0946 | 0.1168 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.6532 | 7,346 | 0.1349 | 0.1832 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 1.0000 | 9,681 | 0.1027 | 0.1206 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.6868 | 6,000 | 0.1633 | 0.2283 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 1.0000 | 8,724 | 0.1138 | 0.1367 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.7131 | 5,061 | 0.1932 | 0.2662 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 1.0000 | 7,727 | 0.1285 | 0.1456 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.7493 | 3,967 | 0.2513 | 0.3133 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 1.0000 | 6,937 | 0.1428 | 0.1653 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.7794 | 3,267 | 0.3082 | 0.3676 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 1.0000 | 5,820 | 0.1698 | 0.1981 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.8166 | 2,686 | 0.3710 | 0.4189 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 1.0000 | 4,980 | 0.1973 | 0.2413 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.8443 | 2,379 | 0.4186 | 0.4724 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 1.0000 | 3,921 | 0.2495 | 0.2944 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.8815 | 1,989 | 0.5006 | 0.5671 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 1.0000 | 3,171 | 0.3079 | 0.3739 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.9073 | 1,655 | 0.5995 | 0.6753 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 1.0000 | 2,373 | 0.4095 | 0.5025 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.9378 | 1,356 | 0.7303 | 0.8354 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 1.0000 | 1,886 | 0.5150 | 0.6342 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.9555 | 1,154 | 0.8542 | 0.9825 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 1.0000 | 1,584 | 0.6111 | 0.7624 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.9679 | 979 | 1.0105 | 1.1584 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 1.0000 | 1,021 | 0.9527 | 1.1692 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9811 | 710 | 1.3587 | 1.9186 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 1.0000 | 576 | 1.6777 | 2.1256 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9853 | 457 | 2.0917 | 2.8789 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 1.0000 | 293 | 3.3328 | 4.2230 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9822 | 261 | 3.7768 | 4.7330 |
| RaBitQ FP16, matched bytes | nprobe=4526, k_factor=16 | 10 | 1.0000 | 142 | 6.7871 | 9.8652 |
| RaBitQ FP16, matched bytes | nprobe=4526, k_factor=16 | 100 | 0.9798 | 132 | 7.3852 | 9.5952 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.4895 | 11,904 | 0.0831 | 0.1138 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.7470 | 10,768 | 0.0912 | 0.1250 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.8885 | 10,259 | 0.0953 | 0.1311 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.9425 | 10,212 | 0.0957 | 0.1319 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.9865 | 9,377 | 0.1029 | 0.1385 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.9965 | 8,430 | 0.1179 | 0.1514 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 1.0000 | 6,972 | 0.1426 | 0.1716 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 1.0000 | 5,736 | 0.1751 | 0.2089 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 1.0000 | 4,879 | 0.2017 | 0.2636 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 1.0000 | 4,631 | 0.2132 | 0.2910 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 1.0000 | 3,798 | 0.2611 | 0.3149 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 1.0000 | 3,121 | 0.3025 | 0.5234 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 1.0000 | 2,737 | 0.3620 | 0.4403 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 1.0000 | 2,361 | 0.4179 | 0.4843 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 1.0000 | 1,937 | 0.5038 | 0.6040 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 1.0000 | 1,598 | 0.6092 | 0.7145 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 1.0000 | 1,387 | 0.7025 | 0.8373 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 1.0000 | 911 | 1.0727 | 1.3617 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 1.0000 | 524 | 1.8285 | 2.9613 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 1.0000 | 305 | 3.1415 | 3.9708 |
| RaBitQ FP16, matched bytes | nprobe=4526, k_factor=64 | 10 | 1.0000 | 148 | 6.4959 | 8.3575 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=32 | 100 | 0.9940 | 381 | 2.5739 | 3.4849 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=32 | 100 | 0.9945 | 237 | 4.0884 | 5.6512 |
| RaBitQ FP16, matched bytes | nprobe=4526, k_factor=32 | 100 | 0.9930 | 118 | 8.3266 | 11.3453 |

## Per-topic 10×

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 0.9990 | 1,716 | 0.6095 | 0.9648 |
| Hinny | auto | 100 | 0.9976 | 1,142 | 0.9241 | 1.5561 |
| Hinny | nprobe=1 | 10 | 0.3120 | 13,021 | 0.0920 | 0.1181 |
| Hinny | nprobe=1 | 100 | 0.3168 | 6,809 | 0.1515 | 0.2586 |
| Hinny | nprobe=2 | 10 | 0.3830 | 10,645 | 0.1083 | 0.1548 |
| Hinny | nprobe=2 | 100 | 0.3821 | 5,667 | 0.1891 | 0.2876 |
| Hinny | nprobe=3 | 10 | 0.4060 | 8,721 | 0.1264 | 0.2073 |
| Hinny | nprobe=3 | 100 | 0.4049 | 4,913 | 0.2188 | 0.3357 |
| Hinny | nprobe=4 | 10 | 0.4245 | 8,678 | 0.1290 | 0.1922 |
| Hinny | nprobe=4 | 100 | 0.4198 | 4,636 | 0.2339 | 0.3621 |
| Hinny | nprobe=6 | 10 | 0.4740 | 7,546 | 0.1492 | 0.2253 |
| Hinny | nprobe=6 | 100 | 0.4621 | 3,891 | 0.2831 | 0.4085 |
| Hinny | nprobe=8 | 10 | 0.5050 | 6,299 | 0.1752 | 0.2767 |
| Hinny | nprobe=8 | 100 | 0.4904 | 3,740 | 0.2918 | 0.4602 |
| Hinny | nprobe=12 | 10 | 0.5650 | 5,615 | 0.1973 | 0.3154 |
| Hinny | nprobe=12 | 100 | 0.5412 | 3,139 | 0.3635 | 0.5486 |
| Hinny | nprobe=16 | 10 | 0.5935 | 4,893 | 0.2304 | 0.3753 |
| Hinny | nprobe=16 | 100 | 0.5726 | 2,825 | 0.4033 | 0.6084 |
| Hinny | nprobe=24 | 10 | 0.6805 | 4,282 | 0.2607 | 0.4378 |
| Hinny | nprobe=24 | 100 | 0.6528 | 2,442 | 0.4730 | 0.6932 |
| Hinny | nprobe=32 | 10 | 0.7420 | 3,674 | 0.2984 | 0.4767 |
| Hinny | nprobe=32 | 100 | 0.7007 | 2,172 | 0.5303 | 0.7920 |
| Hinny | nprobe=48 | 10 | 0.8200 | 3,129 | 0.3446 | 0.5621 |
| Hinny | nprobe=48 | 100 | 0.7710 | 1,830 | 0.6113 | 0.9433 |
| Hinny | nprobe=64 | 10 | 0.8825 | 2,781 | 0.3812 | 0.6339 |
| Hinny | nprobe=64 | 100 | 0.8312 | 1,669 | 0.6640 | 1.0522 |
| Hinny | nprobe=96 | 10 | 0.9710 | 2,472 | 0.4199 | 0.6967 |
| Hinny | nprobe=96 | 100 | 0.9394 | 1,505 | 0.7239 | 1.1892 |
| Hinny | nprobe=128 | 10 | 0.9915 | 2,168 | 0.4841 | 0.7775 |
| Hinny | nprobe=128 | 100 | 0.9780 | 1,360 | 0.7991 | 1.2944 |
| Hinny | nprobe=192 | 10 | 0.9990 | 1,861 | 0.5634 | 0.9313 |
| Hinny | nprobe=192 | 100 | 0.9976 | 1,156 | 0.9235 | 1.5327 |
| Hinny | nprobe=256 | 10 | 0.9990 | 1,608 | 0.6524 | 1.0146 |
| Hinny | nprobe=256 | 100 | 0.9994 | 1,033 | 1.0226 | 1.6539 |
| Hinny | nprobe=320 | 10 | 0.9990 | 1,499 | 0.7225 | 1.0735 |
| Hinny | nprobe=320 | 100 | 0.9994 | 1,005 | 1.0670 | 1.6863 |
| Hinny | nprobe=632 | 10 | 0.9990 | 1,240 | 0.8768 | 1.3758 |
| Hinny | nprobe=632 | 100 | 0.9994 | 833 | 1.3051 | 2.1079 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.4520 | 49,540 | 0.0177 | 0.0915 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.5827 | 12,726 | 0.0702 | 0.2664 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 0.5115 | 41,845 | 0.0217 | 0.1112 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.6373 | 10,291 | 0.0832 | 0.3451 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 0.5595 | 34,195 | 0.0272 | 0.1123 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.6881 | 8,952 | 0.0943 | 0.3090 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 0.6080 | 22,081 | 0.0400 | 0.1712 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.7405 | 7,703 | 0.1166 | 0.3548 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 0.6335 | 14,359 | 0.0608 | 0.2205 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.7987 | 5,645 | 0.1539 | 0.5279 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 0.6315 | 8,639 | 0.1037 | 0.2457 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.8270 | 4,167 | 0.2149 | 0.5461 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 0.6435 | 4,947 | 0.1806 | 0.5499 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.8445 | 2,810 | 0.3157 | 0.8303 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 0.6360 | 2,579 | 0.3401 | 0.9596 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.8389 | 1,828 | 0.4921 | 1.0624 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 10 | 0.6350 | 820 | 1.1125 | 1.9687 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 100 | 0.8309 | 727 | 1.2721 | 2.2396 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.5340 | 22,268 | 0.0363 | 0.1942 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.5828 | 6,602 | 0.1239 | 0.7639 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 0.6060 | 20,343 | 0.0427 | 0.1799 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.6381 | 5,464 | 0.1669 | 0.5058 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 0.6730 | 18,244 | 0.0508 | 0.1753 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.6921 | 3,665 | 0.2527 | 0.6758 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 0.7445 | 13,496 | 0.0664 | 0.2170 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.7556 | 2,897 | 0.3104 | 0.7421 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 0.8130 | 9,869 | 0.0901 | 0.2775 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.8369 | 2,330 | 0.3837 | 0.9603 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 0.8350 | 6,681 | 0.1354 | 0.3749 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.8899 | 1,813 | 0.4979 | 1.0328 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 0.8575 | 4,065 | 0.2206 | 0.5690 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.9317 | 1,423 | 0.6386 | 1.3175 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 0.8535 | 2,366 | 0.3787 | 0.8205 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9449 | 1,064 | 0.8565 | 1.6118 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 10 | 0.8505 | 817 | 1.1096 | 1.8396 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 100 | 0.9449 | 534 | 1.7563 | 2.9993 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.4520 | 43,535 | 0.0187 | 0.0817 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.5827 | 12,203 | 0.0787 | 0.2073 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 0.5115 | 33,876 | 0.0234 | 0.1177 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.6374 | 9,841 | 0.0895 | 0.2999 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 0.5595 | 32,349 | 0.0281 | 0.1135 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.6881 | 8,523 | 0.1052 | 0.3268 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 0.6080 | 21,151 | 0.0413 | 0.1657 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.7406 | 6,580 | 0.1312 | 0.4645 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 0.6335 | 14,456 | 0.0623 | 0.1781 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.7987 | 5,591 | 0.1610 | 0.4529 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 0.6315 | 8,688 | 0.1027 | 0.3235 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.8270 | 3,977 | 0.2236 | 0.5891 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 0.6435 | 4,887 | 0.1812 | 0.4711 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.8446 | 2,815 | 0.3181 | 0.8536 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 0.6360 | 2,728 | 0.3313 | 0.7304 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.8390 | 1,894 | 0.4807 | 1.0156 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 10 | 0.6350 | 840 | 1.0800 | 2.0926 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 100 | 0.8309 | 727 | 1.2506 | 2.4173 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.5345 | 19,331 | 0.0485 | 0.1296 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.5828 | 7,299 | 0.1240 | 0.4303 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 0.6065 | 17,079 | 0.0481 | 0.1882 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.6382 | 4,759 | 0.1939 | 0.4823 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 0.6735 | 17,101 | 0.0536 | 0.1820 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.6922 | 3,070 | 0.3034 | 0.6933 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 0.7450 | 13,284 | 0.0691 | 0.2259 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.7556 | 2,566 | 0.3558 | 0.7494 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 0.8135 | 9,340 | 0.0957 | 0.2977 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.8370 | 2,091 | 0.4310 | 1.0018 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 0.8355 | 6,346 | 0.1408 | 0.4414 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8899 | 1,717 | 0.5260 | 1.1927 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 0.8580 | 4,051 | 0.2179 | 0.7047 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9317 | 1,370 | 0.6693 | 1.2311 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 0.8540 | 2,431 | 0.3734 | 0.9325 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9449 | 1,048 | 0.8884 | 1.6566 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 10 | 0.8510 | 816 | 1.1223 | 1.9142 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9450 | 536 | 1.7773 | 2.7279 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.3545 | 49,668 | 0.0163 | 0.1014 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.5827 | 14,251 | 0.0679 | 0.1970 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.4015 | 46,665 | 0.0183 | 0.0993 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.6374 | 12,959 | 0.0707 | 0.2243 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.4290 | 42,202 | 0.0201 | 0.0865 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.6825 | 12,457 | 0.0729 | 0.2437 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.4490 | 38,381 | 0.0232 | 0.1424 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.7271 | 11,571 | 0.0786 | 0.2624 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.4670 | 31,675 | 0.0286 | 0.0890 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.7618 | 10,386 | 0.0887 | 0.2577 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.4635 | 20,782 | 0.0434 | 0.1482 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.7704 | 8,663 | 0.1073 | 0.2564 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.4630 | 13,650 | 0.0638 | 0.2231 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.7747 | 6,449 | 0.1377 | 0.3843 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.4625 | 7,989 | 0.1064 | 0.3958 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.7673 | 4,785 | 0.1853 | 0.5289 |
| PQ FP32 | nprobe=447, k_factor=4 | 10 | 0.4600 | 3,045 | 0.2892 | 0.7658 |
| PQ FP32 | nprobe=447, k_factor=4 | 100 | 0.7593 | 2,241 | 0.3877 | 1.1729 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.5315 | 28,945 | 0.0312 | 0.1085 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.5828 | 10,518 | 0.0900 | 0.2581 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 0.5970 | 27,799 | 0.0334 | 0.1205 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.6382 | 6,200 | 0.1535 | 0.4132 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 0.6525 | 24,721 | 0.0365 | 0.1611 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.6922 | 3,907 | 0.2393 | 0.6311 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 0.7080 | 22,454 | 0.0407 | 0.1441 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.7550 | 3,690 | 0.2490 | 0.5441 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 0.7465 | 17,916 | 0.0493 | 0.1751 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.8318 | 3,609 | 0.2562 | 0.6357 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 0.7485 | 14,240 | 0.0639 | 0.1987 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8735 | 3,262 | 0.2809 | 0.5617 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 0.7555 | 10,089 | 0.0885 | 0.2046 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9011 | 2,703 | 0.3211 | 0.9489 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 0.7580 | 6,732 | 0.1357 | 0.3736 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9018 | 2,331 | 0.3900 | 0.8334 |
| PQ FP32 | nprobe=447, k_factor=16 | 10 | 0.7525 | 2,857 | 0.3197 | 0.7375 |
| PQ FP32 | nprobe=447, k_factor=16 | 100 | 0.8944 | 1,425 | 0.6363 | 1.2437 |
| IVFFlat | nprobe=1 | 10 | 0.5350 | 55,395 | 0.0164 | 0.0619 |
| IVFFlat | nprobe=1 | 100 | 0.5828 | 39,884 | 0.0235 | 0.0933 |
| IVFFlat | nprobe=2 | 10 | 0.6090 | 38,456 | 0.0230 | 0.0749 |
| IVFFlat | nprobe=2 | 100 | 0.6382 | 28,317 | 0.0312 | 0.1150 |
| IVFFlat | nprobe=4 | 10 | 0.6815 | 23,864 | 0.0372 | 0.1131 |
| IVFFlat | nprobe=4 | 100 | 0.6922 | 20,120 | 0.0454 | 0.1503 |
| IVFFlat | nprobe=8 | 10 | 0.7640 | 14,018 | 0.0634 | 0.1927 |
| IVFFlat | nprobe=8 | 100 | 0.7557 | 13,087 | 0.0705 | 0.2121 |
| IVFFlat | nprobe=16 | 10 | 0.8595 | 7,794 | 0.1163 | 0.3579 |
| IVFFlat | nprobe=16 | 100 | 0.8393 | 7,060 | 0.1250 | 0.3932 |
| IVFFlat | nprobe=32 | 10 | 0.9110 | 4,051 | 0.2258 | 0.5542 |
| IVFFlat | nprobe=32 | 100 | 0.9000 | 3,424 | 0.2746 | 0.5798 |
| IVFFlat | nprobe=64 | 10 | 0.9650 | 1,902 | 0.4942 | 0.9158 |
| IVFFlat | nprobe=64 | 100 | 0.9570 | 1,946 | 0.4633 | 1.0397 |
| IVFFlat | nprobe=128 | 10 | 0.9910 | 962 | 0.9361 | 2.0588 |
| IVFFlat | nprobe=128 | 100 | 0.9859 | 966 | 0.9413 | 1.7736 |
| IVFFlat | nprobe=447 | 10 | 1.0000 | 288 | 3.4279 | 4.3980 |
| IVFFlat | nprobe=447 | 100 | 1.0000 | 301 | 3.2917 | 4.3525 |
| HNSWFlat | efSearch=16 | 10 | 0.5445 | 22,128 | 0.0369 | 0.1890 |
| HNSWFlat | efSearch=16 | 100 | 0.4674 | 16,732 | 0.0459 | 0.2674 |
| HNSWFlat | efSearch=64 | 10 | 0.7685 | 9,337 | 0.0943 | 0.3921 |
| HNSWFlat | efSearch=64 | 100 | 0.7003 | 7,638 | 0.1134 | 0.4356 |
| HNSWFlat | efSearch=256 | 10 | 0.8850 | 2,546 | 0.3431 | 1.1103 |
| HNSWFlat | efSearch=256 | 100 | 0.8258 | 2,595 | 0.3478 | 1.0489 |
| HNSWFlat | efSearch=1024 | 10 | 0.9445 | 537 | 1.7950 | 2.7766 |
| HNSWFlat | efSearch=1024 | 100 | 0.9131 | 474 | 2.0338 | 3.4271 |
| USearch FP16 | expansion_search=16 | 10 | 0.5655 | 3,399 | 0.2676 | 0.7087 |
| USearch FP16 | expansion_search=16 | 100 | 0.7365 | 1,484 | 0.6149 | 1.6204 |
| USearch FP16 | expansion_search=64 | 10 | 0.7330 | 2,084 | 0.4538 | 1.0747 |
| USearch FP16 | expansion_search=64 | 100 | 0.7365 | 1,419 | 0.6179 | 2.1000 |
| USearch FP16 | expansion_search=256 | 10 | 0.8780 | 574 | 1.6125 | 3.8995 |
| USearch FP16 | expansion_search=256 | 100 | 0.8275 | 654 | 1.4017 | 3.1562 |
| USearch FP16 | expansion_search=1024 | 10 | 0.9460 | 148 | 6.6265 | 9.2081 |
| USearch FP16 | expansion_search=1024 | 100 | 0.9197 | 155 | 6.3967 | 8.3414 |
| FlatIP | exhaustive | 10 | 1.0000 | 327 | 2.9934 | 3.8572 |
| FlatIP | exhaustive | 100 | 1.0000 | 318 | 3.1040 | 3.9681 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.2340 | 21,616 | 0.0227 | 0.2714 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.4532 | 9,017 | 0.0489 | 0.2901 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.2625 | 35,245 | 0.0278 | 0.0591 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.4907 | 17,826 | 0.0560 | 0.0649 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.2785 | 34,714 | 0.0306 | 0.0355 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.5071 | 16,072 | 0.0610 | 0.0753 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.2875 | 27,543 | 0.0362 | 0.0426 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.5181 | 11,640 | 0.0653 | 0.1077 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.2925 | 19,950 | 0.0433 | 0.0541 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.5281 | 2,730 | 0.0756 | 6.1574 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.2990 | 7,666 | 0.0504 | 2.9291 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.5331 | 11,765 | 0.0828 | 0.1148 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.3085 | 16,687 | 0.0614 | 0.1020 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.5430 | 10,350 | 0.0982 | 0.1470 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.3140 | 15,205 | 0.0574 | 0.1373 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.5464 | 10,272 | 0.0894 | 0.1669 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.3085 | 12,068 | 0.0789 | 0.1236 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.5437 | 9,450 | 0.1053 | 0.1226 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.3135 | 9,853 | 0.0975 | 0.1531 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.5445 | 8,264 | 0.1208 | 0.1410 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.3130 | 7,956 | 0.1246 | 0.1466 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.5411 | 6,359 | 0.1527 | 0.2556 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.3120 | 4,909 | 0.2148 | 0.2835 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.5375 | 4,210 | 0.2148 | 0.4277 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.3140 | 3,704 | 0.2597 | 0.3817 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.5305 | 3,742 | 0.2658 | 0.3022 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.3115 | 3,237 | 0.3079 | 0.3462 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.5262 | 2,915 | 0.3417 | 0.3809 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.3095 | 2,207 | 0.4495 | 0.5525 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.5210 | 2,117 | 0.4689 | 0.5145 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.3105 | 1,739 | 0.5697 | 0.6303 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.5199 | 1,637 | 0.6061 | 0.6671 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 10 | 0.3105 | 1,366 | 0.7134 | 1.0472 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 100 | 0.5192 | 1,338 | 0.7428 | 0.8056 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 10 | 0.3110 | 1,023 | 0.9686 | 1.0572 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 100 | 0.5190 | 981 | 1.0130 | 1.1078 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.4455 | 56,700 | 0.0177 | 0.0204 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.5827 | 17,240 | 0.0608 | 0.0742 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 0.4975 | 47,530 | 0.0210 | 0.0255 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.6375 | 13,908 | 0.0726 | 0.0887 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 0.5260 | 41,423 | 0.0239 | 0.0290 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.6676 | 12,685 | 0.0790 | 0.1010 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 0.5490 | 37,255 | 0.0267 | 0.0323 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.6873 | 11,932 | 0.0840 | 0.1050 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 0.5735 | 31,265 | 0.0319 | 0.0393 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.7161 | 10,319 | 0.0963 | 0.1195 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 0.5900 | 26,669 | 0.0375 | 0.0443 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.7389 | 9,391 | 0.1061 | 0.1311 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 0.6100 | 21,227 | 0.0471 | 0.0540 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.7769 | 8,276 | 0.1206 | 0.1471 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 0.6190 | 17,453 | 0.0570 | 0.0659 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.7985 | 7,405 | 0.1348 | 0.1644 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 0.6195 | 13,126 | 0.0759 | 0.0877 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.8137 | 6,195 | 0.1605 | 0.2013 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 0.6280 | 10,559 | 0.0944 | 0.1080 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.8282 | 5,313 | 0.1888 | 0.2225 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 0.6335 | 7,624 | 0.1304 | 0.1497 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.8360 | 4,320 | 0.2305 | 0.2750 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 0.6280 | 6,011 | 0.1653 | 0.1879 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.8384 | 3,670 | 0.2716 | 0.3062 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 0.6310 | 4,188 | 0.2378 | 0.2650 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.8343 | 2,789 | 0.3578 | 0.4027 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 0.6290 | 3,199 | 0.3104 | 0.3431 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.8320 | 2,324 | 0.4290 | 0.4781 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 0.6210 | 2,232 | 0.4452 | 0.4903 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.8273 | 1,735 | 0.5768 | 0.6322 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 0.6195 | 1,695 | 0.5862 | 0.6525 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.8246 | 1,347 | 0.7378 | 0.8293 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 10 | 0.6190 | 1,257 | 0.7554 | 1.2754 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 100 | 0.8224 | 1,086 | 0.8919 | 1.2098 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 10 | 0.6165 | 926 | 1.0320 | 1.4074 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 100 | 0.8216 | 817 | 1.1983 | 1.5351 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.5340 | 24,802 | 0.0386 | 0.0928 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.5828 | 9,725 | 0.0973 | 0.1843 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 0.6030 | 22,817 | 0.0429 | 0.0638 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.6381 | 6,477 | 0.1530 | 0.2340 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 0.6430 | 22,639 | 0.0440 | 0.0592 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.6698 | 4,990 | 0.2025 | 0.2539 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 0.6715 | 20,361 | 0.0493 | 0.0638 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.6921 | 4,060 | 0.2477 | 0.3096 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 0.7115 | 15,753 | 0.0636 | 0.0827 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.7265 | 3,493 | 0.2801 | 0.3615 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 0.7405 | 14,554 | 0.0679 | 0.1195 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.7555 | 3,308 | 0.2964 | 0.4108 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 0.7855 | 12,558 | 0.0791 | 0.1051 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.8054 | 2,866 | 0.3405 | 0.5454 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 0.8085 | 11,229 | 0.0883 | 0.1274 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.8374 | 2,514 | 0.3883 | 0.5389 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 0.8140 | 8,883 | 0.1116 | 0.1591 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.8649 | 2,386 | 0.4184 | 0.4804 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 0.8315 | 7,634 | 0.1306 | 0.1518 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.8908 | 2,027 | 0.4873 | 0.6120 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 0.8495 | 5,818 | 0.1717 | 0.1961 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.9172 | 1,884 | 0.5292 | 0.5942 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 0.8550 | 4,670 | 0.2136 | 0.2533 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.9315 | 1,624 | 0.5966 | 0.8960 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 0.8600 | 3,574 | 0.2784 | 0.3102 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.9405 | 1,452 | 0.6885 | 0.7586 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 0.8555 | 2,869 | 0.3480 | 0.3818 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9435 | 1,253 | 0.7984 | 0.8666 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 0.8500 | 2,043 | 0.4885 | 0.5396 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9437 | 1,051 | 0.9522 | 1.0325 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 0.8465 | 1,581 | 0.6271 | 0.7030 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9428 | 878 | 1.1277 | 1.2927 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 10 | 0.8465 | 1,287 | 0.7722 | 0.8476 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 100 | 0.9420 | 755 | 1.3095 | 1.4257 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 10 | 0.8465 | 943 | 1.0524 | 1.1617 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 100 | 0.9411 | 618 | 1.6112 | 1.7409 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.5345 | 12,682 | 0.0793 | 0.1262 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 0.6085 | 10,087 | 0.1009 | 0.1227 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 0.6505 | 9,103 | 0.1097 | 0.1338 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 0.6810 | 7,892 | 0.1237 | 0.1974 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 0.7250 | 7,014 | 0.1399 | 0.2158 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 0.7615 | 6,117 | 0.1588 | 0.2777 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 0.8175 | 5,555 | 0.1781 | 0.2386 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 0.8535 | 5,258 | 0.1898 | 0.2333 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 0.8740 | 4,590 | 0.2179 | 0.2582 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 0.9005 | 4,041 | 0.2471 | 0.2905 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 0.9305 | 3,379 | 0.2951 | 0.3430 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 0.9385 | 2,925 | 0.3407 | 0.3878 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 0.9485 | 2,303 | 0.4291 | 0.5640 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 0.9500 | 1,995 | 0.5004 | 0.5613 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 0.9525 | 1,469 | 0.6748 | 0.8045 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 0.9510 | 1,229 | 0.8086 | 0.9272 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=64 | 10 | 0.9500 | 1,019 | 0.9677 | 1.2762 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 10 | 0.9490 | 795 | 1.2492 | 1.4619 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=128 | 10 | 0.9815 | 1,121 | 0.8822 | 1.0687 |
| RaBitQ FP16, rotated | nprobe=384, k_factor=128 | 10 | 0.9810 | 753 | 1.3211 | 1.4469 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=128 | 10 | 0.9805 | 637 | 1.5175 | 2.3115 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=256 | 10 | 0.9905 | 770 | 1.2913 | 1.4867 |
| RaBitQ FP16, rotated | nprobe=384, k_factor=256 | 10 | 0.9915 | 540 | 1.8400 | 2.0455 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=256 | 10 | 0.9910 | 486 | 1.9981 | 2.7366 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=32 | 100 | 0.9736 | 674 | 1.4819 | 1.6069 |
| RaBitQ FP16, rotated | nprobe=384, k_factor=32 | 100 | 0.9732 | 481 | 2.0577 | 2.5732 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=32 | 100 | 0.9732 | 455 | 2.1833 | 2.4753 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 100 | 0.9889 | 419 | 2.3450 | 3.0520 |
| RaBitQ FP16, rotated | nprobe=384, k_factor=64 | 100 | 0.9904 | 302 | 3.1649 | 4.7232 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 100 | 0.9903 | 310 | 3.2129 | 3.3989 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.1650 | 14,426 | 0.0678 | 0.0878 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.2535 | 13,039 | 0.0764 | 0.1003 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.2090 | 14,450 | 0.0688 | 0.0847 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.3740 | 12,115 | 0.0824 | 0.1005 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.2205 | 14,101 | 0.0707 | 0.0860 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.4170 | 12,029 | 0.0828 | 0.0983 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.2295 | 14,002 | 0.0714 | 0.0858 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.4375 | 11,665 | 0.0850 | 0.1006 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.2335 | 13,296 | 0.0749 | 0.0851 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.4572 | 11,068 | 0.0895 | 0.1159 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.2445 | 12,589 | 0.0787 | 0.1026 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.4689 | 10,676 | 0.0929 | 0.1090 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.2635 | 11,779 | 0.0845 | 0.0975 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.4860 | 9,729 | 0.1021 | 0.1219 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.2760 | 10,557 | 0.0940 | 0.1065 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.5008 | 8,990 | 0.1105 | 0.1292 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.2835 | 9,303 | 0.1065 | 0.1289 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.5181 | 7,845 | 0.1270 | 0.1468 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.2970 | 8,406 | 0.1180 | 0.1344 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.5296 | 7,175 | 0.1386 | 0.1611 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.3055 | 6,355 | 0.1536 | 0.2292 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.5382 | 5,451 | 0.1776 | 0.3449 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.3050 | 5,299 | 0.1806 | 0.2783 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.5439 | 5,181 | 0.1921 | 0.2246 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.3105 | 4,483 | 0.2215 | 0.2511 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.5508 | 4,065 | 0.2449 | 0.2727 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.3100 | 3,423 | 0.2897 | 0.3357 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.5529 | 3,200 | 0.3111 | 0.3501 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.3130 | 2,650 | 0.3746 | 0.4214 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.5530 | 2,390 | 0.4156 | 0.4687 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.3140 | 2,054 | 0.4839 | 0.5372 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.5531 | 1,973 | 0.5038 | 0.5645 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.3145 | 1,684 | 0.5884 | 0.6859 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.5518 | 1,646 | 0.6028 | 0.6739 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.3165 | 1,127 | 0.8752 | 1.0704 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.5439 | 1,076 | 0.9244 | 1.0387 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.3120 | 599 | 1.6638 | 1.8693 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.5317 | 590 | 1.6819 | 1.8829 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.3080 | 306 | 3.2289 | 3.8884 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.5224 | 305 | 3.2496 | 3.6771 |
| RaBitQ FP16, matched bytes | nprobe=4835, k_factor=1 | 10 | 0.3070 | 133 | 7.4771 | 9.5712 |
| RaBitQ FP16, matched bytes | nprobe=4835, k_factor=1 | 100 | 0.5206 | 132 | 7.5170 | 8.5617 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.2465 | 14,011 | 0.0698 | 0.0916 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.2697 | 12,114 | 0.0806 | 0.1173 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.3640 | 13,577 | 0.0727 | 0.1026 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.4178 | 10,898 | 0.0902 | 0.1509 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.4080 | 13,458 | 0.0738 | 0.0964 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.4929 | 10,361 | 0.0954 | 0.1258 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.4310 | 12,982 | 0.0765 | 0.0916 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.5368 | 9,893 | 0.0990 | 0.1357 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.4535 | 12,457 | 0.0798 | 0.0972 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.5793 | 8,667 | 0.1106 | 0.1841 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.4730 | 11,710 | 0.0845 | 0.1014 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.6024 | 8,112 | 0.1228 | 0.1656 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 0.5015 | 10,795 | 0.0924 | 0.1044 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.6282 | 7,073 | 0.1410 | 0.1704 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 0.5290 | 10,017 | 0.0992 | 0.1194 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.6509 | 6,337 | 0.1552 | 0.2155 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 0.5520 | 8,265 | 0.1176 | 0.1783 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.6816 | 5,521 | 0.1767 | 0.2591 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 0.5755 | 7,561 | 0.1315 | 0.1705 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.7060 | 5,312 | 0.1875 | 0.2110 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 0.6045 | 6,692 | 0.1485 | 0.1656 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.7345 | 4,437 | 0.2241 | 0.2647 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 0.6120 | 5,450 | 0.1819 | 0.2184 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.7541 | 3,908 | 0.2526 | 0.3329 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 0.6280 | 3,943 | 0.2420 | 0.3855 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.7903 | 3,030 | 0.3184 | 0.4807 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 0.6375 | 3,233 | 0.2978 | 0.4596 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.8091 | 2,489 | 0.3882 | 0.5858 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 0.6420 | 2,350 | 0.4076 | 0.5995 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.8301 | 1,874 | 0.5186 | 0.6833 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 0.6420 | 1,867 | 0.5240 | 0.7102 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.8403 | 1,510 | 0.6284 | 0.8786 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 0.6390 | 1,581 | 0.6140 | 0.8499 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.8446 | 1,276 | 0.7549 | 1.0133 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 0.6395 | 962 | 1.0224 | 1.2857 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.8499 | 902 | 1.0871 | 1.3739 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 0.6280 | 519 | 1.9151 | 2.3239 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.8397 | 482 | 2.0477 | 2.4365 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 0.6250 | 266 | 3.7096 | 4.8077 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.8282 | 264 | 3.7696 | 4.3884 |
| RaBitQ FP16, matched bytes | nprobe=4835, k_factor=4 | 10 | 0.6235 | 125 | 7.8958 | 9.9236 |
| RaBitQ FP16, matched bytes | nprobe=4835, k_factor=4 | 100 | 0.8244 | 128 | 7.7607 | 9.1616 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.2600 | 12,742 | 0.0761 | 0.1072 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.2697 | 10,333 | 0.0934 | 0.1646 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.4040 | 11,837 | 0.0833 | 0.1248 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.4178 | 9,717 | 0.1012 | 0.1450 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.4640 | 11,246 | 0.0863 | 0.1376 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.4929 | 8,987 | 0.1075 | 0.1666 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.4980 | 10,565 | 0.0911 | 0.1657 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.5368 | 8,448 | 0.1143 | 0.1666 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.5320 | 8,643 | 0.1009 | 0.2732 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.5793 | 7,432 | 0.1307 | 0.1964 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.5625 | 9,435 | 0.1024 | 0.1715 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.6026 | 7,142 | 0.1370 | 0.1901 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 0.5980 | 8,766 | 0.1108 | 0.1750 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.6284 | 5,754 | 0.1702 | 0.2373 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 0.6305 | 8,076 | 0.1198 | 0.2193 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.6522 | 4,774 | 0.2036 | 0.3113 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 0.6655 | 7,738 | 0.1284 | 0.1552 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.6850 | 4,008 | 0.2460 | 0.3106 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 0.7020 | 6,657 | 0.1471 | 0.2157 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.7122 | 3,209 | 0.3095 | 0.4016 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 0.7460 | 5,678 | 0.1740 | 0.2173 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.7463 | 2,493 | 0.3945 | 0.5758 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 0.7675 | 4,955 | 0.2006 | 0.2310 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.7704 | 2,248 | 0.4320 | 0.7273 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 0.8045 | 3,852 | 0.2575 | 0.3078 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.8181 | 1,925 | 0.5146 | 0.6020 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 0.8260 | 3,127 | 0.3174 | 0.3672 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.8467 | 1,671 | 0.5904 | 0.7351 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 0.8455 | 2,329 | 0.4253 | 0.5087 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.8819 | 1,374 | 0.7244 | 0.8104 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 0.8535 | 1,728 | 0.5642 | 0.7870 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.9040 | 1,049 | 0.9244 | 1.2355 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 0.8595 | 1,366 | 0.7130 | 0.9037 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.9200 | 1,030 | 0.9675 | 1.0581 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 0.8675 | 1,084 | 0.9170 | 1.0373 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9432 | 770 | 1.2932 | 1.4048 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 0.8590 | 585 | 1.7005 | 1.8886 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9523 | 463 | 2.1273 | 2.8088 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 0.8540 | 305 | 3.2536 | 3.7785 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9466 | 257 | 3.8415 | 4.8361 |
| RaBitQ FP16, matched bytes | nprobe=4835, k_factor=16 | 10 | 0.8525 | 132 | 7.5253 | 9.1021 |
| RaBitQ FP16, matched bytes | nprobe=4835, k_factor=16 | 100 | 0.9423 | 120 | 8.1941 | 10.1071 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.2605 | 12,567 | 0.0781 | 0.1006 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.4045 | 11,333 | 0.0873 | 0.1096 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.4645 | 10,614 | 0.0931 | 0.1180 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.4985 | 9,999 | 0.0979 | 0.1293 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.5335 | 9,076 | 0.1061 | 0.1446 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.5645 | 8,270 | 0.1192 | 0.1528 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 0.6005 | 6,805 | 0.1468 | 0.1804 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 0.6355 | 5,974 | 0.1690 | 0.1971 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 0.6740 | 5,121 | 0.1945 | 0.2229 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 0.7140 | 4,634 | 0.2150 | 0.2479 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 0.7620 | 3,939 | 0.2524 | 0.2901 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 0.7865 | 3,491 | 0.2853 | 0.3180 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 0.8390 | 2,853 | 0.3491 | 0.3875 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 0.8675 | 2,088 | 0.4332 | 0.7342 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 0.9040 | 1,428 | 0.6835 | 1.8301 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 0.9225 | 1,364 | 0.7039 | 1.5272 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 0.9380 | 1,331 | 0.7467 | 0.8516 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 0.9565 | 936 | 1.0580 | 1.2513 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 0.9595 | 534 | 1.8514 | 2.1857 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 0.9560 | 287 | 3.4510 | 3.9850 |
| RaBitQ FP16, matched bytes | nprobe=4835, k_factor=64 | 10 | 0.9515 | 128 | 7.7478 | 9.0492 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=128 | 10 | 0.9850 | 473 | 2.0977 | 2.4563 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=128 | 10 | 0.9825 | 264 | 3.7197 | 4.6561 |
| RaBitQ FP16, matched bytes | nprobe=4835, k_factor=128 | 10 | 0.9760 | 115 | 8.6291 | 10.2529 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=256 | 10 | 0.9920 | 400 | 2.4763 | 3.0080 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=256 | 10 | 0.9940 | 237 | 4.1961 | 4.7183 |
| RaBitQ FP16, matched bytes | nprobe=4835, k_factor=256 | 10 | 0.9930 | 116 | 8.5097 | 10.0278 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=32 | 100 | 0.9782 | 389 | 2.5561 | 2.8876 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=32 | 100 | 0.9764 | 239 | 4.1498 | 4.5736 |
| RaBitQ FP16, matched bytes | nprobe=4835, k_factor=32 | 100 | 0.9737 | 117 | 8.4681 | 9.4000 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 100 | 0.9889 | 306 | 3.2544 | 3.5366 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 100 | 0.9928 | 198 | 5.0399 | 5.5271 |
| RaBitQ FP16, matched bytes | nprobe=4835, k_factor=64 | 100 | 0.9908 | 105 | 9.5013 | 10.3676 |

## Per-topic 100×

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 0.9990 | 2,068 | 0.5094 | 0.7256 |
| Hinny | auto | 100 | 0.9997 | 1,677 | 0.6434 | 0.9219 |
| Hinny | nprobe=1 | 10 | 0.2140 | 24,174 | 0.0397 | 0.0654 |
| Hinny | nprobe=1 | 100 | 0.1983 | 11,224 | 0.0848 | 0.1560 |
| Hinny | nprobe=2 | 10 | 0.2615 | 21,187 | 0.0476 | 0.0708 |
| Hinny | nprobe=2 | 100 | 0.2434 | 10,943 | 0.0909 | 0.1250 |
| Hinny | nprobe=3 | 10 | 0.3105 | 18,740 | 0.0535 | 0.0844 |
| Hinny | nprobe=3 | 100 | 0.2897 | 9,134 | 0.1091 | 0.1741 |
| Hinny | nprobe=4 | 10 | 0.3295 | 16,552 | 0.0600 | 0.1000 |
| Hinny | nprobe=4 | 100 | 0.3045 | 8,643 | 0.1107 | 0.2330 |
| Hinny | nprobe=6 | 10 | 0.3620 | 13,050 | 0.0767 | 0.1414 |
| Hinny | nprobe=6 | 100 | 0.3365 | 7,539 | 0.1359 | 0.1987 |
| Hinny | nprobe=8 | 10 | 0.3965 | 10,961 | 0.0922 | 0.1568 |
| Hinny | nprobe=8 | 100 | 0.3708 | 6,366 | 0.1601 | 0.2600 |
| Hinny | nprobe=12 | 10 | 0.4455 | 8,398 | 0.1237 | 0.1995 |
| Hinny | nprobe=12 | 100 | 0.4208 | 4,786 | 0.2173 | 0.3195 |
| Hinny | nprobe=16 | 10 | 0.5305 | 7,869 | 0.1339 | 0.1993 |
| Hinny | nprobe=16 | 100 | 0.4936 | 4,514 | 0.2350 | 0.3313 |
| Hinny | nprobe=24 | 10 | 0.6510 | 6,816 | 0.1543 | 0.2280 |
| Hinny | nprobe=24 | 100 | 0.6047 | 3,998 | 0.2729 | 0.3568 |
| Hinny | nprobe=32 | 10 | 0.7660 | 5,696 | 0.1837 | 0.2740 |
| Hinny | nprobe=32 | 100 | 0.7014 | 3,359 | 0.3261 | 0.4293 |
| Hinny | nprobe=48 | 10 | 0.9260 | 4,730 | 0.2227 | 0.3286 |
| Hinny | nprobe=48 | 100 | 0.8535 | 2,972 | 0.3672 | 0.4839 |
| Hinny | nprobe=64 | 10 | 0.9745 | 4,477 | 0.2347 | 0.3344 |
| Hinny | nprobe=64 | 100 | 0.9313 | 2,647 | 0.4136 | 0.5540 |
| Hinny | nprobe=96 | 10 | 0.9985 | 3,778 | 0.2770 | 0.3969 |
| Hinny | nprobe=96 | 100 | 0.9891 | 2,160 | 0.5060 | 0.7102 |
| Hinny | nprobe=128 | 10 | 0.9990 | 3,213 | 0.3268 | 0.4784 |
| Hinny | nprobe=128 | 100 | 0.9960 | 1,962 | 0.5587 | 0.7651 |
| Hinny | nprobe=192 | 10 | 0.9990 | 2,682 | 0.3932 | 0.5462 |
| Hinny | nprobe=192 | 100 | 0.9997 | 1,720 | 0.6349 | 0.9036 |
| Hinny | nprobe=256 | 10 | 0.9990 | 2,369 | 0.4530 | 0.6005 |
| Hinny | nprobe=256 | 100 | 0.9997 | 1,613 | 0.6816 | 0.9156 |
| Hinny | nprobe=320 | 10 | 0.9990 | 2,199 | 0.4873 | 0.6697 |
| Hinny | nprobe=320 | 100 | 0.9997 | 1,470 | 0.7532 | 1.0076 |
| Hinny | nprobe=632 | 10 | 0.9990 | 2,123 | 0.5035 | 0.6810 |
| Hinny | nprobe=632 | 100 | 0.9997 | 1,375 | 0.8029 | 1.0561 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.2945 | 50,066 | 0.0174 | 0.1160 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.3760 | 14,173 | 0.0670 | 0.2005 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 0.3435 | 39,733 | 0.0211 | 0.1321 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.4340 | 11,314 | 0.0781 | 0.2914 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 0.4100 | 30,270 | 0.0281 | 0.1526 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.5123 | 9,159 | 0.0946 | 0.3627 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 0.4920 | 21,481 | 0.0404 | 0.1757 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.6140 | 7,428 | 0.1192 | 0.4444 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 0.5540 | 14,516 | 0.0626 | 0.1850 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.7077 | 5,843 | 0.1533 | 0.4957 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 0.5705 | 8,700 | 0.1028 | 0.3429 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.7678 | 4,374 | 0.2111 | 0.5003 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 0.5750 | 4,823 | 0.1868 | 0.5432 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.7923 | 2,975 | 0.3049 | 0.8023 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 0.5580 | 2,662 | 0.3379 | 0.8577 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.7851 | 1,963 | 0.4654 | 1.0732 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 10 | 0.5425 | 831 | 1.1212 | 2.2853 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 100 | 0.7674 | 738 | 1.2751 | 2.1331 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.3475 | 26,271 | 0.0345 | 0.1311 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.3760 | 8,848 | 0.0964 | 0.3840 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 0.4065 | 23,036 | 0.0391 | 0.1639 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.4340 | 5,780 | 0.1556 | 0.5575 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 0.4965 | 18,249 | 0.0482 | 0.2144 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.5141 | 3,591 | 0.2552 | 0.6197 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 0.6230 | 13,045 | 0.0673 | 0.2699 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.6250 | 2,645 | 0.3180 | 1.0359 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 0.7385 | 9,536 | 0.0930 | 0.3598 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.7456 | 2,319 | 0.3915 | 0.8792 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 0.8005 | 6,444 | 0.1384 | 0.4597 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.8468 | 1,866 | 0.4877 | 1.1939 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 0.8345 | 3,840 | 0.2305 | 0.6143 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.9193 | 1,417 | 0.6476 | 1.2420 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 0.8270 | 2,059 | 0.4309 | 0.9799 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9422 | 1,011 | 0.8949 | 1.8407 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 10 | 0.8140 | 877 | 1.0956 | 1.7579 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 100 | 0.9312 | 566 | 1.6837 | 2.5258 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.2950 | 50,308 | 0.0182 | 0.0679 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.3760 | 12,158 | 0.0800 | 0.1888 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 0.3440 | 39,627 | 0.0223 | 0.0826 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.4340 | 9,609 | 0.0905 | 0.3568 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 0.4105 | 27,451 | 0.0303 | 0.1283 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.5123 | 8,872 | 0.1050 | 0.2503 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 0.4925 | 21,404 | 0.0421 | 0.1147 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.6141 | 7,204 | 0.1253 | 0.3948 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 0.5545 | 14,380 | 0.0618 | 0.2587 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.7077 | 5,916 | 0.1551 | 0.4789 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 0.5710 | 9,049 | 0.0990 | 0.3282 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.7678 | 4,411 | 0.2076 | 0.5624 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 0.5755 | 4,682 | 0.1875 | 0.5297 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.7924 | 2,857 | 0.3101 | 0.8757 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 0.5585 | 2,579 | 0.3529 | 0.8731 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.7851 | 2,009 | 0.4692 | 0.8394 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 10 | 0.5430 | 880 | 1.0855 | 1.8108 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 100 | 0.7674 | 767 | 1.2629 | 2.0432 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.3480 | 23,469 | 0.0386 | 0.1498 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.3760 | 7,924 | 0.1096 | 0.4234 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 0.4070 | 21,179 | 0.0423 | 0.1978 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.4340 | 4,977 | 0.1879 | 0.5034 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 0.4970 | 17,597 | 0.0517 | 0.1715 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.5142 | 3,431 | 0.2815 | 0.5601 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 0.6235 | 14,076 | 0.0661 | 0.1706 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.6250 | 2,718 | 0.3422 | 0.8735 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 0.7390 | 10,116 | 0.0913 | 0.2525 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.7456 | 2,268 | 0.4094 | 0.8814 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 0.8010 | 6,634 | 0.1362 | 0.4210 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8468 | 1,814 | 0.5097 | 1.0422 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 0.8350 | 4,281 | 0.2174 | 0.5208 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9194 | 1,440 | 0.6497 | 1.1732 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 0.8275 | 2,442 | 0.3709 | 0.9415 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9423 | 1,046 | 0.8807 | 1.7171 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 10 | 0.8145 | 844 | 1.1191 | 1.8785 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9313 | 556 | 1.7356 | 2.4191 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.2220 | 49,622 | 0.0177 | 0.0852 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.3760 | 14,951 | 0.0650 | 0.2034 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.2635 | 54,201 | 0.0174 | 0.0474 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.4340 | 13,328 | 0.0707 | 0.2075 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.3220 | 42,260 | 0.0196 | 0.1168 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.5105 | 12,988 | 0.0733 | 0.1663 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.3745 | 37,329 | 0.0242 | 0.0708 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.6034 | 12,170 | 0.0780 | 0.1700 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.4150 | 31,600 | 0.0301 | 0.0630 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.6754 | 9,507 | 0.0949 | 0.2226 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.4255 | 19,934 | 0.0441 | 0.1492 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.7091 | 8,607 | 0.1068 | 0.2839 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.4290 | 13,955 | 0.0648 | 0.1951 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.7138 | 6,595 | 0.1374 | 0.3960 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.4210 | 7,790 | 0.1141 | 0.3169 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.7036 | 4,751 | 0.1906 | 0.4987 |
| PQ FP32 | nprobe=447, k_factor=4 | 10 | 0.4170 | 3,193 | 0.2912 | 0.6205 |
| PQ FP32 | nprobe=447, k_factor=4 | 100 | 0.6906 | 2,518 | 0.3728 | 0.6884 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.3450 | 28,873 | 0.0322 | 0.1106 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.3760 | 11,504 | 0.0791 | 0.2139 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 0.4030 | 27,742 | 0.0341 | 0.0993 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.4340 | 6,557 | 0.1386 | 0.3861 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 0.4880 | 27,673 | 0.0340 | 0.0841 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.5142 | 4,368 | 0.2229 | 0.4423 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 0.5955 | 19,146 | 0.0465 | 0.1417 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.6250 | 3,381 | 0.2638 | 0.6463 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 0.6820 | 19,870 | 0.0473 | 0.1090 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.7433 | 3,852 | 0.2437 | 0.4910 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 0.7145 | 15,172 | 0.0617 | 0.1550 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8356 | 3,370 | 0.2761 | 0.6173 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 0.7230 | 10,599 | 0.0876 | 0.1952 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.8879 | 3,075 | 0.3055 | 0.6188 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 0.7145 | 7,306 | 0.1292 | 0.2730 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.8951 | 2,468 | 0.3825 | 0.7186 |
| PQ FP32 | nprobe=447, k_factor=16 | 10 | 0.7055 | 2,924 | 0.3206 | 0.6352 |
| PQ FP32 | nprobe=447, k_factor=16 | 100 | 0.8788 | 1,540 | 0.6195 | 0.9805 |
| IVFFlat | nprobe=1 | 10 | 0.3485 | 58,196 | 0.0152 | 0.0444 |
| IVFFlat | nprobe=1 | 100 | 0.3760 | 40,181 | 0.0222 | 0.0674 |
| IVFFlat | nprobe=2 | 10 | 0.4090 | 41,984 | 0.0226 | 0.0621 |
| IVFFlat | nprobe=2 | 100 | 0.4340 | 30,345 | 0.0308 | 0.0731 |
| IVFFlat | nprobe=4 | 10 | 0.5050 | 25,901 | 0.0364 | 0.0980 |
| IVFFlat | nprobe=4 | 100 | 0.5142 | 19,938 | 0.0472 | 0.1171 |
| IVFFlat | nprobe=8 | 10 | 0.6470 | 15,277 | 0.0635 | 0.1259 |
| IVFFlat | nprobe=8 | 100 | 0.6252 | 12,768 | 0.0759 | 0.1561 |
| IVFFlat | nprobe=16 | 10 | 0.7935 | 8,106 | 0.1166 | 0.2536 |
| IVFFlat | nprobe=16 | 100 | 0.7467 | 7,291 | 0.1304 | 0.2756 |
| IVFFlat | nprobe=32 | 10 | 0.8950 | 4,216 | 0.2282 | 0.4610 |
| IVFFlat | nprobe=32 | 100 | 0.8547 | 4,052 | 0.2367 | 0.4453 |
| IVFFlat | nprobe=64 | 10 | 0.9690 | 2,295 | 0.4311 | 0.6312 |
| IVFFlat | nprobe=64 | 100 | 0.9435 | 1,884 | 0.4770 | 1.1702 |
| IVFFlat | nprobe=128 | 10 | 0.9945 | 1,109 | 0.8817 | 1.1393 |
| IVFFlat | nprobe=128 | 100 | 0.9903 | 1,088 | 0.8797 | 1.2703 |
| IVFFlat | nprobe=447 | 10 | 1.0000 | 329 | 3.0195 | 3.5295 |
| IVFFlat | nprobe=447 | 100 | 1.0000 | 328 | 3.0417 | 3.4969 |
| HNSWFlat | efSearch=16 | 10 | 0.4550 | 26,630 | 0.0320 | 0.1220 |
| HNSWFlat | efSearch=16 | 100 | 0.3879 | 19,551 | 0.0460 | 0.1247 |
| HNSWFlat | efSearch=64 | 10 | 0.6610 | 9,225 | 0.1044 | 0.2818 |
| HNSWFlat | efSearch=64 | 100 | 0.5829 | 7,878 | 0.1192 | 0.3804 |
| HNSWFlat | efSearch=256 | 10 | 0.8380 | 2,720 | 0.3754 | 0.6642 |
| HNSWFlat | efSearch=256 | 100 | 0.7659 | 2,649 | 0.3811 | 0.6948 |
| HNSWFlat | efSearch=1024 | 10 | 0.9255 | 525 | 1.8886 | 2.3362 |
| HNSWFlat | efSearch=1024 | 100 | 0.8880 | 521 | 1.9109 | 2.4030 |
| USearch FP16 | expansion_search=16 | 10 | 0.4615 | 3,488 | 0.2676 | 0.6526 |
| USearch FP16 | expansion_search=16 | 100 | 0.6425 | 1,096 | 1.0122 | 1.6899 |
| USearch FP16 | expansion_search=64 | 10 | 0.6715 | 1,766 | 0.6048 | 1.0429 |
| USearch FP16 | expansion_search=64 | 100 | 0.6425 | 1,282 | 0.8629 | 1.4240 |
| USearch FP16 | expansion_search=256 | 10 | 0.8305 | 545 | 2.0128 | 2.8740 |
| USearch FP16 | expansion_search=256 | 100 | 0.7677 | 555 | 1.9951 | 2.7023 |
| USearch FP16 | expansion_search=1024 | 10 | 0.9240 | 138 | 7.1389 | 10.4969 |
| USearch FP16 | expansion_search=1024 | 100 | 0.8952 | 130 | 7.5248 | 12.2083 |
| FlatIP | exhaustive | 10 | 1.0000 | 341 | 2.9014 | 3.4445 |
| FlatIP | exhaustive | 100 | 1.0000 | 307 | 3.0960 | 4.7062 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.1485 | 68,346 | 0.0140 | 0.0272 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.2955 | 31,748 | 0.0313 | 0.0396 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.1745 | 56,873 | 0.0175 | 0.0232 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.3396 | 27,925 | 0.0352 | 0.0487 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.2015 | 49,642 | 0.0197 | 0.0286 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.3789 | 24,688 | 0.0395 | 0.0519 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.2120 | 43,521 | 0.0227 | 0.0288 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.3925 | 22,582 | 0.0436 | 0.0582 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.2295 | 33,674 | 0.0295 | 0.0418 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.4132 | 19,347 | 0.0509 | 0.0663 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.2510 | 28,717 | 0.0345 | 0.0453 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.4363 | 17,187 | 0.0576 | 0.0754 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.2640 | 22,694 | 0.0438 | 0.0546 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.4593 | 14,200 | 0.0695 | 0.0883 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.2655 | 18,320 | 0.0541 | 0.0688 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.4695 | 12,346 | 0.0801 | 0.1024 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.2680 | 13,531 | 0.0736 | 0.0878 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.4729 | 9,900 | 0.1001 | 0.1243 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.2680 | 10,993 | 0.0897 | 0.1075 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.4777 | 8,359 | 0.1188 | 0.1440 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.2695 | 7,794 | 0.1271 | 0.1515 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.4737 | 6,260 | 0.1583 | 0.1961 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.2675 | 6,115 | 0.1604 | 0.1947 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.4676 | 4,592 | 0.2125 | 0.3304 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.2655 | 4,101 | 0.2386 | 0.3080 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.4567 | 3,664 | 0.2696 | 0.3269 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.2620 | 3,029 | 0.3232 | 0.4395 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.4501 | 2,781 | 0.3556 | 0.4232 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.2605 | 2,166 | 0.4511 | 0.5473 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.4415 | 2,039 | 0.4808 | 0.5720 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.2595 | 1,681 | 0.5793 | 0.6953 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.4384 | 1,580 | 0.6230 | 0.7350 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 10 | 0.2595 | 1,361 | 0.7166 | 0.8497 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 100 | 0.4370 | 1,292 | 0.7576 | 0.8960 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 10 | 0.2605 | 988 | 0.9835 | 1.1664 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 100 | 0.4370 | 949 | 1.0313 | 1.2076 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.2895 | 56,724 | 0.0175 | 0.0206 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.3760 | 15,066 | 0.0686 | 0.0906 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 0.3360 | 41,967 | 0.0237 | 0.0309 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.4340 | 12,814 | 0.0776 | 0.1041 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 0.3910 | 35,599 | 0.0277 | 0.0364 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.4901 | 11,643 | 0.0851 | 0.1126 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 0.4065 | 32,417 | 0.0305 | 0.0379 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.5121 | 10,865 | 0.0909 | 0.1211 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 0.4435 | 27,343 | 0.0363 | 0.0449 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.5582 | 9,492 | 0.1035 | 0.1395 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 0.4885 | 23,417 | 0.0426 | 0.0505 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.6133 | 8,720 | 0.1135 | 0.1546 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 0.5320 | 18,605 | 0.0534 | 0.0703 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.6733 | 7,582 | 0.1307 | 0.1614 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 0.5445 | 15,840 | 0.0628 | 0.0774 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.7059 | 6,911 | 0.1448 | 0.1771 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 0.5550 | 12,173 | 0.0818 | 0.0999 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.7395 | 5,767 | 0.1726 | 0.2085 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 0.5650 | 9,956 | 0.0997 | 0.1183 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.7635 | 5,037 | 0.1977 | 0.2396 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 0.5690 | 7,231 | 0.1369 | 0.1628 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.7828 | 4,101 | 0.2423 | 0.2932 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 0.5620 | 5,552 | 0.1774 | 0.2250 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.7862 | 3,394 | 0.2926 | 0.3463 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 0.5510 | 3,947 | 0.2488 | 0.3073 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.7825 | 2,720 | 0.3678 | 0.4248 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 0.5435 | 3,119 | 0.3131 | 0.3797 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.7762 | 2,233 | 0.4443 | 0.5183 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 0.5355 | 2,150 | 0.4562 | 0.5483 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.7651 | 1,671 | 0.5905 | 0.6884 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 0.5325 | 1,645 | 0.5936 | 0.7072 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.7593 | 1,344 | 0.7330 | 0.8476 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 10 | 0.5320 | 1,338 | 0.7287 | 0.8653 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 100 | 0.7559 | 1,124 | 0.8746 | 1.0340 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 10 | 0.5335 | 974 | 1.0062 | 1.1851 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 100 | 0.7551 | 851 | 1.1527 | 1.3396 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.3475 | 25,409 | 0.0390 | 0.0515 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.3760 | 10,146 | 0.0911 | 0.1969 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 0.4075 | 23,238 | 0.0425 | 0.0584 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.4340 | 6,252 | 0.1542 | 0.2480 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 0.4760 | 20,724 | 0.0472 | 0.0671 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.4916 | 4,878 | 0.2054 | 0.2738 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 0.4985 | 18,597 | 0.0532 | 0.0767 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.5142 | 4,195 | 0.2421 | 0.2931 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 0.5575 | 16,708 | 0.0587 | 0.0796 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.5647 | 3,540 | 0.2780 | 0.4591 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 0.6255 | 15,665 | 0.0630 | 0.0860 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.6251 | 3,055 | 0.3098 | 0.8226 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 0.7045 | 12,117 | 0.0804 | 0.1258 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.7009 | 2,897 | 0.3434 | 0.3961 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 0.7435 | 10,808 | 0.0917 | 0.1151 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.7457 | 2,727 | 0.3653 | 0.4306 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 0.7750 | 8,733 | 0.1135 | 0.1413 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.8041 | 2,379 | 0.4185 | 0.4953 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 0.8025 | 7,478 | 0.1339 | 0.1668 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.8475 | 2,185 | 0.4545 | 0.5434 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 0.8285 | 5,772 | 0.1729 | 0.2061 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.8975 | 1,880 | 0.5286 | 0.6259 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 0.8290 | 4,687 | 0.2120 | 0.2605 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.9159 | 1,674 | 0.5939 | 0.6903 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 0.8240 | 3,462 | 0.2862 | 0.3468 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.9327 | 1,400 | 0.7107 | 0.8150 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 0.8175 | 2,733 | 0.3611 | 0.4288 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9364 | 1,219 | 0.8174 | 0.9253 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 0.8075 | 1,958 | 0.5003 | 0.5936 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9322 | 1,001 | 0.9960 | 1.1247 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 0.8040 | 1,532 | 0.6401 | 0.7411 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9272 | 855 | 1.1624 | 1.3417 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 10 | 0.8025 | 1,251 | 0.7859 | 0.9255 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 100 | 0.9245 | 756 | 1.3145 | 1.5014 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 10 | 0.8025 | 931 | 1.0506 | 1.2283 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 100 | 0.9228 | 615 | 1.6097 | 1.8370 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.3480 | 13,373 | 0.0737 | 0.1158 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 0.4085 | 10,160 | 0.0992 | 0.1305 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 0.4800 | 9,006 | 0.1104 | 0.1376 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 0.5045 | 8,290 | 0.1197 | 0.1507 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 0.5710 | 7,356 | 0.1347 | 0.1751 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 0.6455 | 6,539 | 0.1509 | 0.1892 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 0.7370 | 5,879 | 0.1701 | 0.2117 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 0.7875 | 5,263 | 0.1889 | 0.2351 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 0.8410 | 4,542 | 0.2186 | 0.2636 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 0.8830 | 3,996 | 0.2482 | 0.3106 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 0.9270 | 3,297 | 0.3025 | 0.3591 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 0.9385 | 2,846 | 0.3481 | 0.4247 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 0.9485 | 2,293 | 0.4358 | 0.5144 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 0.9495 | 1,924 | 0.5176 | 0.5930 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 0.9465 | 1,487 | 0.6688 | 0.7524 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 0.9440 | 1,214 | 0.8145 | 0.9351 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=64 | 10 | 0.9415 | 1,030 | 0.9511 | 1.1086 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 10 | 0.9425 | 795 | 1.2378 | 1.4156 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=128 | 10 | 0.9750 | 1,389 | 0.7195 | 0.8068 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=128 | 10 | 0.9730 | 952 | 1.0431 | 1.1720 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=128 | 10 | 0.9725 | 668 | 1.4853 | 1.6795 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=256 | 10 | 0.9890 | 926 | 1.0773 | 1.1926 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=256 | 10 | 0.9905 | 680 | 1.4644 | 1.6427 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=256 | 10 | 0.9900 | 509 | 1.9451 | 2.1762 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=32 | 100 | 0.9726 | 804 | 1.2380 | 1.3732 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=32 | 100 | 0.9705 | 599 | 1.6603 | 1.8536 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=32 | 100 | 0.9671 | 457 | 2.1740 | 2.4078 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 100 | 0.9848 | 501 | 1.9909 | 2.1874 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 100 | 0.9898 | 392 | 2.5557 | 2.7193 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 100 | 0.9885 | 314 | 3.1682 | 3.4523 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=128 | 100 | 0.9961 | 241 | 4.1440 | 4.4649 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=128 | 100 | 0.9957 | 199 | 5.0024 | 5.4139 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.0955 | 14,811 | 0.0669 | 0.0772 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.1440 | 13,167 | 0.0752 | 0.0937 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.1265 | 14,589 | 0.0681 | 0.0767 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.2215 | 12,304 | 0.0808 | 0.0974 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.1315 | 14,334 | 0.0691 | 0.0836 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.2527 | 12,017 | 0.0823 | 0.1003 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.1365 | 13,708 | 0.0719 | 0.0906 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.2742 | 11,754 | 0.0843 | 0.1026 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.1485 | 13,321 | 0.0746 | 0.0812 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.2903 | 11,063 | 0.0895 | 0.1054 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.1580 | 12,742 | 0.0779 | 0.0938 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.3104 | 10,774 | 0.0921 | 0.1083 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.1815 | 11,745 | 0.0846 | 0.0932 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.3332 | 9,727 | 0.1018 | 0.1223 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.1880 | 10,703 | 0.0925 | 0.1103 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.3441 | 9,063 | 0.1094 | 0.1344 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.2025 | 9,377 | 0.1052 | 0.1316 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.3625 | 8,085 | 0.1229 | 0.1449 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.2195 | 8,435 | 0.1173 | 0.1424 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.3849 | 7,205 | 0.1383 | 0.1614 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.2395 | 6,794 | 0.1447 | 0.1872 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.4111 | 5,837 | 0.1696 | 0.2093 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.2450 | 5,773 | 0.1700 | 0.2068 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.4279 | 5,142 | 0.1915 | 0.2319 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.2585 | 4,464 | 0.2203 | 0.2712 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.4466 | 4,025 | 0.2457 | 0.2931 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.2675 | 3,506 | 0.2811 | 0.3346 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.4662 | 3,244 | 0.3027 | 0.3581 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.2665 | 2,558 | 0.3810 | 0.4608 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.4758 | 2,427 | 0.4042 | 0.4848 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.2610 | 2,028 | 0.4815 | 0.5890 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.4783 | 1,931 | 0.5034 | 0.6195 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.2715 | 1,695 | 0.5742 | 0.7152 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.4792 | 1,613 | 0.6056 | 0.7306 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.2705 | 1,122 | 0.8639 | 1.0886 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.4749 | 1,083 | 0.9018 | 1.1112 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.2685 | 596 | 1.6159 | 2.0524 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.4562 | 582 | 1.6630 | 2.0934 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.2610 | 308 | 3.1523 | 4.0085 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.4414 | 303 | 3.2231 | 4.1068 |
| RaBitQ FP16, matched bytes | nprobe=4801, k_factor=1 | 10 | 0.2615 | 135 | 7.1747 | 9.0819 |
| RaBitQ FP16, matched bytes | nprobe=4801, k_factor=1 | 100 | 0.4360 | 135 | 7.2607 | 9.2135 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.1445 | 14,519 | 0.0685 | 0.0774 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.1497 | 12,630 | 0.0781 | 0.0985 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.2185 | 13,686 | 0.0723 | 0.0868 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.2447 | 11,414 | 0.0863 | 0.1113 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.2440 | 13,370 | 0.0741 | 0.0893 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.2942 | 10,520 | 0.0944 | 0.1163 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.2655 | 13,248 | 0.0749 | 0.0966 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.3361 | 10,142 | 0.0963 | 0.1281 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.2875 | 12,938 | 0.0768 | 0.0844 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.3670 | 8,741 | 0.1102 | 0.1989 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.3065 | 11,592 | 0.0843 | 0.1204 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.3946 | 7,795 | 0.1276 | 0.2005 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 0.3370 | 10,964 | 0.0899 | 0.1168 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.4237 | 7,230 | 0.1383 | 0.1668 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 0.3530 | 10,099 | 0.0982 | 0.1186 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.4405 | 6,672 | 0.1494 | 0.1740 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 0.3825 | 8,865 | 0.1119 | 0.1412 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.4687 | 5,964 | 0.1669 | 0.1955 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 0.4125 | 7,948 | 0.1248 | 0.1513 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.5024 | 5,399 | 0.1846 | 0.2144 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 0.4540 | 6,489 | 0.1517 | 0.1908 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.5502 | 4,600 | 0.2164 | 0.2521 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 0.4750 | 5,566 | 0.1766 | 0.2208 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.5877 | 4,043 | 0.2464 | 0.2807 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 0.5145 | 4,331 | 0.2280 | 0.2769 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.6358 | 3,240 | 0.3064 | 0.3550 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 0.5445 | 3,440 | 0.2846 | 0.3455 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.6848 | 2,675 | 0.3694 | 0.4442 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 0.5545 | 2,526 | 0.3884 | 0.4761 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.7260 | 2,075 | 0.4746 | 0.5652 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 0.5635 | 1,995 | 0.4919 | 0.5922 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.7515 | 1,678 | 0.5829 | 0.7034 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 0.5700 | 1,663 | 0.5881 | 0.7110 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.7686 | 1,423 | 0.6893 | 0.8290 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 0.5665 | 1,106 | 0.8807 | 1.0849 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.7874 | 987 | 0.9885 | 1.2020 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 0.5535 | 591 | 1.6392 | 2.0662 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.7825 | 551 | 1.7681 | 2.1788 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 0.5360 | 307 | 3.1776 | 3.9472 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.7650 | 294 | 3.2905 | 4.1541 |
| RaBitQ FP16, matched bytes | nprobe=4801, k_factor=4 | 10 | 0.5345 | 135 | 7.2171 | 9.2327 |
| RaBitQ FP16, matched bytes | nprobe=4801, k_factor=4 | 100 | 0.7555 | 132 | 7.3611 | 9.4376 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.1530 | 13,405 | 0.0734 | 0.0945 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.1497 | 10,680 | 0.0906 | 0.1274 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.2420 | 12,259 | 0.0813 | 0.1103 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.2447 | 9,972 | 0.0991 | 0.1302 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.2785 | 11,337 | 0.0880 | 0.1143 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.2942 | 9,219 | 0.1067 | 0.1377 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.3080 | 11,171 | 0.0889 | 0.1097 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.3361 | 8,869 | 0.1102 | 0.1472 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.3365 | 10,733 | 0.0926 | 0.1081 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.3670 | 7,904 | 0.1226 | 0.1682 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.3655 | 10,089 | 0.0986 | 0.1226 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.3946 | 7,169 | 0.1374 | 0.1837 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 0.4030 | 9,373 | 0.1061 | 0.1214 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.4237 | 5,940 | 0.1660 | 0.2198 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 0.4230 | 8,712 | 0.1137 | 0.1406 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.4406 | 5,044 | 0.1967 | 0.2530 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 0.4610 | 7,609 | 0.1302 | 0.1566 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.4696 | 3,976 | 0.2492 | 0.3084 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 0.5005 | 6,826 | 0.1461 | 0.1779 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.5038 | 3,271 | 0.3059 | 0.3638 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 0.5605 | 5,735 | 0.1732 | 0.2140 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.5542 | 2,575 | 0.3865 | 0.4418 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 0.6010 | 4,876 | 0.2038 | 0.2407 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.5958 | 2,327 | 0.4260 | 0.4881 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 0.6685 | 3,899 | 0.2529 | 0.3053 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.6550 | 1,988 | 0.4999 | 0.5671 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 0.7270 | 3,100 | 0.3183 | 0.3810 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.7159 | 1,648 | 0.5977 | 0.8369 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 0.7600 | 2,341 | 0.4184 | 0.5120 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.7755 | 1,388 | 0.7122 | 0.8233 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 0.7860 | 1,889 | 0.5177 | 0.6340 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.8169 | 1,166 | 0.8435 | 1.1149 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 0.8020 | 1,571 | 0.6241 | 0.7529 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.8505 | 1,035 | 0.9572 | 1.1063 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 0.8315 | 1,065 | 0.9183 | 1.1385 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9052 | 768 | 1.2822 | 1.5053 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 0.8240 | 576 | 1.6840 | 2.1288 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9362 | 465 | 2.1095 | 2.4934 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 0.8115 | 303 | 3.2361 | 3.9379 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9319 | 264 | 3.6902 | 4.5072 |
| RaBitQ FP16, matched bytes | nprobe=4801, k_factor=16 | 10 | 0.8065 | 133 | 7.3015 | 9.3174 |
| RaBitQ FP16, matched bytes | nprobe=4801, k_factor=16 | 100 | 0.9234 | 124 | 7.8744 | 9.8097 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.1530 | 12,666 | 0.0776 | 0.0958 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.2420 | 11,444 | 0.0866 | 0.1069 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.2785 | 10,557 | 0.0941 | 0.1178 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.3085 | 9,991 | 0.0985 | 0.1263 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.3370 | 8,941 | 0.1086 | 0.1495 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.3660 | 8,057 | 0.1227 | 0.1606 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 0.4045 | 6,694 | 0.1488 | 0.1895 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 0.4245 | 5,952 | 0.1690 | 0.1994 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 0.4655 | 5,161 | 0.1925 | 0.2255 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 0.5065 | 4,673 | 0.2137 | 0.2481 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 0.5695 | 3,943 | 0.2527 | 0.2914 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 0.6165 | 3,528 | 0.2815 | 0.3243 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 0.6945 | 2,880 | 0.3438 | 0.4055 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 0.7630 | 2,398 | 0.4129 | 0.4863 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 0.8145 | 1,880 | 0.5266 | 0.6119 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 0.8515 | 1,557 | 0.6326 | 0.7338 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 0.8855 | 1,284 | 0.7672 | 0.9565 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 0.9360 | 936 | 1.0416 | 1.2444 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 0.9515 | 532 | 1.8285 | 2.2347 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 0.9460 | 287 | 3.3939 | 4.1906 |
| RaBitQ FP16, matched bytes | nprobe=4801, k_factor=64 | 10 | 0.9400 | 130 | 7.5098 | 9.3659 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=128 | 10 | 0.9760 | 484 | 2.0267 | 2.4284 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=128 | 10 | 0.9765 | 272 | 3.5740 | 4.4539 |
| RaBitQ FP16, matched bytes | nprobe=4801, k_factor=128 | 10 | 0.9725 | 126 | 7.7316 | 9.7164 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=256 | 10 | 0.9915 | 246 | 3.9822 | 4.8420 |
| RaBitQ FP16, matched bytes | nprobe=4096, k_factor=256 | 10 | 0.9910 | 137 | 7.1446 | 8.7714 |
| RaBitQ FP16, matched bytes | nprobe=4801, k_factor=256 | 10 | 0.9910 | 118 | 8.2654 | 10.2701 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=32 | 100 | 0.9676 | 391 | 2.5146 | 2.9059 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=32 | 100 | 0.9736 | 235 | 4.1695 | 5.0140 |
| RaBitQ FP16, matched bytes | nprobe=4801, k_factor=32 | 100 | 0.9676 | 116 | 8.3893 | 10.2286 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 100 | 0.9905 | 195 | 5.0261 | 6.5227 |
| RaBitQ FP16, matched bytes | nprobe=4096, k_factor=64 | 100 | 0.9888 | 117 | 8.4214 | 10.0890 |
| RaBitQ FP16, matched bytes | nprobe=4801, k_factor=64 | 100 | 0.9887 | 103 | 9.4698 | 11.2810 |
