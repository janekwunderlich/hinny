# Complete search sweeps

> **Superseded protocol.** These results are from protocol 1. Its 200 queries both chose settings and reported them. ScaNN ran without its anisotropic threshold on a coarse leaf grid with capped shortlists, FAISS PQ with FP16 refinement was not measured, and the graph indexes had four settings each. Ratios against FAISS RaBitQ and ScaNN here should not be quoted. [README.md](README.md) describes the protocol the scripts now run. The full rerun is pending.

Each row is one requested k at one setting, with 200 warm-up calls and 400 timed calls. See [measurement protocol](README.md) and [summary](SUMMARY.md).

## MovieLens-20M

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 1.0000 | 22,443 | 0.0441 | 0.0656 |
| Hinny | auto | 100 | 0.9996 | 7,532 | 0.1331 | 0.1820 |
| Hinny | nprobe=1 | 10 | 0.2975 | 69,799 | 0.0141 | 0.0171 |
| Hinny | nprobe=1 | 100 | 0.2838 | 15,648 | 0.0622 | 0.0713 |
| Hinny | nprobe=2 | 10 | 0.4680 | 58,954 | 0.0164 | 0.0214 |
| Hinny | nprobe=2 | 100 | 0.3045 | 15,257 | 0.0660 | 0.0718 |
| Hinny | nprobe=3 | 10 | 0.6875 | 52,412 | 0.0190 | 0.0250 |
| Hinny | nprobe=3 | 100 | 0.4491 | 13,925 | 0.0721 | 0.0796 |
| Hinny | nprobe=4 | 10 | 0.7995 | 48,732 | 0.0202 | 0.0281 |
| Hinny | nprobe=4 | 100 | 0.5359 | 13,012 | 0.0775 | 0.0841 |
| Hinny | nprobe=6 | 10 | 0.8845 | 46,226 | 0.0214 | 0.0295 |
| Hinny | nprobe=6 | 100 | 0.5978 | 12,627 | 0.0796 | 0.0882 |
| Hinny | nprobe=8 | 10 | 0.9245 | 44,387 | 0.0223 | 0.0305 |
| Hinny | nprobe=8 | 100 | 0.6364 | 12,388 | 0.0812 | 0.0910 |
| Hinny | nprobe=12 | 10 | 0.9660 | 41,523 | 0.0237 | 0.0336 |
| Hinny | nprobe=12 | 100 | 0.7460 | 11,780 | 0.0851 | 0.0946 |
| Hinny | nprobe=16 | 10 | 0.9825 | 39,023 | 0.0253 | 0.0364 |
| Hinny | nprobe=16 | 100 | 0.8223 | 11,090 | 0.0905 | 0.1018 |
| Hinny | nprobe=24 | 10 | 0.9945 | 34,880 | 0.0282 | 0.0412 |
| Hinny | nprobe=24 | 100 | 0.9093 | 9,973 | 0.1016 | 0.1146 |
| Hinny | nprobe=32 | 10 | 0.9985 | 31,605 | 0.0312 | 0.0445 |
| Hinny | nprobe=32 | 100 | 0.9601 | 9,283 | 0.1091 | 0.1323 |
| Hinny | nprobe=48 | 10 | 1.0000 | 27,696 | 0.0360 | 0.0501 |
| Hinny | nprobe=48 | 100 | 0.9936 | 8,534 | 0.1181 | 0.1521 |
| Hinny | nprobe=64 | 10 | 1.0000 | 25,532 | 0.0387 | 0.0576 |
| Hinny | nprobe=64 | 100 | 0.9984 | 8,016 | 0.1255 | 0.1660 |
| Hinny | nprobe=96 | 10 | 1.0000 | 23,537 | 0.0413 | 0.0616 |
| Hinny | nprobe=96 | 100 | 0.9999 | 7,330 | 0.1365 | 0.1844 |
| Hinny | nprobe=128 | 10 | 1.0000 | 22,704 | 0.0430 | 0.0670 |
| Hinny | nprobe=128 | 100 | 0.9999 | 6,953 | 0.1442 | 0.2021 |
| Hinny | nprobe=192 | 10 | 1.0000 | 21,127 | 0.0463 | 0.0670 |
| Hinny | nprobe=192 | 100 | 0.9999 | 6,774 | 0.1482 | 0.2112 |
| Hinny | nprobe=231 | 10 | 1.0000 | 20,273 | 0.0483 | 0.0689 |
| Hinny | nprobe=231 | 100 | 0.9999 | 6,681 | 0.1498 | 0.2091 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.2120 | 80,405 | 0.0121 | 0.0163 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.1278 | 46,498 | 0.0198 | 0.0467 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 0.3250 | 64,910 | 0.0151 | 0.0204 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.2169 | 35,443 | 0.0259 | 0.0640 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 0.5020 | 48,646 | 0.0201 | 0.0281 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.3352 | 25,357 | 0.0346 | 0.0769 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 0.6815 | 33,119 | 0.0293 | 0.0385 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.4955 | 16,150 | 0.0589 | 0.1121 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 0.8105 | 20,322 | 0.0484 | 0.0625 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.6629 | 9,919 | 0.0969 | 0.1472 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 0.8660 | 11,337 | 0.0871 | 0.1067 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.8007 | 6,015 | 0.1641 | 0.2228 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 0.8745 | 6,055 | 0.1642 | 0.1942 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.8782 | 3,783 | 0.2626 | 0.3224 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 0.8380 | 3,164 | 0.3167 | 0.3328 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.8823 | 2,324 | 0.4289 | 0.4743 |
| RaBitQ FP16 | nprobe=164, k_factor=4 | 10 | 0.8310 | 2,449 | 0.4077 | 0.4355 |
| RaBitQ FP16 | nprobe=164, k_factor=4 | 100 | 0.8743 | 1,873 | 0.5328 | 0.5703 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.2120 | 67,785 | 0.0139 | 0.0262 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.1278 | 22,988 | 0.0411 | 0.0812 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 0.3250 | 51,955 | 0.0180 | 0.0323 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.2169 | 18,843 | 0.0487 | 0.1197 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 0.5025 | 37,424 | 0.0249 | 0.0415 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.3352 | 14,129 | 0.0624 | 0.1491 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 0.6945 | 24,255 | 0.0402 | 0.0604 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.4962 | 9,200 | 0.0966 | 0.2263 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 0.8465 | 14,999 | 0.0649 | 0.0930 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.6663 | 5,395 | 0.1751 | 0.3217 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 0.9255 | 8,867 | 0.1124 | 0.1428 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.8071 | 3,131 | 0.3171 | 0.4658 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 0.9640 | 5,148 | 0.1926 | 0.2313 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.9079 | 1,985 | 0.5030 | 0.6511 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 0.9620 | 2,850 | 0.3512 | 0.3786 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9697 | 1,325 | 0.7548 | 0.8606 |
| RaBitQ FP16 | nprobe=164, k_factor=16 | 10 | 0.9605 | 2,245 | 0.4447 | 0.4690 |
| RaBitQ FP16 | nprobe=164, k_factor=16 | 100 | 0.9781 | 1,128 | 0.8835 | 0.9746 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.2120 | 79,866 | 0.0122 | 0.0166 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.1278 | 45,516 | 0.0198 | 0.0571 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 0.3250 | 64,369 | 0.0153 | 0.0199 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.2169 | 35,116 | 0.0260 | 0.0660 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 0.5020 | 48,709 | 0.0200 | 0.0270 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.3352 | 24,984 | 0.0349 | 0.0806 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 0.6815 | 33,093 | 0.0293 | 0.0412 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.4955 | 15,797 | 0.0599 | 0.1186 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 0.8105 | 20,371 | 0.0481 | 0.0625 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.6629 | 9,795 | 0.0976 | 0.1497 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 0.8660 | 11,370 | 0.0865 | 0.1061 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.8007 | 5,989 | 0.1640 | 0.2202 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 0.8745 | 6,051 | 0.1642 | 0.1949 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.8782 | 3,766 | 0.2642 | 0.3270 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 0.8380 | 3,166 | 0.3165 | 0.3324 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.8823 | 2,318 | 0.4315 | 0.4779 |
| RaBitQ FP32 | nprobe=164, k_factor=4 | 10 | 0.8310 | 2,458 | 0.4068 | 0.4225 |
| RaBitQ FP32 | nprobe=164, k_factor=4 | 100 | 0.8743 | 1,880 | 0.5318 | 0.5611 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.2120 | 67,723 | 0.0139 | 0.0271 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.1278 | 22,580 | 0.0415 | 0.0949 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 0.3250 | 51,854 | 0.0180 | 0.0327 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.2169 | 18,583 | 0.0493 | 0.1177 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 0.5025 | 37,233 | 0.0251 | 0.0420 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.3352 | 13,953 | 0.0630 | 0.1545 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 0.6945 | 24,144 | 0.0405 | 0.0575 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.4962 | 8,998 | 0.0981 | 0.2390 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 0.8465 | 14,929 | 0.0654 | 0.0933 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.6663 | 5,182 | 0.1804 | 0.3401 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 0.9255 | 8,841 | 0.1128 | 0.1425 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8071 | 3,004 | 0.3313 | 0.4843 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 0.9640 | 5,118 | 0.1934 | 0.2352 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9079 | 1,943 | 0.5140 | 0.6589 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 0.9620 | 2,848 | 0.3512 | 0.3773 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9697 | 1,319 | 0.7560 | 0.8636 |
| RaBitQ FP32 | nprobe=164, k_factor=16 | 10 | 0.9605 | 2,243 | 0.4451 | 0.4681 |
| RaBitQ FP32 | nprobe=164, k_factor=16 | 100 | 0.9781 | 1,121 | 0.8903 | 0.9803 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.2120 | 81,693 | 0.0120 | 0.0155 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.1278 | 65,374 | 0.0144 | 0.0271 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.3245 | 74,252 | 0.0134 | 0.0193 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.2169 | 55,568 | 0.0167 | 0.0345 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.5005 | 68,155 | 0.0145 | 0.0186 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.3351 | 43,973 | 0.0207 | 0.0419 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.6730 | 60,971 | 0.0162 | 0.0201 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.4948 | 31,408 | 0.0312 | 0.0473 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.7820 | 51,057 | 0.0193 | 0.0246 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.6573 | 23,282 | 0.0435 | 0.0561 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.8255 | 39,282 | 0.0252 | 0.0304 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.7931 | 18,472 | 0.0540 | 0.0637 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.8430 | 28,757 | 0.0345 | 0.0428 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.8794 | 14,486 | 0.0689 | 0.0793 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.8420 | 19,886 | 0.0503 | 0.0561 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.9183 | 11,035 | 0.0907 | 0.0988 |
| PQ FP32 | nprobe=164, k_factor=4 | 10 | 0.8410 | 16,499 | 0.0604 | 0.0655 |
| PQ FP32 | nprobe=164, k_factor=4 | 100 | 0.9227 | 9,599 | 0.1040 | 0.1120 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.2120 | 78,852 | 0.0122 | 0.0190 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.1278 | 57,003 | 0.0167 | 0.0293 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 0.3250 | 69,409 | 0.0135 | 0.0213 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.2169 | 48,711 | 0.0192 | 0.0388 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 0.5025 | 58,280 | 0.0163 | 0.0245 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.3352 | 38,977 | 0.0230 | 0.0570 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 0.6945 | 46,071 | 0.0218 | 0.0279 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.4961 | 25,935 | 0.0340 | 0.0968 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 0.8450 | 37,739 | 0.0262 | 0.0328 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.6652 | 14,504 | 0.0635 | 0.1261 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 0.9265 | 29,340 | 0.0340 | 0.0399 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8008 | 7,908 | 0.1156 | 0.3740 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 0.9610 | 21,953 | 0.0455 | 0.0536 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.8988 | 7,467 | 0.1330 | 0.1524 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 0.9655 | 15,724 | 0.0638 | 0.0690 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9566 | 6,003 | 0.1658 | 0.1835 |
| PQ FP32 | nprobe=164, k_factor=16 | 10 | 0.9650 | 13,317 | 0.0748 | 0.0803 |
| PQ FP32 | nprobe=164, k_factor=16 | 100 | 0.9651 | 5,412 | 0.1864 | 0.1986 |
| IVFFlat | nprobe=1 | 10 | 0.2120 | 103,144 | 0.0093 | 0.0176 |
| IVFFlat | nprobe=1 | 100 | 0.1278 | 88,535 | 0.0105 | 0.0220 |
| IVFFlat | nprobe=2 | 10 | 0.3250 | 90,161 | 0.0104 | 0.0198 |
| IVFFlat | nprobe=2 | 100 | 0.2169 | 71,912 | 0.0127 | 0.0290 |
| IVFFlat | nprobe=4 | 10 | 0.5025 | 74,294 | 0.0122 | 0.0263 |
| IVFFlat | nprobe=4 | 100 | 0.3352 | 54,870 | 0.0160 | 0.0395 |
| IVFFlat | nprobe=8 | 10 | 0.6950 | 52,581 | 0.0171 | 0.0427 |
| IVFFlat | nprobe=8 | 100 | 0.4962 | 36,582 | 0.0250 | 0.0556 |
| IVFFlat | nprobe=16 | 10 | 0.8485 | 30,150 | 0.0294 | 0.0775 |
| IVFFlat | nprobe=16 | 100 | 0.6673 | 22,223 | 0.0408 | 0.0967 |
| IVFFlat | nprobe=32 | 10 | 0.9385 | 13,554 | 0.0671 | 0.1670 |
| IVFFlat | nprobe=32 | 100 | 0.8141 | 11,404 | 0.0804 | 0.1751 |
| IVFFlat | nprobe=64 | 10 | 0.9865 | 5,954 | 0.1634 | 0.3003 |
| IVFFlat | nprobe=64 | 100 | 0.9203 | 5,463 | 0.1776 | 0.3157 |
| IVFFlat | nprobe=128 | 10 | 1.0000 | 2,619 | 0.3818 | 0.4726 |
| IVFFlat | nprobe=128 | 100 | 0.9884 | 2,517 | 0.4001 | 0.4856 |
| IVFFlat | nprobe=164 | 10 | 1.0000 | 1,858 | 0.5382 | 0.5474 |
| IVFFlat | nprobe=164 | 100 | 1.0000 | 1,804 | 0.5536 | 0.5746 |
| HNSWFlat | efSearch=16 | 10 | 0.9090 | 65,194 | 0.0150 | 0.0201 |
| HNSWFlat | efSearch=16 | 100 | 0.6758 | 31,366 | 0.0314 | 0.0413 |
| HNSWFlat | efSearch=64 | 10 | 0.9915 | 23,837 | 0.0418 | 0.0499 |
| HNSWFlat | efSearch=64 | 100 | 0.9482 | 16,901 | 0.0592 | 0.0672 |
| HNSWFlat | efSearch=256 | 10 | 0.9995 | 5,668 | 0.1772 | 0.1942 |
| HNSWFlat | efSearch=256 | 100 | 0.9969 | 5,315 | 0.1898 | 0.2045 |
| HNSWFlat | efSearch=1024 | 10 | 1.0000 | 786 | 1.2719 | 1.3791 |
| HNSWFlat | efSearch=1024 | 100 | 0.9994 | 780 | 1.2847 | 1.3411 |
| USearch FP16 | expansion_search=16 | 10 | 0.9085 | 37,967 | 0.0259 | 0.0342 |
| USearch FP16 | expansion_search=16 | 100 | 0.9787 | 10,846 | 0.0932 | 0.1062 |
| USearch FP16 | expansion_search=64 | 10 | 0.9875 | 15,386 | 0.0659 | 0.0745 |
| USearch FP16 | expansion_search=64 | 100 | 0.9787 | 10,858 | 0.0928 | 0.1064 |
| USearch FP16 | expansion_search=256 | 10 | 0.9980 | 5,073 | 0.1999 | 0.2270 |
| USearch FP16 | expansion_search=256 | 100 | 0.9971 | 5,055 | 0.2010 | 0.2284 |
| USearch FP16 | expansion_search=1024 | 10 | 0.9995 | 1,535 | 0.6519 | 0.7340 |
| USearch FP16 | expansion_search=1024 | 100 | 0.9997 | 1,533 | 0.6545 | 0.7374 |
| FlatIP | exhaustive | 10 | 1.0000 | 2,055 | 0.4854 | 0.4971 |
| FlatIP | exhaustive | 100 | 1.0000 | 1,961 | 0.5105 | 0.5241 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.2065 | 74,889 | 0.0132 | 0.0170 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.1272 | 56,675 | 0.0167 | 0.0276 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.3115 | 63,982 | 0.0155 | 0.0187 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.2162 | 44,834 | 0.0217 | 0.0319 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.3775 | 55,940 | 0.0176 | 0.0222 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.2771 | 38,294 | 0.0254 | 0.0368 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.4410 | 49,990 | 0.0197 | 0.0248 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.3319 | 33,866 | 0.0291 | 0.0408 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.5075 | 41,042 | 0.0241 | 0.0298 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.4136 | 27,956 | 0.0350 | 0.0455 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.5525 | 34,676 | 0.0284 | 0.0339 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.4698 | 23,799 | 0.0411 | 0.0577 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.5980 | 26,569 | 0.0369 | 0.0462 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.5451 | 18,733 | 0.0523 | 0.0705 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.6105 | 21,444 | 0.0459 | 0.0560 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.5844 | 15,480 | 0.0633 | 0.0820 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.6190 | 15,348 | 0.0638 | 0.0806 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.6208 | 11,560 | 0.0845 | 0.1131 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.6215 | 11,893 | 0.0831 | 0.1007 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.6362 | 9,308 | 0.1067 | 0.1345 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.6175 | 8,190 | 0.1205 | 0.1441 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.6471 | 6,745 | 0.1467 | 0.1786 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.6120 | 6,252 | 0.1590 | 0.1848 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.6409 | 5,317 | 0.1871 | 0.2201 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.5965 | 4,284 | 0.2324 | 0.2560 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.6254 | 3,779 | 0.2627 | 0.2927 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.5870 | 3,244 | 0.3089 | 0.3252 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.6074 | 2,932 | 0.3425 | 0.3617 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=1 | 10 | 0.5845 | 2,513 | 0.3980 | 0.4042 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=1 | 100 | 0.5969 | 2,306 | 0.4343 | 0.4440 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.2110 | 69,883 | 0.0140 | 0.0185 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.1272 | 42,892 | 0.0215 | 0.0475 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 0.3310 | 58,059 | 0.0170 | 0.0217 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.2175 | 33,503 | 0.0269 | 0.0648 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 0.4195 | 50,363 | 0.0195 | 0.0250 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.2802 | 27,961 | 0.0320 | 0.0702 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 0.4965 | 44,750 | 0.0219 | 0.0282 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.3377 | 24,264 | 0.0372 | 0.0780 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 0.6080 | 36,396 | 0.0270 | 0.0348 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.4269 | 19,163 | 0.0480 | 0.0976 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 0.6860 | 30,877 | 0.0317 | 0.0411 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.4932 | 15,719 | 0.0612 | 0.1081 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 0.7675 | 23,826 | 0.0411 | 0.0534 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.5821 | 11,963 | 0.0808 | 0.1396 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 0.8060 | 19,309 | 0.0507 | 0.0672 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.6357 | 9,763 | 0.0983 | 0.1543 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 0.8565 | 14,007 | 0.0705 | 0.0883 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.7128 | 7,251 | 0.1337 | 0.2076 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 0.8790 | 10,998 | 0.0897 | 0.1095 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.7601 | 5,901 | 0.1649 | 0.2286 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 0.9000 | 7,723 | 0.1281 | 0.1533 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.8122 | 4,433 | 0.2233 | 0.2991 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 0.9065 | 5,948 | 0.1670 | 0.1945 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.8347 | 3,639 | 0.2717 | 0.3479 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 0.9045 | 4,121 | 0.2419 | 0.2652 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.8569 | 2,751 | 0.3642 | 0.4279 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 0.9005 | 3,146 | 0.3186 | 0.3365 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.8627 | 2,230 | 0.4467 | 0.5114 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=4 | 10 | 0.8980 | 2,447 | 0.4089 | 0.4166 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=4 | 100 | 0.8624 | 1,814 | 0.5499 | 0.5946 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.2110 | 60,099 | 0.0158 | 0.0271 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.1272 | 21,753 | 0.0437 | 0.0818 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 0.3325 | 47,832 | 0.0198 | 0.0340 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.2175 | 18,088 | 0.0504 | 0.1198 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 0.4220 | 40,356 | 0.0232 | 0.0372 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.2803 | 15,523 | 0.0577 | 0.1353 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 0.5025 | 35,053 | 0.0272 | 0.0423 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.3386 | 13,759 | 0.0650 | 0.1485 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 0.6160 | 27,695 | 0.0349 | 0.0527 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.4298 | 11,115 | 0.0800 | 0.2100 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 0.7000 | 23,015 | 0.0425 | 0.0675 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.5010 | 9,171 | 0.0987 | 0.2345 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 0.7935 | 17,616 | 0.0547 | 0.0826 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.5990 | 6,784 | 0.1366 | 0.2857 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 0.8415 | 14,377 | 0.0674 | 0.0960 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.6594 | 5,340 | 0.1773 | 0.3224 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 0.9000 | 10,659 | 0.0916 | 0.1317 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.7316 | 3,876 | 0.2529 | 0.4321 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 0.9265 | 8,551 | 0.1162 | 0.1497 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.7713 | 3,152 | 0.3131 | 0.4583 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 0.9555 | 6,234 | 0.1586 | 0.2031 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.8256 | 2,366 | 0.4169 | 0.5979 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 0.9635 | 4,955 | 0.1999 | 0.2403 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.8550 | 1,985 | 0.4986 | 0.6539 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 0.9690 | 3,568 | 0.2788 | 0.3137 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.8894 | 1,554 | 0.6390 | 0.7922 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 0.9675 | 2,795 | 0.3583 | 0.3896 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9049 | 1,314 | 0.7584 | 0.8802 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=16 | 10 | 0.9675 | 2,215 | 0.4519 | 0.4711 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=16 | 100 | 0.9102 | 1,124 | 0.8860 | 1.0106 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.2110 | 38,849 | 0.0239 | 0.0514 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 0.3330 | 30,696 | 0.0293 | 0.0792 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 0.4225 | 25,783 | 0.0347 | 0.0863 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 0.5035 | 22,362 | 0.0397 | 0.0923 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 0.6175 | 17,680 | 0.0502 | 0.1086 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 0.7030 | 14,180 | 0.0640 | 0.1370 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 0.7965 | 10,455 | 0.0926 | 0.1701 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 0.8435 | 8,288 | 0.1170 | 0.1948 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 0.9035 | 6,165 | 0.1560 | 0.2514 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 0.9315 | 4,968 | 0.1986 | 0.2951 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 0.9620 | 3,723 | 0.2644 | 0.3665 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 0.9725 | 3,060 | 0.3246 | 0.4184 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 0.9845 | 2,351 | 0.4232 | 0.5146 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 0.9855 | 1,932 | 0.5149 | 0.5866 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=64 | 10 | 0.9845 | 1,597 | 0.6250 | 0.7022 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=128 | 10 | 0.9875 | 1,471 | 0.6786 | 0.7876 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=128 | 10 | 0.9865 | 1,242 | 0.8014 | 0.9151 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=256 | 10 | 0.9880 | 1,038 | 0.9580 | 1.1075 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=256 | 10 | 0.9880 | 894 | 1.1182 | 1.2404 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=512 | 10 | 0.9885 | 706 | 1.4170 | 1.5958 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=512 | 10 | 0.9880 | 612 | 1.6332 | 1.7684 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1024 | 10 | 0.9885 | 479 | 2.0881 | 2.3467 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=1024 | 10 | 0.9885 | 407 | 2.4593 | 2.6239 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=2048 | 10 | 0.9995 | 341 | 2.9738 | 3.3676 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=2048 | 10 | 0.9885 | 276 | 3.6178 | 3.7358 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=32 | 100 | 0.9140 | 792 | 1.2612 | 1.4003 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=64 | 100 | 0.9167 | 535 | 1.8669 | 2.0161 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=128 | 100 | 0.9213 | 357 | 2.8017 | 2.9593 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=256 | 100 | 0.9332 | 246 | 4.0537 | 4.2474 |
| RaBitQ FP16, rotated | nprobe=164, k_factor=268 | 100 | 0.9999 | 241 | 4.1470 | 4.3175 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.1405 | 32,882 | 0.0302 | 0.0347 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.0583 | 30,518 | 0.0324 | 0.0386 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.2345 | 30,466 | 0.0327 | 0.0366 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.1069 | 27,814 | 0.0355 | 0.0404 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.2955 | 28,484 | 0.0349 | 0.0400 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.1525 | 25,517 | 0.0386 | 0.0454 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.3500 | 26,840 | 0.0371 | 0.0406 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.1916 | 23,757 | 0.0414 | 0.0483 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.4190 | 24,041 | 0.0414 | 0.0462 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.2573 | 20,875 | 0.0475 | 0.0544 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.4690 | 21,888 | 0.0456 | 0.0490 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.3085 | 18,682 | 0.0531 | 0.0596 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.5235 | 18,465 | 0.0540 | 0.0580 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.3882 | 15,643 | 0.0638 | 0.0701 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.5505 | 15,951 | 0.0625 | 0.0677 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.4397 | 13,579 | 0.0734 | 0.0795 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.5860 | 12,599 | 0.0792 | 0.0845 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.5143 | 10,846 | 0.0917 | 0.0993 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.6020 | 10,394 | 0.0959 | 0.1017 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.5608 | 9,028 | 0.1102 | 0.1201 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.6180 | 7,710 | 0.1294 | 0.1360 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.6121 | 6,841 | 0.1454 | 0.1544 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.6260 | 6,164 | 0.1620 | 0.1680 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.6356 | 5,530 | 0.1805 | 0.1903 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.6280 | 4,391 | 0.2277 | 0.2350 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.6617 | 4,019 | 0.2483 | 0.2621 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.6290 | 3,475 | 0.2881 | 0.2952 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.6727 | 3,216 | 0.3107 | 0.3244 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.6250 | 2,392 | 0.4130 | 0.5454 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.6813 | 2,288 | 0.4375 | 0.4519 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.6245 | 1,876 | 0.5347 | 0.5456 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.6816 | 1,783 | 0.5617 | 0.5767 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.6215 | 1,533 | 0.6541 | 0.6658 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.6777 | 1,466 | 0.6840 | 0.6998 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.6075 | 991 | 1.0134 | 1.0289 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.6605 | 959 | 1.0466 | 1.0667 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.5885 | 509 | 1.9749 | 2.0017 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.6224 | 500 | 2.0109 | 2.0475 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=1 | 10 | 0.5875 | 445 | 2.2594 | 2.2900 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=1 | 100 | 0.6204 | 438 | 2.2947 | 2.3313 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.1405 | 32,506 | 0.0305 | 0.0352 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.0583 | 27,136 | 0.0365 | 0.0418 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.2375 | 29,854 | 0.0333 | 0.0375 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.1069 | 24,688 | 0.0401 | 0.0460 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.3055 | 27,820 | 0.0357 | 0.0403 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.1525 | 22,736 | 0.0432 | 0.0514 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.3705 | 26,125 | 0.0381 | 0.0422 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.1918 | 21,193 | 0.0463 | 0.0572 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.4540 | 23,213 | 0.0428 | 0.0476 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.2576 | 18,605 | 0.0529 | 0.0676 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.5200 | 21,024 | 0.0473 | 0.0520 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.3096 | 16,519 | 0.0589 | 0.0788 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 0.6070 | 17,704 | 0.0563 | 0.0605 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.3920 | 13,596 | 0.0715 | 0.0921 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 0.6540 | 15,275 | 0.0652 | 0.0700 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.4500 | 11,485 | 0.0846 | 0.1098 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 0.7265 | 12,035 | 0.0828 | 0.0884 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.5349 | 8,933 | 0.1107 | 0.1321 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 0.7735 | 9,971 | 0.0999 | 0.1063 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.5877 | 7,349 | 0.1356 | 0.1560 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 0.8220 | 7,433 | 0.1342 | 0.1409 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.6506 | 5,575 | 0.1788 | 0.2014 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 0.8480 | 5,955 | 0.1675 | 0.1761 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.6905 | 4,530 | 0.2201 | 0.2417 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 0.8745 | 4,270 | 0.2339 | 0.2441 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.7441 | 3,373 | 0.2960 | 0.3200 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 0.8860 | 3,385 | 0.2948 | 0.3193 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.7752 | 2,743 | 0.3642 | 0.3900 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 0.8985 | 2,386 | 0.4199 | 0.4297 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.8165 | 2,002 | 0.5000 | 0.5276 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 0.9085 | 1,845 | 0.5427 | 0.5575 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.8400 | 1,586 | 0.6299 | 0.6609 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 0.9095 | 1,512 | 0.6634 | 0.6778 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.8538 | 1,322 | 0.7565 | 0.7872 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 0.9085 | 981 | 1.0229 | 1.0402 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.8744 | 888 | 1.1280 | 1.1603 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 0.8985 | 507 | 1.9845 | 2.0103 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.8778 | 477 | 2.1064 | 2.1529 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=4 | 10 | 0.8960 | 443 | 2.2705 | 2.3109 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=4 | 100 | 0.8771 | 420 | 2.3925 | 2.4513 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.1405 | 31,031 | 0.0320 | 0.0357 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.0583 | 17,337 | 0.0576 | 0.0666 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.2375 | 28,332 | 0.0350 | 0.0390 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.1069 | 16,264 | 0.0613 | 0.0709 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.3055 | 26,141 | 0.0377 | 0.0439 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.1525 | 15,229 | 0.0649 | 0.0784 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.3705 | 24,551 | 0.0403 | 0.0471 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.1918 | 14,378 | 0.0687 | 0.0824 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.4555 | 21,590 | 0.0458 | 0.0538 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.2576 | 12,989 | 0.0753 | 0.0967 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.5215 | 19,335 | 0.0510 | 0.0609 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.3096 | 11,662 | 0.0833 | 0.1159 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 0.6125 | 16,000 | 0.0621 | 0.0705 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.3920 | 9,851 | 0.0982 | 0.1302 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 0.6620 | 13,624 | 0.0731 | 0.0820 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.4503 | 8,465 | 0.1145 | 0.1498 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 0.7440 | 10,709 | 0.0930 | 0.1024 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.5370 | 6,740 | 0.1450 | 0.1936 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 0.7955 | 8,884 | 0.1119 | 0.1209 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.5948 | 5,551 | 0.1741 | 0.2445 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 0.8530 | 6,685 | 0.1488 | 0.1610 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.6713 | 4,097 | 0.2419 | 0.3109 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 0.8865 | 5,377 | 0.1855 | 0.1987 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.7149 | 3,300 | 0.3024 | 0.3675 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 0.9180 | 3,923 | 0.2542 | 0.2699 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.7641 | 2,423 | 0.4120 | 0.4771 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 0.9340 | 3,129 | 0.3193 | 0.3329 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.7844 | 1,963 | 0.5096 | 0.5740 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 0.9535 | 2,242 | 0.4462 | 0.4623 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.8259 | 1,473 | 0.6771 | 0.7386 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 0.9665 | 1,750 | 0.5716 | 0.5905 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.8522 | 1,195 | 0.8362 | 0.8891 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 0.9705 | 1,441 | 0.6944 | 0.7224 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.8685 | 1,019 | 0.9807 | 1.0298 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 0.9775 | 948 | 1.0579 | 1.0798 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9001 | 718 | 1.3952 | 1.4542 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 0.9745 | 496 | 2.0274 | 2.0618 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9182 | 412 | 2.4343 | 2.5023 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=16 | 10 | 0.9745 | 435 | 2.3136 | 2.3517 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=16 | 100 | 0.9189 | 367 | 2.7358 | 2.8082 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.1405 | 25,345 | 0.0392 | 0.0439 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.2375 | 23,397 | 0.0424 | 0.0487 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.3055 | 21,729 | 0.0454 | 0.0536 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.3705 | 20,325 | 0.0485 | 0.0570 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.4555 | 17,985 | 0.0544 | 0.0685 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.5220 | 15,965 | 0.0610 | 0.0830 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 0.6130 | 13,206 | 0.0735 | 0.0935 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 0.6635 | 11,255 | 0.0863 | 0.1131 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 0.7460 | 8,663 | 0.1127 | 0.1494 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 0.7980 | 6,986 | 0.1398 | 0.1738 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 0.8550 | 5,149 | 0.1945 | 0.2221 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 0.8885 | 4,163 | 0.2403 | 0.2672 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 0.9205 | 3,098 | 0.3217 | 0.3559 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 0.9395 | 2,514 | 0.3977 | 0.4259 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 0.9595 | 1,860 | 0.5373 | 0.5698 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 0.9730 | 1,483 | 0.6728 | 0.7119 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 0.9780 | 1,246 | 0.8036 | 0.8406 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 0.9865 | 848 | 1.1817 | 1.2236 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 0.9880 | 463 | 2.1711 | 2.2165 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=64 | 10 | 0.9880 | 408 | 2.4617 | 2.5303 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=128 | 10 | 0.9905 | 426 | 2.3540 | 2.4181 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=128 | 10 | 0.9905 | 380 | 2.6434 | 2.7102 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=32 | 100 | 0.9225 | 321 | 3.1283 | 3.2125 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=64 | 100 | 0.9263 | 265 | 3.7825 | 3.8619 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=128 | 100 | 0.9292 | 211 | 4.7548 | 4.8249 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=256 | 100 | 0.9411 | 164 | 6.1115 | 6.2254 |
| RaBitQ FP16, matched bytes | nprobe=1178, k_factor=268 | 100 | 0.9999 | 161 | 6.2070 | 6.2763 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=10 | 10 | 0.4470 | 137,412 | 0.0073 | 0.0081 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=40 | 10 | 0.4930 | 119,575 | 0.0083 | 0.0098 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=160 | 10 | 0.4935 | 120,488 | 0.0082 | 0.0103 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=640 | 10 | 0.4935 | 121,139 | 0.0081 | 0.0103 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=100 | 100 | 0.3009 | 105,366 | 0.0092 | 0.0126 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=400 | 100 | 0.3009 | 105,230 | 0.0092 | 0.0133 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=1600 | 100 | 0.3009 | 105,466 | 0.0092 | 0.0132 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=6400 | 100 | 0.3009 | 104,579 | 0.0092 | 0.0133 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=10 | 10 | 0.6685 | 120,366 | 0.0083 | 0.0093 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=40 | 10 | 0.8700 | 102,923 | 0.0096 | 0.0112 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=160 | 10 | 0.8830 | 77,380 | 0.0128 | 0.0172 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=640 | 10 | 0.8835 | 76,133 | 0.0128 | 0.0162 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=100 | 100 | 0.6460 | 71,262 | 0.0140 | 0.0166 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=400 | 100 | 0.6810 | 61,470 | 0.0160 | 0.0198 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=1600 | 100 | 0.6810 | 61,615 | 0.0159 | 0.0197 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=6400 | 100 | 0.6810 | 61,358 | 0.0160 | 0.0194 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=10 | 10 | 0.7150 | 82,590 | 0.0120 | 0.0158 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=40 | 10 | 0.9645 | 71,802 | 0.0138 | 0.0163 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=160 | 10 | 0.9890 | 52,679 | 0.0187 | 0.0234 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=640 | 10 | 0.9900 | 29,909 | 0.0330 | 0.0426 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=100 | 100 | 0.7775 | 52,642 | 0.0189 | 0.0227 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=400 | 100 | 0.9226 | 33,378 | 0.0299 | 0.0354 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=1600 | 100 | 0.9316 | 24,821 | 0.0390 | 0.0595 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=6400 | 100 | 0.9316 | 24,966 | 0.0391 | 0.0503 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=10 | 10 | 0.7160 | 31,709 | 0.0310 | 0.0388 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=40 | 10 | 0.9720 | 29,824 | 0.0329 | 0.0416 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=160 | 10 | 0.9975 | 25,281 | 0.0389 | 0.0490 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=640 | 10 | 0.9980 | 16,860 | 0.0592 | 0.0741 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=100 | 100 | 0.7857 | 25,585 | 0.0385 | 0.0475 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=400 | 100 | 0.9571 | 18,861 | 0.0526 | 0.0632 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=1600 | 100 | 0.9651 | 9,792 | 0.1005 | 0.1351 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=6400 | 100 | 0.9656 | 3,552 | 0.2644 | 0.4950 |
| ScaNN tree-AH | leaves_to_search=164, pre_reorder_num_neighbors=10 | 10 | 0.7165 | 12,846 | 0.0779 | 0.0839 |
| ScaNN tree-AH | leaves_to_search=164, pre_reorder_num_neighbors=40 | 10 | 0.9725 | 12,456 | 0.0802 | 0.0871 |
| ScaNN tree-AH | leaves_to_search=164, pre_reorder_num_neighbors=160 | 10 | 0.9990 | 11,539 | 0.0864 | 0.0931 |
| ScaNN tree-AH | leaves_to_search=164, pre_reorder_num_neighbors=640 | 10 | 0.9995 | 9,203 | 0.1084 | 0.1239 |
| ScaNN tree-AH | leaves_to_search=164, pre_reorder_num_neighbors=100 | 100 | 0.7883 | 11,668 | 0.0857 | 0.0921 |
| ScaNN tree-AH | leaves_to_search=164, pre_reorder_num_neighbors=400 | 100 | 0.9819 | 9,885 | 0.1008 | 0.1134 |
| ScaNN tree-AH | leaves_to_search=164, pre_reorder_num_neighbors=1600 | 100 | 0.9923 | 6,338 | 0.1560 | 0.1902 |
| ScaNN tree-AH | leaves_to_search=164, pre_reorder_num_neighbors=6400 | 100 | 0.9936 | 2,133 | 0.4673 | 0.6759 |

## GloVe-200

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 0.9975 | 1,898 | 0.5192 | 0.7181 |
| Hinny | auto | 100 | 0.9971 | 1,036 | 0.9729 | 1.4136 |
| Hinny | nprobe=1 | 10 | 0.0380 | 39,245 | 0.0247 | 0.0354 |
| Hinny | nprobe=1 | 100 | 0.0278 | 13,418 | 0.0721 | 0.0915 |
| Hinny | nprobe=2 | 10 | 0.0645 | 32,079 | 0.0302 | 0.0399 |
| Hinny | nprobe=2 | 100 | 0.0483 | 11,502 | 0.0842 | 0.1029 |
| Hinny | nprobe=3 | 10 | 0.0870 | 27,857 | 0.0352 | 0.0465 |
| Hinny | nprobe=3 | 100 | 0.0680 | 10,206 | 0.0970 | 0.1157 |
| Hinny | nprobe=4 | 10 | 0.1155 | 24,592 | 0.0399 | 0.0618 |
| Hinny | nprobe=4 | 100 | 0.0930 | 9,232 | 0.1063 | 0.1454 |
| Hinny | nprobe=6 | 10 | 0.1965 | 20,494 | 0.0480 | 0.0709 |
| Hinny | nprobe=6 | 100 | 0.1563 | 7,875 | 0.1246 | 0.1689 |
| Hinny | nprobe=8 | 10 | 0.2380 | 18,070 | 0.0544 | 0.0776 |
| Hinny | nprobe=8 | 100 | 0.1928 | 7,027 | 0.1415 | 0.1822 |
| Hinny | nprobe=12 | 10 | 0.3195 | 15,260 | 0.0655 | 0.0913 |
| Hinny | nprobe=12 | 100 | 0.2593 | 6,027 | 0.1670 | 0.2061 |
| Hinny | nprobe=16 | 10 | 0.3900 | 13,489 | 0.0748 | 0.1025 |
| Hinny | nprobe=16 | 100 | 0.3165 | 5,383 | 0.1894 | 0.2310 |
| Hinny | nprobe=24 | 10 | 0.4785 | 11,280 | 0.0907 | 0.1243 |
| Hinny | nprobe=24 | 100 | 0.3954 | 4,560 | 0.2237 | 0.2771 |
| Hinny | nprobe=32 | 10 | 0.5420 | 9,812 | 0.1038 | 0.1422 |
| Hinny | nprobe=32 | 100 | 0.4496 | 4,015 | 0.2563 | 0.3169 |
| Hinny | nprobe=48 | 10 | 0.6390 | 7,954 | 0.1261 | 0.1779 |
| Hinny | nprobe=48 | 100 | 0.5477 | 3,329 | 0.3099 | 0.3883 |
| Hinny | nprobe=64 | 10 | 0.7005 | 6,763 | 0.1477 | 0.2118 |
| Hinny | nprobe=64 | 100 | 0.6189 | 2,857 | 0.3632 | 0.4714 |
| Hinny | nprobe=96 | 10 | 0.8055 | 4,552 | 0.2179 | 0.3197 |
| Hinny | nprobe=96 | 100 | 0.7222 | 2,085 | 0.4931 | 0.7057 |
| Hinny | nprobe=128 | 10 | 0.8585 | 4,342 | 0.2291 | 0.3236 |
| Hinny | nprobe=128 | 100 | 0.7922 | 1,974 | 0.5213 | 0.6975 |
| Hinny | nprobe=192 | 10 | 0.9310 | 3,248 | 0.3055 | 0.4328 |
| Hinny | nprobe=192 | 100 | 0.8858 | 1,570 | 0.6562 | 0.9119 |
| Hinny | nprobe=256 | 10 | 0.9610 | 2,630 | 0.3772 | 0.5309 |
| Hinny | nprobe=256 | 100 | 0.9459 | 1,324 | 0.7730 | 1.0870 |
| Hinny | nprobe=320 | 10 | 0.9835 | 2,188 | 0.4513 | 0.6521 |
| Hinny | nprobe=320 | 100 | 0.9809 | 1,153 | 0.8792 | 1.2701 |
| Hinny | nprobe=447 | 10 | 0.9995 | 1,684 | 0.5822 | 0.7848 |
| Hinny | nprobe=447 | 100 | 0.9996 | 960 | 1.0565 | 1.4900 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.3025 | 36,805 | 0.0270 | 0.0331 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.2406 | 13,597 | 0.0760 | 0.1039 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 0.4140 | 29,640 | 0.0340 | 0.0402 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.3268 | 10,267 | 0.0990 | 0.1242 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 0.4910 | 22,182 | 0.0453 | 0.0544 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.4254 | 7,869 | 0.1277 | 0.1553 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 0.5530 | 15,408 | 0.0654 | 0.0788 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.5108 | 6,109 | 0.1655 | 0.1945 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 0.6120 | 9,919 | 0.1020 | 0.1201 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.6064 | 4,562 | 0.2206 | 0.2596 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 0.6780 | 5,884 | 0.1727 | 0.2035 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.6851 | 3,325 | 0.3039 | 0.3497 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 0.7195 | 3,376 | 0.3030 | 0.3385 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.7494 | 2,233 | 0.4500 | 0.5122 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 0.7605 | 1,926 | 0.5304 | 0.5711 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.7973 | 1,459 | 0.6907 | 0.7609 |
| RaBitQ FP16 | nprobe=316, k_factor=4 | 10 | 0.7835 | 903 | 1.1055 | 1.1590 |
| RaBitQ FP16 | nprobe=316, k_factor=4 | 100 | 0.8210 | 775 | 1.2865 | 1.3564 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.3100 | 22,228 | 0.0450 | 0.0583 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.2407 | 7,527 | 0.1254 | 0.2351 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 0.4265 | 17,683 | 0.0571 | 0.0706 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.3276 | 4,959 | 0.2026 | 0.3000 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 0.5160 | 13,447 | 0.0742 | 0.0909 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.4294 | 3,443 | 0.3063 | 0.3737 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 0.5945 | 10,282 | 0.0975 | 0.1166 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.5217 | 2,571 | 0.4004 | 0.4621 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 0.6745 | 7,230 | 0.1388 | 0.1655 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.6320 | 2,008 | 0.5078 | 0.5642 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 0.7640 | 4,714 | 0.2152 | 0.2502 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.7359 | 1,563 | 0.6492 | 0.7213 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 0.8325 | 2,886 | 0.3519 | 0.4197 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.8313 | 1,183 | 0.8510 | 0.9465 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 0.8970 | 1,745 | 0.5820 | 0.6330 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9141 | 865 | 1.1634 | 1.2806 |
| RaBitQ FP16 | nprobe=316, k_factor=16 | 10 | 0.9370 | 857 | 1.1645 | 1.2211 |
| RaBitQ FP16 | nprobe=316, k_factor=16 | 100 | 0.9655 | 550 | 1.8137 | 1.9277 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.3025 | 35,228 | 0.0283 | 0.0346 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.2406 | 11,230 | 0.0940 | 0.1244 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 0.4140 | 28,692 | 0.0352 | 0.0410 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.3268 | 8,510 | 0.1191 | 0.1462 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 0.4910 | 21,605 | 0.0466 | 0.0552 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.4254 | 6,445 | 0.1570 | 0.1844 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 0.5530 | 15,039 | 0.0667 | 0.0804 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.5108 | 5,441 | 0.1851 | 0.2155 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 0.6120 | 9,783 | 0.1032 | 0.1233 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.6064 | 4,233 | 0.2366 | 0.2721 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 0.6780 | 5,822 | 0.1748 | 0.2054 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.6851 | 3,046 | 0.3312 | 0.3772 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 0.7195 | 3,364 | 0.3038 | 0.3402 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.7494 | 2,137 | 0.4690 | 0.5298 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 0.7605 | 1,919 | 0.5332 | 0.5751 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.7973 | 1,418 | 0.7101 | 0.7797 |
| RaBitQ FP32 | nprobe=316, k_factor=4 | 10 | 0.7835 | 901 | 1.1081 | 1.1668 |
| RaBitQ FP32 | nprobe=316, k_factor=4 | 100 | 0.8210 | 761 | 1.3107 | 1.3825 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.3100 | 19,715 | 0.0505 | 0.0636 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.2407 | 6,227 | 0.1502 | 0.3073 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 0.4265 | 16,088 | 0.0626 | 0.0754 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.3276 | 3,943 | 0.2537 | 0.3876 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 0.5160 | 12,569 | 0.0797 | 0.0968 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.4294 | 2,240 | 0.4014 | 1.5003 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 0.5945 | 9,670 | 0.1035 | 0.1240 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.5217 | 2,108 | 0.4850 | 0.5500 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 0.6745 | 6,882 | 0.1455 | 0.1727 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.6320 | 1,718 | 0.5876 | 0.6501 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 0.7640 | 4,566 | 0.2218 | 0.2572 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.7360 | 1,375 | 0.7358 | 0.7997 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 0.8325 | 2,819 | 0.3597 | 0.4023 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.8314 | 1,078 | 0.9321 | 1.0241 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 0.8970 | 1,727 | 0.5890 | 0.6394 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9142 | 809 | 1.2404 | 1.3562 |
| RaBitQ FP32 | nprobe=316, k_factor=16 | 10 | 0.9370 | 853 | 1.1695 | 1.2273 |
| RaBitQ FP32 | nprobe=316, k_factor=16 | 100 | 0.9656 | 525 | 1.9005 | 2.0112 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.2575 | 38,548 | 0.0258 | 0.0298 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.2379 | 14,367 | 0.0757 | 0.0900 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.3425 | 35,909 | 0.0279 | 0.0310 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.3176 | 11,855 | 0.0862 | 0.0961 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.3855 | 31,994 | 0.0312 | 0.0367 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.3973 | 10,926 | 0.0919 | 0.1016 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.4290 | 27,556 | 0.0364 | 0.0422 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.4564 | 9,957 | 0.1004 | 0.1108 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.4620 | 22,170 | 0.0452 | 0.0568 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.5197 | 8,755 | 0.1149 | 0.1246 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.4860 | 16,724 | 0.0610 | 0.0697 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.5634 | 7,327 | 0.1372 | 0.1500 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.4995 | 11,740 | 0.0878 | 0.0987 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.5939 | 5,884 | 0.1718 | 0.1870 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.5120 | 8,416 | 0.1226 | 0.1328 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.6163 | 4,697 | 0.2151 | 0.2318 |
| PQ FP32 | nprobe=316, k_factor=4 | 10 | 0.5200 | 5,017 | 0.1993 | 0.2054 |
| PQ FP32 | nprobe=316, k_factor=4 | 100 | 0.6294 | 3,311 | 0.3024 | 0.3215 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.3005 | 24,293 | 0.0414 | 0.0475 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.2407 | 10,083 | 0.0887 | 0.2247 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 0.4050 | 22,475 | 0.0445 | 0.0525 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.3276 | 5,848 | 0.1664 | 0.2784 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 0.4740 | 20,450 | 0.0488 | 0.0554 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.4285 | 4,162 | 0.2545 | 0.3028 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 0.5345 | 18,028 | 0.0555 | 0.0635 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.5155 | 3,522 | 0.2864 | 0.3142 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 0.5880 | 15,120 | 0.0663 | 0.0758 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.6120 | 3,279 | 0.3068 | 0.3335 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 0.6330 | 11,809 | 0.0860 | 0.0974 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.6931 | 2,954 | 0.3391 | 0.3616 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 0.6665 | 8,815 | 0.1157 | 0.1283 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.7593 | 2,593 | 0.3866 | 0.4110 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 0.6930 | 6,720 | 0.1523 | 0.1637 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.8084 | 2,202 | 0.4558 | 0.4908 |
| PQ FP32 | nprobe=316, k_factor=16 | 10 | 0.7070 | 4,299 | 0.2328 | 0.2419 |
| PQ FP32 | nprobe=316, k_factor=16 | 100 | 0.8372 | 1,768 | 0.5645 | 0.6081 |
| IVFFlat | nprobe=1 | 10 | 0.3100 | 28,443 | 0.0334 | 0.0611 |
| IVFFlat | nprobe=1 | 100 | 0.2407 | 19,992 | 0.0487 | 0.0865 |
| IVFFlat | nprobe=2 | 10 | 0.4270 | 18,918 | 0.0514 | 0.0916 |
| IVFFlat | nprobe=2 | 100 | 0.3276 | 13,873 | 0.0709 | 0.1159 |
| IVFFlat | nprobe=4 | 10 | 0.5175 | 11,198 | 0.0882 | 0.1505 |
| IVFFlat | nprobe=4 | 100 | 0.4294 | 8,945 | 0.1113 | 0.1812 |
| IVFFlat | nprobe=8 | 10 | 0.5985 | 6,420 | 0.1598 | 0.2516 |
| IVFFlat | nprobe=8 | 100 | 0.5219 | 5,520 | 0.1871 | 0.2869 |
| IVFFlat | nprobe=16 | 10 | 0.6850 | 3,464 | 0.3009 | 0.4477 |
| IVFFlat | nprobe=16 | 100 | 0.6331 | 3,165 | 0.3231 | 0.4870 |
| IVFFlat | nprobe=32 | 10 | 0.7805 | 1,841 | 0.5701 | 0.7851 |
| IVFFlat | nprobe=32 | 100 | 0.7409 | 1,746 | 0.6037 | 0.8157 |
| IVFFlat | nprobe=64 | 10 | 0.8610 | 991 | 1.0687 | 1.3072 |
| IVFFlat | nprobe=64 | 100 | 0.8435 | 961 | 1.0924 | 1.3535 |
| IVFFlat | nprobe=128 | 10 | 0.9445 | 563 | 1.9026 | 2.0522 |
| IVFFlat | nprobe=128 | 100 | 0.9375 | 553 | 1.9354 | 2.0950 |
| IVFFlat | nprobe=316 | 10 | 1.0000 | 297 | 3.3642 | 3.3923 |
| IVFFlat | nprobe=316 | 100 | 1.0000 | 294 | 3.3972 | 3.4278 |
| HNSWFlat | efSearch=16 | 10 | 0.6465 | 21,137 | 0.0452 | 0.0737 |
| HNSWFlat | efSearch=16 | 100 | 0.4207 | 14,747 | 0.0654 | 0.1079 |
| HNSWFlat | efSearch=64 | 10 | 0.8475 | 8,164 | 0.1229 | 0.1573 |
| HNSWFlat | efSearch=64 | 100 | 0.6736 | 7,013 | 0.1428 | 0.1973 |
| HNSWFlat | efSearch=256 | 10 | 0.9540 | 2,166 | 0.4746 | 0.5473 |
| HNSWFlat | efSearch=256 | 100 | 0.8706 | 2,105 | 0.4901 | 0.5612 |
| HNSWFlat | efSearch=1024 | 10 | 0.9930 | 437 | 2.3345 | 2.5773 |
| HNSWFlat | efSearch=1024 | 100 | 0.9637 | 433 | 2.3603 | 2.6233 |
| USearch FP16 | expansion_search=16 | 10 | 0.6435 | 18,074 | 0.0542 | 0.0820 |
| USearch FP16 | expansion_search=16 | 100 | 0.7488 | 4,950 | 0.2104 | 0.2570 |
| USearch FP16 | expansion_search=64 | 10 | 0.8550 | 7,130 | 0.1420 | 0.1937 |
| USearch FP16 | expansion_search=64 | 100 | 0.7488 | 4,941 | 0.2091 | 0.2562 |
| USearch FP16 | expansion_search=256 | 10 | 0.9475 | 2,160 | 0.4794 | 0.5752 |
| USearch FP16 | expansion_search=256 | 100 | 0.8676 | 2,146 | 0.4825 | 0.5826 |
| USearch FP16 | expansion_search=1024 | 10 | 0.9905 | 586 | 1.7727 | 2.1298 |
| USearch FP16 | expansion_search=1024 | 100 | 0.9648 | 585 | 1.7668 | 2.1786 |
| FlatIP | exhaustive | 10 | 1.0000 | 338 | 2.9610 | 2.9932 |
| FlatIP | exhaustive | 100 | 1.0000 | 330 | 3.0287 | 3.0837 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.2440 | 38,417 | 0.0258 | 0.0315 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.2218 | 22,354 | 0.0447 | 0.0533 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.3240 | 31,998 | 0.0312 | 0.0370 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.2890 | 18,625 | 0.0539 | 0.0652 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.3545 | 27,397 | 0.0365 | 0.0432 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.3306 | 15,353 | 0.0645 | 0.0949 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.3750 | 24,051 | 0.0416 | 0.0488 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.3547 | 14,791 | 0.0679 | 0.0802 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.3975 | 19,702 | 0.0508 | 0.0603 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.3849 | 12,724 | 0.0788 | 0.0934 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.4130 | 16,664 | 0.0603 | 0.0723 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.4035 | 11,198 | 0.0889 | 0.1048 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.4230 | 12,768 | 0.0792 | 0.0941 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.4309 | 9,077 | 0.1107 | 0.1306 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.4350 | 10,483 | 0.0960 | 0.1148 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.4486 | 7,826 | 0.1288 | 0.1511 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.4375 | 7,757 | 0.1301 | 0.1543 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.4667 | 6,104 | 0.1655 | 0.1922 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.4545 | 6,162 | 0.1651 | 0.1915 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.4775 | 5,021 | 0.2012 | 0.2315 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.4695 | 4,400 | 0.2311 | 0.2640 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.4884 | 3,768 | 0.2699 | 0.3050 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.4725 | 3,467 | 0.2950 | 0.3280 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.4934 | 3,038 | 0.3355 | 0.3744 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.4810 | 2,467 | 0.4151 | 0.4510 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.5019 | 2,229 | 0.4587 | 0.4998 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.4845 | 1,959 | 0.5205 | 0.5620 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.5052 | 1,809 | 0.5630 | 0.6033 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.4845 | 1,389 | 0.7261 | 0.7723 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.5053 | 1,290 | 0.7789 | 0.8413 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.4830 | 1,081 | 0.9240 | 0.9954 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.5043 | 1,033 | 0.9670 | 1.0577 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=1 | 10 | 0.4810 | 911 | 1.0957 | 1.1482 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=1 | 100 | 0.5046 | 871 | 1.1458 | 1.2068 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.3000 | 31,838 | 0.0313 | 0.0369 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.2406 | 12,881 | 0.0798 | 0.1075 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 0.4095 | 26,397 | 0.0381 | 0.0458 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.3267 | 9,836 | 0.1026 | 0.1291 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 0.4550 | 22,717 | 0.0443 | 0.0523 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.3857 | 8,446 | 0.1179 | 0.1465 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 0.4870 | 20,282 | 0.0494 | 0.0578 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.4250 | 7,645 | 0.1314 | 0.1600 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 0.5295 | 16,970 | 0.0588 | 0.0698 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.4754 | 6,636 | 0.1510 | 0.1820 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 0.5535 | 14,516 | 0.0691 | 0.0818 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.5095 | 5,967 | 0.1688 | 0.2013 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 0.5890 | 11,457 | 0.0882 | 0.1038 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.5663 | 5,120 | 0.1962 | 0.2307 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 0.6165 | 9,542 | 0.1060 | 0.1258 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.6039 | 4,516 | 0.2224 | 0.2557 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 0.6510 | 7,168 | 0.1407 | 0.1651 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.6492 | 3,784 | 0.2661 | 0.3186 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 0.6830 | 5,757 | 0.1766 | 0.2030 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.6841 | 3,277 | 0.3067 | 0.3597 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 0.7070 | 4,192 | 0.2431 | 0.2755 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.7249 | 2,618 | 0.3853 | 0.4476 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 0.7195 | 3,329 | 0.3068 | 0.3416 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.7499 | 2,228 | 0.4503 | 0.5139 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 0.7410 | 2,393 | 0.4277 | 0.4672 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.7816 | 1,727 | 0.5850 | 0.6465 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 0.7585 | 1,910 | 0.5340 | 0.5715 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.8001 | 1,452 | 0.6942 | 0.7586 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 0.7720 | 1,363 | 0.7397 | 0.7843 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.8154 | 1,103 | 0.9125 | 0.9678 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 0.7785 | 1,074 | 0.9317 | 0.9798 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.8221 | 900 | 1.1121 | 1.1712 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=4 | 10 | 0.7795 | 899 | 1.1098 | 1.1628 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=4 | 100 | 0.8236 | 771 | 1.2948 | 1.3618 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.3095 | 20,373 | 0.0493 | 0.0620 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.2407 | 7,323 | 0.1289 | 0.2396 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 0.4265 | 16,474 | 0.0608 | 0.0760 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.3276 | 4,822 | 0.2109 | 0.3064 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 0.4785 | 14,329 | 0.0695 | 0.0856 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.3881 | 3,888 | 0.2750 | 0.3460 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 0.5150 | 12,994 | 0.0769 | 0.0921 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.4294 | 3,395 | 0.3101 | 0.3774 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 0.5605 | 11,147 | 0.0904 | 0.1067 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.4839 | 2,851 | 0.3581 | 0.4289 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 0.5910 | 9,842 | 0.1015 | 0.1208 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.5216 | 2,541 | 0.4021 | 0.4729 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 0.6350 | 8,168 | 0.1230 | 0.1450 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.5871 | 2,194 | 0.4651 | 0.5315 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 0.6705 | 7,040 | 0.1434 | 0.1672 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.6317 | 1,988 | 0.5108 | 0.5671 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 0.7175 | 5,571 | 0.1816 | 0.2158 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.6892 | 1,710 | 0.5941 | 0.6644 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 0.7565 | 4,629 | 0.2184 | 0.2514 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.7365 | 1,543 | 0.6563 | 0.7252 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 0.8005 | 3,521 | 0.2891 | 0.3305 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.7963 | 1,319 | 0.7635 | 0.8657 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 0.8255 | 2,864 | 0.3538 | 0.3983 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.8318 | 1,177 | 0.8531 | 0.9578 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 0.8690 | 2,129 | 0.4779 | 0.5261 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.8823 | 984 | 1.0220 | 1.1325 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 0.8965 | 1,736 | 0.5853 | 0.6302 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9152 | 865 | 1.1648 | 1.2726 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 0.9190 | 1,265 | 0.7966 | 0.8451 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9462 | 709 | 1.4159 | 1.5233 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 0.9305 | 1,010 | 0.9902 | 1.0395 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9605 | 616 | 1.6260 | 1.7296 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=16 | 10 | 0.9330 | 854 | 1.1675 | 1.2228 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=16 | 100 | 0.9638 | 548 | 1.8248 | 1.9322 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.3100 | 11,138 | 0.0894 | 0.1351 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 0.4270 | 7,921 | 0.1300 | 0.1678 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 0.4805 | 6,696 | 0.1523 | 0.1903 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 0.5175 | 6,014 | 0.1684 | 0.2045 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 0.5650 | 5,161 | 0.1943 | 0.2345 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 0.5985 | 4,600 | 0.2202 | 0.2566 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 0.6465 | 4,027 | 0.2507 | 0.2874 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 0.6845 | 3,608 | 0.2796 | 0.3170 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 0.7355 | 3,017 | 0.3327 | 0.3897 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 0.7765 | 2,661 | 0.3776 | 0.4369 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 0.8250 | 2,168 | 0.4649 | 0.5398 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 0.8530 | 1,892 | 0.5280 | 0.6053 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 0.9010 | 1,498 | 0.6714 | 0.7488 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 0.9345 | 1,273 | 0.7914 | 0.8681 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 0.9650 | 996 | 1.0099 | 1.0792 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 0.9805 | 826 | 1.2114 | 1.2784 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=64 | 10 | 0.9835 | 714 | 1.3998 | 1.4730 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=128 | 10 | 0.9930 | 593 | 1.6830 | 1.7800 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=32 | 100 | 0.9882 | 404 | 2.4822 | 2.6107 |
| RaBitQ FP16, rotated | nprobe=316, k_factor=64 | 100 | 0.9962 | 276 | 3.6356 | 3.7827 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.2125 | 8,461 | 0.1177 | 0.1226 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.1245 | 7,923 | 0.1251 | 0.1369 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.2735 | 8,056 | 0.1236 | 0.1293 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.1794 | 7,377 | 0.1357 | 0.1448 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.3000 | 7,840 | 0.1271 | 0.1321 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.2162 | 7,068 | 0.1414 | 0.1506 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.3210 | 7,635 | 0.1306 | 0.1359 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.2434 | 6,830 | 0.1463 | 0.1550 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.3440 | 7,274 | 0.1371 | 0.1427 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.2806 | 6,445 | 0.1548 | 0.1649 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.3625 | 6,949 | 0.1435 | 0.1491 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.3078 | 6,137 | 0.1625 | 0.1731 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.3815 | 6,367 | 0.1568 | 0.1635 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.3438 | 5,635 | 0.1773 | 0.1872 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.3890 | 5,946 | 0.1677 | 0.1761 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.3648 | 5,239 | 0.1906 | 0.2028 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.4080 | 5,213 | 0.1913 | 0.2023 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.3957 | 4,580 | 0.2181 | 0.2307 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.4190 | 4,653 | 0.2144 | 0.2250 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.4132 | 4,144 | 0.2410 | 0.2549 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.4350 | 3,848 | 0.2594 | 0.2715 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.4356 | 3,459 | 0.2884 | 0.3077 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.4490 | 3,287 | 0.3037 | 0.3189 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.4526 | 2,992 | 0.3340 | 0.3526 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.4590 | 2,555 | 0.3908 | 0.4114 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.4707 | 2,359 | 0.4233 | 0.4460 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.4665 | 2,086 | 0.4774 | 0.5226 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.4826 | 1,973 | 0.5062 | 0.5339 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.4735 | 1,568 | 0.6369 | 0.6750 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.4964 | 1,483 | 0.6736 | 0.7128 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.4840 | 1,254 | 0.7962 | 0.8450 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.5043 | 1,195 | 0.8358 | 0.8852 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.4870 | 1,041 | 0.9586 | 1.0302 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.5088 | 999 | 0.9987 | 1.0597 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.4855 | 698 | 1.4290 | 1.5225 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.5150 | 677 | 1.4732 | 1.5661 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.4870 | 376 | 2.6547 | 2.8270 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.5173 | 370 | 2.6987 | 2.8720 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.4885 | 197 | 5.0653 | 5.3935 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.5162 | 195 | 5.1122 | 5.4450 |
| RaBitQ FP16, matched bytes | nprobe=3636, k_factor=1 | 10 | 0.4855 | 114 | 8.7238 | 9.2364 |
| RaBitQ FP16, matched bytes | nprobe=3636, k_factor=1 | 100 | 0.5129 | 114 | 8.7684 | 9.2861 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.2365 | 8,287 | 0.1204 | 0.1266 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.1246 | 7,547 | 0.1306 | 0.1519 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.3145 | 7,859 | 0.1268 | 0.1333 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.1805 | 6,871 | 0.1425 | 0.1745 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.3530 | 7,590 | 0.1313 | 0.1375 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.2188 | 6,418 | 0.1529 | 0.1864 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.3825 | 7,365 | 0.1353 | 0.1418 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.2485 | 6,042 | 0.1642 | 0.1925 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.4215 | 6,999 | 0.1426 | 0.1495 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.2919 | 5,495 | 0.1821 | 0.2075 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.4540 | 6,670 | 0.1495 | 0.1567 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.3255 | 5,104 | 0.1973 | 0.2230 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 0.4895 | 6,150 | 0.1624 | 0.1698 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.3743 | 4,563 | 0.2191 | 0.2463 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 0.5045 | 5,720 | 0.1745 | 0.1835 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.4058 | 4,173 | 0.2393 | 0.2655 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 0.5465 | 5,028 | 0.1985 | 0.2098 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.4547 | 3,625 | 0.2758 | 0.3023 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 0.5640 | 4,485 | 0.2225 | 0.2336 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.4880 | 3,246 | 0.3073 | 0.3341 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 0.6055 | 3,734 | 0.2675 | 0.2796 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.5366 | 2,771 | 0.3611 | 0.3893 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 0.6280 | 3,194 | 0.3125 | 0.3296 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.5744 | 2,402 | 0.4170 | 0.4450 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 0.6575 | 2,483 | 0.4019 | 0.4238 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.6212 | 1,942 | 0.5162 | 0.5489 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 0.6790 | 2,066 | 0.4839 | 0.5134 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.6551 | 1,662 | 0.6033 | 0.6393 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 0.7120 | 1,538 | 0.6491 | 0.6895 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.6995 | 1,273 | 0.7845 | 0.8373 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 0.7355 | 1,231 | 0.8119 | 0.8607 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.7284 | 1,054 | 0.9483 | 1.0012 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 0.7430 | 1,030 | 0.9675 | 1.0304 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.7472 | 901 | 1.1084 | 1.1726 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 0.7520 | 690 | 1.4447 | 1.5468 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.7824 | 627 | 1.5949 | 1.6858 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 0.7785 | 374 | 2.6711 | 2.8462 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.8133 | 353 | 2.8247 | 2.9906 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 0.7910 | 196 | 5.0770 | 5.4053 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.8296 | 190 | 5.2461 | 5.5283 |
| RaBitQ FP16, matched bytes | nprobe=3636, k_factor=4 | 10 | 0.7905 | 114 | 8.7349 | 9.2585 |
| RaBitQ FP16, matched bytes | nprobe=3636, k_factor=4 | 100 | 0.8325 | 112 | 8.9155 | 9.4263 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.2365 | 8,005 | 0.1237 | 0.1393 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.1246 | 6,408 | 0.1531 | 0.1822 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.3150 | 7,426 | 0.1333 | 0.1473 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.1805 | 5,777 | 0.1683 | 0.2202 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.3550 | 7,040 | 0.1422 | 0.1553 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.2188 | 5,272 | 0.1860 | 0.2463 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.3865 | 6,756 | 0.1481 | 0.1614 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.2485 | 5,024 | 0.1948 | 0.2591 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.4275 | 6,337 | 0.1578 | 0.1690 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.2920 | 4,477 | 0.2187 | 0.2876 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.4620 | 5,990 | 0.1668 | 0.1804 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.3255 | 4,054 | 0.2382 | 0.3340 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 0.5035 | 5,461 | 0.1825 | 0.1985 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.3745 | 3,454 | 0.2827 | 0.3834 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 0.5240 | 5,064 | 0.1973 | 0.2109 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.4062 | 3,028 | 0.3280 | 0.4219 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 0.5745 | 4,452 | 0.2238 | 0.2409 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.4566 | 2,502 | 0.4008 | 0.4911 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 0.5960 | 3,985 | 0.2505 | 0.2692 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.4913 | 2,188 | 0.4665 | 0.5457 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 0.6430 | 3,342 | 0.2987 | 0.3193 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.5433 | 1,818 | 0.5558 | 0.6313 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 0.6770 | 2,885 | 0.3463 | 0.3690 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.5849 | 1,569 | 0.6380 | 0.7175 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 0.7155 | 2,269 | 0.4405 | 0.4645 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.6400 | 1,308 | 0.7706 | 0.8384 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 0.7465 | 1,918 | 0.5215 | 0.5490 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.6814 | 1,142 | 0.8830 | 0.9518 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 0.7905 | 1,444 | 0.6901 | 0.7321 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.7378 | 918 | 1.0960 | 1.1757 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 0.8210 | 1,171 | 0.8524 | 0.9014 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.7775 | 778 | 1.2936 | 1.3737 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 0.8360 | 981 | 1.0158 | 1.0763 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.8054 | 679 | 1.4792 | 1.5756 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 0.8650 | 669 | 1.4904 | 1.5809 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.8615 | 502 | 1.9997 | 2.1078 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 0.9055 | 367 | 2.7198 | 2.8776 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9215 | 304 | 3.2846 | 3.4895 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 0.9380 | 194 | 5.1391 | 5.4583 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9589 | 174 | 5.7491 | 6.0859 |
| RaBitQ FP16, matched bytes | nprobe=3636, k_factor=16 | 10 | 0.9395 | 113 | 8.7936 | 9.3024 |
| RaBitQ FP16, matched bytes | nprobe=3636, k_factor=16 | 100 | 0.9676 | 105 | 9.4571 | 10.0505 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.2365 | 7,433 | 0.1325 | 0.1547 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.3150 | 6,774 | 0.1444 | 0.1765 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.3550 | 6,325 | 0.1543 | 0.1988 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.3865 | 5,942 | 0.1653 | 0.2102 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.4275 | 5,321 | 0.1836 | 0.2299 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.4625 | 4,856 | 0.2016 | 0.2492 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 0.5040 | 4,247 | 0.2388 | 0.2730 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 0.5245 | 3,824 | 0.2640 | 0.2971 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 0.5750 | 3,275 | 0.3054 | 0.3401 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 0.5980 | 2,892 | 0.3459 | 0.3884 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 0.6465 | 2,492 | 0.4016 | 0.4413 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 0.6820 | 2,172 | 0.4619 | 0.5024 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 0.7245 | 1,764 | 0.5692 | 0.6077 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 0.7590 | 1,514 | 0.6615 | 0.7046 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 0.8060 | 1,187 | 0.8421 | 0.9080 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 0.8400 | 987 | 1.0142 | 1.0713 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 0.8585 | 843 | 1.1852 | 1.2642 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 0.8920 | 597 | 1.6744 | 1.7778 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 0.9410 | 341 | 2.9290 | 3.1139 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 0.9795 | 187 | 5.3279 | 5.6090 |
| RaBitQ FP16, matched bytes | nprobe=3636, k_factor=64 | 10 | 0.9885 | 110 | 9.0238 | 9.5563 |
| RaBitQ FP16, matched bytes | nprobe=3636, k_factor=128 | 10 | 0.9975 | 107 | 9.3323 | 9.9104 |
| RaBitQ FP16, matched bytes | nprobe=3636, k_factor=32 | 100 | 0.9887 | 98 | 10.1505 | 10.6375 |
| RaBitQ FP16, matched bytes | nprobe=3636, k_factor=64 | 100 | 0.9964 | 88 | 11.3792 | 11.9293 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=10 | 10 | 0.3115 | 65,869 | 0.0150 | 0.0183 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=40 | 10 | 0.3460 | 58,559 | 0.0169 | 0.0218 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=160 | 10 | 0.3470 | 45,092 | 0.0222 | 0.0280 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=640 | 10 | 0.3470 | 36,590 | 0.0263 | 0.0467 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=100 | 100 | 0.2668 | 44,597 | 0.0221 | 0.0288 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=400 | 100 | 0.2702 | 33,727 | 0.0291 | 0.0416 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=1600 | 100 | 0.2702 | 32,662 | 0.0295 | 0.0504 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=6400 | 100 | 0.2702 | 32,653 | 0.0296 | 0.0501 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=10 | 10 | 0.4595 | 50,147 | 0.0198 | 0.0245 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=40 | 10 | 0.5425 | 43,751 | 0.0227 | 0.0280 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=160 | 10 | 0.5490 | 33,201 | 0.0297 | 0.0366 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=640 | 10 | 0.5495 | 18,161 | 0.0551 | 0.0713 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=100 | 100 | 0.4371 | 34,306 | 0.0290 | 0.0351 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=400 | 100 | 0.4607 | 21,568 | 0.0462 | 0.0574 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=1600 | 100 | 0.4607 | 12,154 | 0.0824 | 0.1203 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=6400 | 100 | 0.4607 | 11,860 | 0.0823 | 0.1354 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=10 | 10 | 0.5575 | 26,257 | 0.0379 | 0.0470 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=40 | 10 | 0.7065 | 23,630 | 0.0424 | 0.0515 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=160 | 10 | 0.7265 | 18,761 | 0.0532 | 0.0645 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=640 | 10 | 0.7280 | 11,079 | 0.0906 | 0.1089 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=100 | 100 | 0.5791 | 19,562 | 0.0511 | 0.0623 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=400 | 100 | 0.6597 | 13,423 | 0.0745 | 0.0906 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=1600 | 100 | 0.6616 | 6,750 | 0.1482 | 0.1748 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=6400 | 100 | 0.6616 | 3,256 | 0.3082 | 0.3952 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=10 | 10 | 0.6205 | 9,187 | 0.1101 | 0.1251 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=40 | 10 | 0.8340 | 8,724 | 0.1165 | 0.1308 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=160 | 10 | 0.8740 | 7,670 | 0.1318 | 0.1517 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=640 | 10 | 0.8820 | 5,585 | 0.1813 | 0.2078 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=100 | 100 | 0.6733 | 7,931 | 0.1270 | 0.1456 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=400 | 100 | 0.8444 | 6,218 | 0.1629 | 0.1854 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=1600 | 100 | 0.8599 | 3,881 | 0.2600 | 0.2981 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=6400 | 100 | 0.8604 | 1,824 | 0.5462 | 0.6151 |
| ScaNN tree-AH | leaves_to_search=316, pre_reorder_num_neighbors=10 | 10 | 0.6475 | 2,294 | 0.4357 | 0.4601 |
| ScaNN tree-AH | leaves_to_search=316, pre_reorder_num_neighbors=40 | 10 | 0.9075 | 2,251 | 0.4436 | 0.4638 |
| ScaNN tree-AH | leaves_to_search=316, pre_reorder_num_neighbors=160 | 10 | 0.9735 | 2,143 | 0.4666 | 0.4856 |
| ScaNN tree-AH | leaves_to_search=316, pre_reorder_num_neighbors=640 | 10 | 0.9885 | 1,890 | 0.5301 | 0.5547 |
| ScaNN tree-AH | leaves_to_search=316, pre_reorder_num_neighbors=100 | 100 | 0.7126 | 2,161 | 0.4618 | 0.4891 |
| ScaNN tree-AH | leaves_to_search=316, pre_reorder_num_neighbors=400 | 100 | 0.9516 | 1,972 | 0.5074 | 0.5316 |
| ScaNN tree-AH | leaves_to_search=316, pre_reorder_num_neighbors=1600 | 100 | 0.9931 | 1,590 | 0.6308 | 0.6681 |
| ScaNN tree-AH | leaves_to_search=316, pre_reorder_num_neighbors=6400 | 100 | 0.9988 | 1,011 | 0.9924 | 1.0645 |

## Clustered 1×

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 1.0000 | 19,222 | 0.0509 | 0.0853 |
| Hinny | auto | 100 | 0.9996 | 9,139 | 0.1079 | 0.1415 |
| Hinny | nprobe=1 | 10 | 0.9975 | 24,301 | 0.0408 | 0.0727 |
| Hinny | nprobe=1 | 100 | 0.9979 | 10,163 | 0.0974 | 0.1290 |
| Hinny | nprobe=2 | 10 | 1.0000 | 22,207 | 0.0439 | 0.0774 |
| Hinny | nprobe=2 | 100 | 0.9996 | 9,702 | 0.1019 | 0.1347 |
| Hinny | nprobe=3 | 10 | 1.0000 | 20,633 | 0.0473 | 0.0800 |
| Hinny | nprobe=3 | 100 | 0.9996 | 9,435 | 0.1047 | 0.1367 |
| Hinny | nprobe=4 | 10 | 1.0000 | 19,433 | 0.0506 | 0.0855 |
| Hinny | nprobe=4 | 100 | 0.9996 | 9,164 | 0.1075 | 0.1381 |
| Hinny | nprobe=6 | 10 | 1.0000 | 17,441 | 0.0565 | 0.0898 |
| Hinny | nprobe=6 | 100 | 0.9996 | 8,708 | 0.1135 | 0.1449 |
| Hinny | nprobe=8 | 10 | 1.0000 | 15,986 | 0.0618 | 0.0944 |
| Hinny | nprobe=8 | 100 | 0.9996 | 8,306 | 0.1191 | 0.1514 |
| Hinny | nprobe=12 | 10 | 1.0000 | 13,865 | 0.0720 | 0.1022 |
| Hinny | nprobe=12 | 100 | 0.9996 | 7,682 | 0.1288 | 0.1602 |
| Hinny | nprobe=16 | 10 | 1.0000 | 12,348 | 0.0800 | 0.1100 |
| Hinny | nprobe=16 | 100 | 0.9996 | 7,181 | 0.1380 | 0.1686 |
| Hinny | nprobe=24 | 10 | 1.0000 | 10,297 | 0.0959 | 0.1270 |
| Hinny | nprobe=24 | 100 | 0.9996 | 6,418 | 0.1544 | 0.1844 |
| Hinny | nprobe=32 | 10 | 1.0000 | 8,927 | 0.1104 | 0.1424 |
| Hinny | nprobe=32 | 100 | 0.9996 | 5,850 | 0.1694 | 0.2008 |
| Hinny | nprobe=48 | 10 | 1.0000 | 7,143 | 0.1389 | 0.1706 |
| Hinny | nprobe=48 | 100 | 0.9996 | 5,001 | 0.1991 | 0.2356 |
| Hinny | nprobe=64 | 10 | 1.0000 | 6,005 | 0.1656 | 0.1974 |
| Hinny | nprobe=64 | 100 | 0.9996 | 4,403 | 0.2260 | 0.2606 |
| Hinny | nprobe=96 | 10 | 1.0000 | 4,608 | 0.2159 | 0.2479 |
| Hinny | nprobe=96 | 100 | 0.9996 | 3,549 | 0.2802 | 0.3132 |
| Hinny | nprobe=128 | 10 | 1.0000 | 3,759 | 0.2648 | 0.2966 |
| Hinny | nprobe=128 | 100 | 0.9996 | 3,030 | 0.3287 | 0.3619 |
| Hinny | nprobe=192 | 10 | 1.0000 | 2,781 | 0.3575 | 0.3934 |
| Hinny | nprobe=192 | 100 | 0.9996 | 2,326 | 0.4283 | 0.4605 |
| Hinny | nprobe=256 | 10 | 1.0000 | 2,237 | 0.4454 | 0.4794 |
| Hinny | nprobe=256 | 100 | 0.9996 | 1,916 | 0.5205 | 0.5548 |
| Hinny | nprobe=320 | 10 | 1.0000 | 1,931 | 0.5185 | 0.5547 |
| Hinny | nprobe=320 | 100 | 0.9996 | 1,664 | 0.5993 | 0.6333 |
| Hinny | nprobe=632 | 10 | 1.0000 | 1,414 | 0.7134 | 0.8588 |
| Hinny | nprobe=632 | 100 | 0.9996 | 1,103 | 0.9227 | 0.9651 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.8445 | 24,303 | 0.0411 | 0.0466 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.9997 | 9,666 | 0.1041 | 0.1216 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 0.8450 | 20,328 | 0.0489 | 0.0563 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.9997 | 7,907 | 0.1266 | 0.1423 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 0.8455 | 16,257 | 0.0618 | 0.0690 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.9997 | 6,401 | 0.1563 | 0.1763 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 0.8465 | 12,039 | 0.0834 | 0.0899 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.9997 | 5,091 | 0.1967 | 0.2238 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 0.8470 | 8,171 | 0.1225 | 0.1328 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.9997 | 3,946 | 0.2557 | 0.2803 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 0.8470 | 5,026 | 0.1989 | 0.2105 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.9997 | 2,855 | 0.3523 | 0.3813 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 0.8470 | 2,872 | 0.3477 | 0.3656 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.9997 | 1,954 | 0.5133 | 0.5426 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 0.8475 | 1,580 | 0.6318 | 0.6600 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.9997 | 1,233 | 0.8121 | 0.8456 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 10 | 0.8455 | 482 | 2.0733 | 2.1146 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 100 | 0.9997 | 437 | 2.2918 | 2.3501 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 1.0000 | 16,080 | 0.0630 | 0.0720 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.9997 | 6,003 | 0.1658 | 0.2615 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 1.0000 | 13,676 | 0.0723 | 0.0873 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.9997 | 3,894 | 0.2609 | 0.3481 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 1.0000 | 11,071 | 0.0914 | 0.1055 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.9997 | 2,617 | 0.3869 | 0.4301 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 1.0000 | 8,511 | 0.1192 | 0.1340 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.9997 | 2,100 | 0.4777 | 0.5180 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 1.0000 | 6,162 | 0.1642 | 0.1802 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.9997 | 1,689 | 0.5921 | 0.6354 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 1.0000 | 4,088 | 0.2459 | 0.2621 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.9997 | 1,337 | 0.7486 | 0.8014 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 1.0000 | 2,500 | 0.4004 | 0.4238 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.9997 | 1,026 | 0.9752 | 1.0215 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 1.0000 | 1,453 | 0.6883 | 0.7205 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9997 | 747 | 1.3378 | 1.4049 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 10 | 1.0000 | 466 | 2.1457 | 2.1969 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 100 | 0.9997 | 342 | 2.9253 | 3.0157 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.8445 | 23,354 | 0.0428 | 0.0484 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 1.0000 | 7,390 | 0.1385 | 0.1569 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 0.8450 | 19,642 | 0.0505 | 0.0594 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 1.0000 | 6,346 | 0.1582 | 0.1785 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 0.8455 | 15,796 | 0.0636 | 0.0709 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 1.0000 | 5,356 | 0.1880 | 0.2070 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 0.8465 | 11,755 | 0.0851 | 0.0928 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 1.0000 | 4,450 | 0.2254 | 0.2494 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 0.8470 | 8,002 | 0.1249 | 0.1345 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 1.0000 | 3,542 | 0.2843 | 0.3120 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 0.8470 | 4,746 | 0.2029 | 0.5213 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 1.0000 | 2,646 | 0.3807 | 0.4096 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 0.8470 | 2,853 | 0.3499 | 0.3712 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 1.0000 | 1,842 | 0.5453 | 0.5752 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 0.8475 | 1,572 | 0.6346 | 0.6666 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 1.0000 | 1,187 | 0.8439 | 0.8798 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 10 | 0.8455 | 481 | 2.0780 | 2.1186 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 100 | 1.0000 | 431 | 2.3252 | 2.3838 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 1.0000 | 13,961 | 0.0724 | 0.0810 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 1.0000 | 4,808 | 0.2041 | 0.3556 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 1.0000 | 11,946 | 0.0826 | 0.0980 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 1.0000 | 3,053 | 0.3325 | 0.4655 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 1.0000 | 9,824 | 0.1027 | 0.1178 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 1.0000 | 2,034 | 0.5019 | 0.5509 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 1.0000 | 7,741 | 0.1304 | 0.1465 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 1.0000 | 1,713 | 0.5864 | 0.6287 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 1.0000 | 5,732 | 0.1768 | 0.1920 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 1.0000 | 1,423 | 0.7026 | 0.7476 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 1.0000 | 3,850 | 0.2610 | 0.2792 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 1.0000 | 1,166 | 0.8568 | 0.9097 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 1.0000 | 2,414 | 0.4154 | 0.4395 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 1.0000 | 921 | 1.0874 | 1.1326 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 1.0000 | 1,424 | 0.7025 | 0.7288 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 1.0000 | 688 | 1.4547 | 1.5083 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 10 | 1.0000 | 463 | 2.1590 | 2.2103 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 100 | 1.0000 | 328 | 3.0534 | 3.1448 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.6220 | 24,735 | 0.0403 | 0.0458 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 1.0000 | 8,545 | 0.1229 | 0.1331 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.6220 | 23,463 | 0.0423 | 0.0484 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 1.0000 | 8,015 | 0.1269 | 0.1376 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.6220 | 21,785 | 0.0459 | 0.0520 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 1.0000 | 7,568 | 0.1333 | 0.1432 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.6220 | 19,501 | 0.0512 | 0.0580 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 1.0000 | 7,063 | 0.1425 | 0.1540 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.6220 | 16,314 | 0.0613 | 0.0695 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 1.0000 | 6,363 | 0.1581 | 0.1689 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.6220 | 12,754 | 0.0785 | 0.0865 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 1.0000 | 5,463 | 0.1837 | 0.1937 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.6220 | 9,074 | 0.1101 | 0.1197 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 1.0000 | 4,410 | 0.2273 | 0.2414 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.6220 | 6,164 | 0.1623 | 0.1723 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 1.0000 | 3,423 | 0.2928 | 0.3075 |
| PQ FP32 | nprobe=447, k_factor=4 | 10 | 0.6220 | 2,322 | 0.4304 | 0.4451 |
| PQ FP32 | nprobe=447, k_factor=4 | 100 | 1.0000 | 1,697 | 0.5896 | 0.6120 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.9910 | 16,442 | 0.0611 | 0.0663 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 1.0000 | 6,723 | 0.1398 | 0.2731 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 0.9910 | 15,324 | 0.0656 | 0.0724 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 1.0000 | 4,098 | 0.2474 | 0.3671 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 0.9910 | 14,504 | 0.0694 | 0.0778 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 1.0000 | 2,631 | 0.3867 | 0.4191 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 0.9910 | 12,968 | 0.0778 | 0.0863 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 1.0000 | 2,487 | 0.4042 | 0.4295 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 0.9910 | 11,357 | 0.0886 | 0.0985 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 1.0000 | 2,340 | 0.4282 | 0.4521 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 0.9910 | 9,152 | 0.1095 | 0.1228 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 1.0000 | 2,149 | 0.4648 | 0.4899 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 0.9910 | 6,842 | 0.1467 | 0.1622 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 1.0000 | 1,902 | 0.5261 | 0.5502 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 0.9910 | 4,938 | 0.2036 | 0.2229 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 1.0000 | 1,623 | 0.6164 | 0.6422 |
| PQ FP32 | nprobe=447, k_factor=16 | 10 | 0.9910 | 2,071 | 0.4845 | 0.5069 |
| PQ FP32 | nprobe=447, k_factor=16 | 100 | 1.0000 | 1,025 | 0.9748 | 1.0021 |
| IVFFlat | nprobe=1 | 10 | 1.0000 | 17,828 | 0.0577 | 0.0799 |
| IVFFlat | nprobe=1 | 100 | 1.0000 | 13,977 | 0.0741 | 0.1036 |
| IVFFlat | nprobe=2 | 10 | 1.0000 | 12,744 | 0.0784 | 0.1072 |
| IVFFlat | nprobe=2 | 100 | 1.0000 | 10,661 | 0.0943 | 0.1296 |
| IVFFlat | nprobe=4 | 10 | 1.0000 | 8,107 | 0.1248 | 0.1586 |
| IVFFlat | nprobe=4 | 100 | 1.0000 | 7,208 | 0.1390 | 0.1780 |
| IVFFlat | nprobe=8 | 10 | 1.0000 | 4,735 | 0.2114 | 0.2628 |
| IVFFlat | nprobe=8 | 100 | 1.0000 | 4,410 | 0.2276 | 0.2803 |
| IVFFlat | nprobe=16 | 10 | 1.0000 | 2,595 | 0.3861 | 0.4537 |
| IVFFlat | nprobe=16 | 100 | 1.0000 | 2,497 | 0.4008 | 0.4760 |
| IVFFlat | nprobe=32 | 10 | 1.0000 | 1,347 | 0.7432 | 0.8478 |
| IVFFlat | nprobe=32 | 100 | 1.0000 | 1,320 | 0.7602 | 0.8708 |
| IVFFlat | nprobe=64 | 10 | 1.0000 | 690 | 1.4425 | 1.6178 |
| IVFFlat | nprobe=64 | 100 | 1.0000 | 683 | 1.4603 | 1.6213 |
| IVFFlat | nprobe=128 | 10 | 1.0000 | 351 | 2.8483 | 3.0407 |
| IVFFlat | nprobe=128 | 100 | 1.0000 | 349 | 2.8633 | 3.0843 |
| IVFFlat | nprobe=447 | 10 | 1.0000 | 101 | 9.8479 | 9.9551 |
| IVFFlat | nprobe=447 | 100 | 1.0000 | 101 | 9.8630 | 9.9085 |
| HNSWFlat | efSearch=16 | 10 | 0.9405 | 19,937 | 0.0466 | 0.0822 |
| HNSWFlat | efSearch=16 | 100 | 0.8186 | 17,746 | 0.0526 | 0.0911 |
| HNSWFlat | efSearch=64 | 10 | 0.9910 | 10,967 | 0.0878 | 0.1333 |
| HNSWFlat | efSearch=64 | 100 | 0.9432 | 9,481 | 0.1010 | 0.1522 |
| HNSWFlat | efSearch=256 | 10 | 0.9950 | 2,792 | 0.3550 | 0.4401 |
| HNSWFlat | efSearch=256 | 100 | 0.9620 | 2,716 | 0.3646 | 0.4605 |
| HNSWFlat | efSearch=1024 | 10 | 0.9955 | 450 | 2.2294 | 2.3753 |
| HNSWFlat | efSearch=1024 | 100 | 0.9671 | 448 | 2.2404 | 2.3967 |
| USearch FP16 | expansion_search=16 | 10 | 0.9025 | 15,870 | 0.0592 | 0.1090 |
| USearch FP16 | expansion_search=16 | 100 | 0.9605 | 7,426 | 0.1241 | 0.2126 |
| USearch FP16 | expansion_search=64 | 10 | 0.9930 | 9,457 | 0.0988 | 0.1719 |
| USearch FP16 | expansion_search=64 | 100 | 0.9605 | 7,472 | 0.1249 | 0.2305 |
| USearch FP16 | expansion_search=256 | 10 | 0.9990 | 2,996 | 0.3258 | 0.4572 |
| USearch FP16 | expansion_search=256 | 100 | 0.9707 | 3,005 | 0.3272 | 0.4570 |
| USearch FP16 | expansion_search=1024 | 10 | 0.9990 | 589 | 1.6982 | 1.9594 |
| USearch FP16 | expansion_search=1024 | 100 | 0.9741 | 590 | 1.6927 | 1.9264 |
| FlatIP | exhaustive | 10 | 1.0000 | 106 | 9.4675 | 9.4998 |
| FlatIP | exhaustive | 100 | 1.0000 | 105 | 9.5289 | 9.5703 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.4300 | 24,047 | 0.0415 | 0.0458 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.7732 | 15,947 | 0.0630 | 0.0689 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.4310 | 20,905 | 0.0477 | 0.0528 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.7731 | 13,762 | 0.0722 | 0.0820 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.4315 | 18,613 | 0.0536 | 0.0600 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.7730 | 12,431 | 0.0814 | 0.0906 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.4305 | 16,846 | 0.0593 | 0.0648 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.7731 | 11,458 | 0.0881 | 0.0980 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.4310 | 14,366 | 0.0694 | 0.0782 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.7733 | 9,994 | 0.1007 | 0.1152 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.4305 | 12,609 | 0.0791 | 0.0857 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.7734 | 8,967 | 0.1124 | 0.1250 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.4300 | 10,111 | 0.0988 | 0.1069 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.7736 | 7,500 | 0.1342 | 0.1486 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.4295 | 8,497 | 0.1175 | 0.1266 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.7735 | 6,480 | 0.1550 | 0.1685 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.4300 | 6,406 | 0.1557 | 0.1669 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.7735 | 5,143 | 0.1949 | 0.2085 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.4300 | 5,170 | 0.1934 | 0.2035 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.7738 | 4,235 | 0.2367 | 0.2560 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.4285 | 3,740 | 0.2670 | 0.2833 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.7734 | 3,225 | 0.3103 | 0.3293 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.4295 | 2,940 | 0.3399 | 0.3561 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.7732 | 2,589 | 0.3865 | 0.4062 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.4295 | 2,063 | 0.4844 | 0.5098 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.7729 | 1,882 | 0.5308 | 0.5545 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.4315 | 1,608 | 0.6213 | 0.6420 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.7726 | 1,486 | 0.6727 | 0.6989 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.4320 | 1,103 | 0.9058 | 0.9353 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.7724 | 1,042 | 0.9596 | 0.9902 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.4305 | 835 | 1.1963 | 1.2271 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.7730 | 796 | 1.2531 | 1.3182 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 10 | 0.4320 | 671 | 1.4885 | 1.5215 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 100 | 0.7730 | 648 | 1.5427 | 1.5810 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 10 | 0.4320 | 485 | 2.0607 | 2.0990 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 100 | 0.7728 | 472 | 2.1200 | 2.1577 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.8380 | 20,856 | 0.0480 | 0.0521 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.9997 | 9,055 | 0.1112 | 0.1287 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 0.8400 | 17,858 | 0.0558 | 0.0627 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.9997 | 7,359 | 0.1360 | 0.1533 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 0.8385 | 16,025 | 0.0628 | 0.0690 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.9997 | 6,622 | 0.1511 | 0.1717 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 0.8380 | 14,652 | 0.0685 | 0.0756 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.9997 | 6,114 | 0.1636 | 0.1823 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 0.8385 | 12,588 | 0.0797 | 0.0882 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.9997 | 5,437 | 0.1834 | 0.2075 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 0.8390 | 11,131 | 0.0900 | 0.0979 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.9997 | 4,931 | 0.2034 | 0.2278 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 0.8400 | 9,033 | 0.1106 | 0.1225 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.9997 | 4,316 | 0.2329 | 0.2582 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 0.8405 | 7,726 | 0.1294 | 0.1393 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.9997 | 3,875 | 0.2598 | 0.2870 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 0.8390 | 5,943 | 0.1683 | 0.1775 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.9997 | 3,242 | 0.3104 | 0.3381 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 0.8380 | 4,843 | 0.2069 | 0.2200 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.9997 | 2,817 | 0.3573 | 0.3823 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 0.8395 | 3,563 | 0.2805 | 0.2951 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.9997 | 2,285 | 0.4391 | 0.4693 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 0.8380 | 2,817 | 0.3545 | 0.3717 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.9997 | 1,930 | 0.5199 | 0.5510 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 0.8380 | 2,001 | 0.4992 | 0.5204 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.9997 | 1,486 | 0.6749 | 0.7042 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 0.8375 | 1,567 | 0.6377 | 0.6603 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.9997 | 1,223 | 0.8183 | 0.8538 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 0.8395 | 1,082 | 0.9234 | 0.9523 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.9997 | 898 | 1.1152 | 1.1508 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 0.8390 | 823 | 1.2145 | 1.2429 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.9997 | 708 | 1.4123 | 1.4535 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 10 | 0.8390 | 664 | 1.5054 | 1.5404 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 100 | 0.9997 | 585 | 1.7107 | 1.7506 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 10 | 0.8390 | 481 | 2.0797 | 2.1204 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 100 | 0.9997 | 436 | 2.2956 | 2.3428 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.9995 | 14,550 | 0.0697 | 0.0789 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.9997 | 5,763 | 0.1729 | 0.2676 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 0.9995 | 12,527 | 0.0794 | 0.0936 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.9997 | 3,791 | 0.2677 | 0.3550 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 0.9995 | 11,188 | 0.0906 | 0.1064 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.9997 | 2,952 | 0.3481 | 0.4054 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 0.9995 | 10,272 | 0.0980 | 0.1140 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.9997 | 2,579 | 0.3911 | 0.4360 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 0.9995 | 8,963 | 0.1130 | 0.1290 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.9997 | 2,276 | 0.4400 | 0.4831 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 0.9995 | 7,869 | 0.1280 | 0.1455 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.9997 | 2,081 | 0.4820 | 0.5232 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 0.9995 | 6,744 | 0.1497 | 0.1680 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.9997 | 1,828 | 0.5478 | 0.5896 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 0.9995 | 5,890 | 0.1720 | 0.1881 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.9997 | 1,672 | 0.5997 | 0.6381 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 0.9995 | 4,686 | 0.2150 | 0.2328 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.9997 | 1,462 | 0.6832 | 0.7329 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 0.9995 | 3,954 | 0.2535 | 0.2737 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.9997 | 1,327 | 0.7540 | 0.8033 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 0.9995 | 3,017 | 0.3326 | 0.3563 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.9997 | 1,144 | 0.8742 | 0.9298 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 0.9995 | 2,460 | 0.4074 | 0.4307 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.9997 | 1,021 | 0.9803 | 1.0255 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 0.9995 | 1,805 | 0.5556 | 0.5770 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.9997 | 855 | 1.1710 | 1.2191 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 0.9995 | 1,434 | 0.6970 | 0.7293 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9997 | 744 | 1.3454 | 1.4014 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 0.9995 | 1,015 | 0.9856 | 1.0185 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9997 | 596 | 1.6798 | 1.7391 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 0.9995 | 782 | 1.2790 | 1.3078 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9997 | 499 | 2.0052 | 2.0674 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 10 | 0.9995 | 636 | 1.5732 | 1.6107 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 100 | 0.9997 | 431 | 2.3219 | 2.3902 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 10 | 0.9995 | 465 | 2.1510 | 2.1979 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 100 | 0.9997 | 341 | 2.9300 | 3.0314 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 1.0000 | 7,680 | 0.1307 | 0.1684 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 1.0000 | 5,838 | 0.1726 | 0.1951 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 1.0000 | 5,006 | 0.1993 | 0.2263 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 1.0000 | 4,681 | 0.2134 | 0.2378 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 1.0000 | 4,166 | 0.2413 | 0.2655 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 1.0000 | 3,819 | 0.2630 | 0.2888 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 1.0000 | 3,322 | 0.3029 | 0.3313 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 1.0000 | 3,016 | 0.3324 | 0.3624 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 1.0000 | 2,592 | 0.3876 | 0.4188 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 1.0000 | 2,283 | 0.4394 | 0.4728 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 1.0000 | 1,892 | 0.5291 | 0.5664 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 1.0000 | 1,631 | 0.6137 | 0.6482 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 1.0000 | 1,290 | 0.7768 | 0.8122 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 1.0000 | 1,080 | 0.9257 | 0.9702 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 1.0000 | 814 | 1.2286 | 1.3098 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 1.0000 | 652 | 1.5336 | 1.5864 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=64 | 10 | 1.0000 | 546 | 1.8329 | 1.8814 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 10 | 1.0000 | 413 | 2.4246 | 2.4858 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.2830 | 4,054 | 0.2458 | 0.2550 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.3987 | 3,878 | 0.2574 | 0.2676 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.3745 | 3,938 | 0.2530 | 0.2598 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.6166 | 3,717 | 0.2691 | 0.2758 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.4100 | 3,887 | 0.2564 | 0.2620 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.7083 | 3,649 | 0.2735 | 0.2808 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.4310 | 3,832 | 0.2601 | 0.2662 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.7482 | 3,588 | 0.2781 | 0.2878 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.4385 | 3,733 | 0.2674 | 0.2734 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.7692 | 3,481 | 0.2864 | 0.2969 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.4415 | 3,637 | 0.2744 | 0.2806 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.7728 | 3,395 | 0.2940 | 0.3039 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.4415 | 3,464 | 0.2883 | 0.2952 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.7732 | 3,224 | 0.3096 | 0.3215 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.4425 | 3,308 | 0.3019 | 0.3088 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.7737 | 3,075 | 0.3248 | 0.3358 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.4405 | 3,034 | 0.3294 | 0.3358 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.7736 | 2,798 | 0.3571 | 0.3704 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.4410 | 2,801 | 0.3570 | 0.3663 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.7736 | 2,604 | 0.3836 | 0.3968 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.4405 | 2,451 | 0.4077 | 0.4178 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.7739 | 2,281 | 0.4381 | 0.4530 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.4415 | 2,173 | 0.4601 | 0.4703 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.7736 | 2,029 | 0.4931 | 0.5063 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.4415 | 1,776 | 0.5629 | 0.5763 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.7737 | 1,669 | 0.5994 | 0.6130 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.4415 | 1,517 | 0.6589 | 0.6748 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.7735 | 1,434 | 0.6970 | 0.7133 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.4415 | 1,169 | 0.8551 | 0.8729 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.7739 | 1,118 | 0.8951 | 0.9137 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.4410 | 951 | 1.0516 | 1.0726 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.7739 | 914 | 1.0939 | 1.1222 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.4410 | 803 | 1.2451 | 1.2684 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.7739 | 777 | 1.2870 | 1.3119 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.4410 | 548 | 1.8253 | 1.8560 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.7738 | 535 | 1.8711 | 1.9041 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.4405 | 301 | 3.3188 | 3.3923 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.7735 | 297 | 3.3636 | 3.4351 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.4405 | 159 | 6.2945 | 6.4458 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.7737 | 157 | 6.3556 | 6.5015 |
| RaBitQ FP16, matched bytes | nprobe=4884, k_factor=1 | 10 | 0.4410 | 63 | 15.7298 | 16.0837 |
| RaBitQ FP16, matched bytes | nprobe=4884, k_factor=1 | 100 | 0.7735 | 63 | 15.8287 | 16.1189 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.4210 | 3,997 | 0.2497 | 0.2552 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.4157 | 3,774 | 0.2632 | 0.2899 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.6515 | 3,852 | 0.2591 | 0.2678 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.6843 | 3,505 | 0.2839 | 0.3132 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.7535 | 3,807 | 0.2620 | 0.2686 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.8355 | 3,420 | 0.2909 | 0.3255 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.8035 | 3,751 | 0.2658 | 0.2735 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.9253 | 3,291 | 0.3011 | 0.3390 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.8440 | 3,648 | 0.2734 | 0.2820 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.9837 | 3,132 | 0.3146 | 0.3482 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.8515 | 3,556 | 0.2808 | 0.2878 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.9977 | 2,979 | 0.3364 | 0.3601 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 0.8540 | 3,381 | 0.2955 | 0.3037 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.9997 | 2,717 | 0.3698 | 0.3884 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 0.8525 | 3,227 | 0.3094 | 0.3187 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.9997 | 2,583 | 0.3873 | 0.4067 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 0.8520 | 2,962 | 0.3375 | 0.3456 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.9997 | 2,343 | 0.4269 | 0.4445 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 0.8525 | 2,740 | 0.3649 | 0.3740 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.9997 | 2,173 | 0.4601 | 0.4789 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 0.8535 | 2,391 | 0.4180 | 0.4305 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.9997 | 1,907 | 0.5245 | 0.5454 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 0.8540 | 2,124 | 0.4705 | 0.4816 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.9997 | 1,711 | 0.5838 | 0.6045 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 0.8525 | 1,734 | 0.5760 | 0.5946 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.9997 | 1,430 | 0.6991 | 0.7213 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 0.8515 | 1,490 | 0.6709 | 0.6857 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.9997 | 1,245 | 0.8026 | 0.8249 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 0.8520 | 1,151 | 0.8688 | 0.8878 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.9997 | 992 | 1.0081 | 1.0294 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 0.8535 | 940 | 1.0644 | 1.0850 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.9997 | 824 | 1.2133 | 1.2399 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 0.8540 | 794 | 1.2586 | 1.2805 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.9997 | 709 | 1.4118 | 1.4363 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 0.8535 | 544 | 1.8399 | 1.8681 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.9997 | 500 | 1.9992 | 2.0301 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 0.8545 | 300 | 3.3296 | 3.3969 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.9997 | 285 | 3.5087 | 3.5720 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 0.8540 | 158 | 6.3185 | 6.4621 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.9997 | 154 | 6.5058 | 6.6213 |
| RaBitQ FP16, matched bytes | nprobe=4884, k_factor=4 | 10 | 0.8545 | 63 | 15.8051 | 16.1562 |
| RaBitQ FP16, matched bytes | nprobe=4884, k_factor=4 | 100 | 0.9997 | 62 | 16.0095 | 16.3420 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.4410 | 3,896 | 0.2556 | 0.2707 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.4157 | 3,454 | 0.2863 | 0.3212 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.7120 | 3,692 | 0.2713 | 0.2824 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.6843 | 3,236 | 0.3072 | 0.3394 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.8500 | 3,602 | 0.2776 | 0.2916 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.8355 | 3,110 | 0.3187 | 0.3692 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.9275 | 3,529 | 0.2831 | 0.2938 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.9253 | 2,984 | 0.3312 | 0.3818 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.9875 | 3,399 | 0.2938 | 0.3090 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.9837 | 2,801 | 0.3511 | 0.4121 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.9985 | 3,324 | 0.3004 | 0.3137 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.9977 | 2,653 | 0.3732 | 0.4435 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 0.9995 | 3,127 | 0.3194 | 0.3332 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.9997 | 2,363 | 0.4195 | 0.4970 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 0.9995 | 2,981 | 0.3352 | 0.3501 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.9997 | 2,127 | 0.4701 | 0.5552 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 0.9995 | 2,712 | 0.3682 | 0.3842 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.9997 | 1,782 | 0.5604 | 0.6488 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 0.9995 | 2,527 | 0.3954 | 0.4091 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.9997 | 1,553 | 0.6416 | 0.7189 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 0.9995 | 2,213 | 0.4520 | 0.4672 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.9997 | 1,315 | 0.7619 | 0.8002 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 0.9995 | 1,967 | 0.5083 | 0.5252 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.9997 | 1,187 | 0.8418 | 0.8768 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 0.9995 | 1,620 | 0.6176 | 0.6335 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.9997 | 1,004 | 0.9965 | 1.0313 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 0.9995 | 1,398 | 0.7158 | 0.7308 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.9997 | 890 | 1.1231 | 1.1525 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 0.9995 | 1,094 | 0.9142 | 0.9336 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.9997 | 731 | 1.3685 | 1.4023 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 0.9995 | 900 | 1.1112 | 1.1333 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.9997 | 626 | 1.5958 | 1.6296 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 0.9995 | 763 | 1.3107 | 1.3403 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.9997 | 552 | 1.8132 | 1.8442 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 0.9995 | 529 | 1.8916 | 1.9230 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9997 | 410 | 2.4422 | 2.4749 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 0.9995 | 295 | 3.3921 | 3.4894 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9997 | 250 | 4.0059 | 4.0754 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 0.9995 | 156 | 6.3877 | 6.5101 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9997 | 141 | 7.0781 | 7.2148 |
| RaBitQ FP16, matched bytes | nprobe=4884, k_factor=16 | 10 | 0.9995 | 63 | 15.8565 | 16.1940 |
| RaBitQ FP16, matched bytes | nprobe=4884, k_factor=16 | 100 | 0.9997 | 60 | 16.6635 | 17.0355 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.4410 | 3,747 | 0.2648 | 0.2930 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.7125 | 3,532 | 0.2821 | 0.3043 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.8505 | 3,412 | 0.2915 | 0.3311 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.9280 | 3,320 | 0.2982 | 0.3378 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.9880 | 3,114 | 0.3153 | 0.3623 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.9990 | 2,928 | 0.3383 | 0.3920 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 1.0000 | 2,612 | 0.3834 | 0.4229 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 1.0000 | 2,387 | 0.4230 | 0.4486 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 1.0000 | 2,141 | 0.4671 | 0.4898 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 1.0000 | 1,983 | 0.5045 | 0.5278 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 1.0000 | 1,738 | 0.5754 | 0.5975 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 1.0000 | 1,557 | 0.6425 | 0.6642 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 1.0000 | 1,311 | 0.7624 | 0.7898 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 1.0000 | 1,146 | 0.8722 | 0.8974 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 1.0000 | 919 | 1.0857 | 1.1230 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 1.0000 | 768 | 1.3022 | 1.3331 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 1.0000 | 667 | 1.4974 | 1.5332 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 1.0000 | 478 | 2.0933 | 2.1403 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 1.0000 | 277 | 3.6132 | 3.6937 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 1.0000 | 151 | 6.6203 | 6.7356 |
| RaBitQ FP16, matched bytes | nprobe=4884, k_factor=64 | 10 | 1.0000 | 62 | 16.1313 | 16.4348 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=10 | 10 | 0.4035 | 43,528 | 0.0220 | 0.0308 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=40 | 10 | 0.6295 | 41,255 | 0.0233 | 0.0319 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=160 | 10 | 0.6470 | 32,383 | 0.0296 | 0.0417 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=640 | 10 | 0.6470 | 23,833 | 0.0348 | 0.0805 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=100 | 100 | 0.5564 | 33,143 | 0.0290 | 0.0387 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=400 | 100 | 0.6478 | 24,516 | 0.0359 | 0.0646 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=1600 | 100 | 0.6478 | 20,345 | 0.0389 | 0.1477 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=6400 | 100 | 0.6478 | 20,074 | 0.0395 | 0.1557 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=10 | 10 | 0.4395 | 37,549 | 0.0259 | 0.0339 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=40 | 10 | 0.6880 | 34,191 | 0.0284 | 0.0374 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=160 | 10 | 0.7100 | 26,969 | 0.0362 | 0.0475 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=640 | 10 | 0.7100 | 13,850 | 0.0712 | 0.0963 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=100 | 100 | 0.6096 | 28,145 | 0.0349 | 0.0445 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=400 | 100 | 0.7100 | 16,620 | 0.0590 | 0.0756 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=1600 | 100 | 0.7100 | 10,254 | 0.0886 | 0.1759 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=6400 | 100 | 0.7100 | 9,962 | 0.0887 | 0.2122 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=10 | 10 | 0.5105 | 22,661 | 0.0430 | 0.0549 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=40 | 10 | 0.8090 | 21,045 | 0.0464 | 0.0580 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=160 | 10 | 0.8400 | 17,588 | 0.0563 | 0.0701 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=640 | 10 | 0.8400 | 9,758 | 0.1020 | 0.1213 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=100 | 100 | 0.7145 | 18,351 | 0.0535 | 0.0668 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=400 | 100 | 0.8400 | 11,594 | 0.0853 | 0.1019 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=1600 | 100 | 0.8400 | 5,813 | 0.1708 | 0.2019 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=6400 | 100 | 0.8400 | 3,355 | 0.2814 | 0.4726 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=10 | 10 | 0.5915 | 8,328 | 0.1189 | 0.1422 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=40 | 10 | 0.9495 | 8,033 | 0.1236 | 0.1457 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=160 | 10 | 0.9950 | 7,338 | 0.1345 | 0.1620 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=640 | 10 | 0.9950 | 5,059 | 0.1973 | 0.2286 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=100 | 100 | 0.8418 | 7,573 | 0.1312 | 0.1543 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=400 | 100 | 0.9947 | 5,741 | 0.1734 | 0.2012 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=1600 | 100 | 0.9947 | 3,475 | 0.2866 | 0.3295 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=6400 | 100 | 0.9947 | 1,513 | 0.6603 | 0.7400 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=10 | 10 | 0.5945 | 991 | 1.0093 | 1.0300 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=40 | 10 | 0.9535 | 984 | 1.0154 | 1.0309 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=160 | 10 | 1.0000 | 966 | 1.0342 | 1.0537 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=640 | 10 | 1.0000 | 892 | 1.1194 | 1.1553 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=100 | 100 | 0.8460 | 949 | 1.0306 | 1.7434 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=400 | 100 | 1.0000 | 948 | 1.0544 | 1.1005 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=1600 | 100 | 1.0000 | 819 | 1.2214 | 1.2580 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=6400 | 100 | 1.0000 | 566 | 1.7673 | 1.8365 |

## Per-vector 10×

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 1.0000 | 23,130 | 0.0416 | 0.0712 |
| Hinny | auto | 100 | 0.9855 | 2,448 | 0.4015 | 0.5773 |
| Hinny | nprobe=1 | 10 | 0.9945 | 26,413 | 0.0364 | 0.0657 |
| Hinny | nprobe=1 | 100 | 0.9493 | 10,571 | 0.0927 | 0.1252 |
| Hinny | nprobe=2 | 10 | 1.0000 | 25,112 | 0.0381 | 0.0668 |
| Hinny | nprobe=2 | 100 | 0.9554 | 9,794 | 0.0995 | 0.1338 |
| Hinny | nprobe=3 | 10 | 1.0000 | 24,094 | 0.0398 | 0.0721 |
| Hinny | nprobe=3 | 100 | 0.9568 | 9,329 | 0.1044 | 0.1405 |
| Hinny | nprobe=4 | 10 | 1.0000 | 23,172 | 0.0416 | 0.0713 |
| Hinny | nprobe=4 | 100 | 0.9581 | 8,905 | 0.1095 | 0.1492 |
| Hinny | nprobe=6 | 10 | 1.0000 | 21,671 | 0.0446 | 0.0732 |
| Hinny | nprobe=6 | 100 | 0.9600 | 8,254 | 0.1189 | 0.1578 |
| Hinny | nprobe=8 | 10 | 1.0000 | 20,483 | 0.0473 | 0.0759 |
| Hinny | nprobe=8 | 100 | 0.9613 | 7,716 | 0.1269 | 0.1739 |
| Hinny | nprobe=12 | 10 | 1.0000 | 18,570 | 0.0519 | 0.0815 |
| Hinny | nprobe=12 | 100 | 0.9633 | 6,935 | 0.1414 | 0.1937 |
| Hinny | nprobe=16 | 10 | 1.0000 | 17,048 | 0.0565 | 0.0883 |
| Hinny | nprobe=16 | 100 | 0.9649 | 6,331 | 0.1548 | 0.2131 |
| Hinny | nprobe=24 | 10 | 1.0000 | 14,637 | 0.0662 | 0.0956 |
| Hinny | nprobe=24 | 100 | 0.9682 | 5,477 | 0.1795 | 0.2551 |
| Hinny | nprobe=32 | 10 | 1.0000 | 12,935 | 0.0749 | 0.1054 |
| Hinny | nprobe=32 | 100 | 0.9708 | 4,874 | 0.2006 | 0.2851 |
| Hinny | nprobe=48 | 10 | 1.0000 | 10,637 | 0.0915 | 0.1212 |
| Hinny | nprobe=48 | 100 | 0.9742 | 4,067 | 0.2404 | 0.3468 |
| Hinny | nprobe=64 | 10 | 1.0000 | 9,112 | 0.1069 | 0.1371 |
| Hinny | nprobe=64 | 100 | 0.9765 | 3,547 | 0.2763 | 0.3980 |
| Hinny | nprobe=96 | 10 | 1.0000 | 7,184 | 0.1368 | 0.1681 |
| Hinny | nprobe=96 | 100 | 0.9813 | 2,878 | 0.3403 | 0.4884 |
| Hinny | nprobe=128 | 10 | 1.0000 | 5,979 | 0.1647 | 0.1998 |
| Hinny | nprobe=128 | 100 | 0.9851 | 2,464 | 0.3980 | 0.5673 |
| Hinny | nprobe=192 | 10 | 1.0000 | 4,522 | 0.2186 | 0.2552 |
| Hinny | nprobe=192 | 100 | 0.9940 | 1,960 | 0.5005 | 0.6927 |
| Hinny | nprobe=256 | 10 | 1.0000 | 3,710 | 0.2678 | 0.3046 |
| Hinny | nprobe=256 | 100 | 0.9994 | 1,648 | 0.5970 | 0.8053 |
| Hinny | nprobe=320 | 10 | 1.0000 | 3,206 | 0.3098 | 0.3460 |
| Hinny | nprobe=320 | 100 | 0.9999 | 1,459 | 0.6767 | 0.9007 |
| Hinny | nprobe=632 | 10 | 1.0000 | 1,988 | 0.5039 | 0.5618 |
| Hinny | nprobe=632 | 100 | 0.9999 | 1,003 | 0.9833 | 1.2375 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.9990 | 24,409 | 0.0407 | 0.0473 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.9528 | 9,974 | 0.1006 | 0.1189 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 1.0000 | 20,607 | 0.0483 | 0.0555 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.9598 | 7,975 | 0.1248 | 0.1448 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 1.0000 | 16,463 | 0.0607 | 0.0670 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.9666 | 6,528 | 0.1525 | 0.1750 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 1.0000 | 12,164 | 0.0824 | 0.0896 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.9724 | 5,245 | 0.1910 | 0.2123 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 1.0000 | 8,161 | 0.1225 | 0.1349 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.9777 | 4,015 | 0.2507 | 0.2701 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 1.0000 | 4,989 | 0.1993 | 0.2213 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.9829 | 2,912 | 0.3436 | 0.3724 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 1.0000 | 2,850 | 0.3472 | 0.3887 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.9890 | 1,958 | 0.5091 | 0.5519 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 1.0000 | 1,570 | 0.6300 | 0.7042 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.9932 | 1,226 | 0.8116 | 0.8828 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 10 | 1.0000 | 478 | 2.0693 | 2.2876 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 100 | 0.9951 | 434 | 2.2814 | 2.4991 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.9990 | 16,312 | 0.0615 | 0.0700 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.9528 | 6,201 | 0.1492 | 0.2407 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 1.0000 | 13,630 | 0.0733 | 0.0870 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.9598 | 3,975 | 0.2507 | 0.3429 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 1.0000 | 11,101 | 0.0907 | 0.1029 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.9667 | 2,643 | 0.3821 | 0.4228 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 1.0000 | 8,563 | 0.1177 | 0.1318 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.9725 | 2,137 | 0.4679 | 0.5072 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 1.0000 | 6,156 | 0.1634 | 0.1799 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.9778 | 1,728 | 0.5811 | 0.6130 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 1.0000 | 4,063 | 0.2463 | 0.2708 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.9836 | 1,372 | 0.7283 | 0.7736 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 1.0000 | 2,477 | 0.4013 | 0.4443 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.9906 | 1,045 | 0.9558 | 1.0145 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 1.0000 | 1,441 | 0.6893 | 0.7592 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9959 | 758 | 1.3160 | 1.3918 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 10 | 1.0000 | 463 | 2.1385 | 2.3490 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 100 | 0.9993 | 342 | 2.9059 | 3.1060 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.9990 | 23,545 | 0.0422 | 0.0476 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.9528 | 7,634 | 0.1353 | 0.1564 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 1.0000 | 19,917 | 0.0500 | 0.0576 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.9598 | 6,463 | 0.1552 | 0.1769 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 1.0000 | 16,019 | 0.0624 | 0.0693 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.9666 | 5,473 | 0.1829 | 0.2058 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 1.0000 | 11,874 | 0.0845 | 0.0927 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.9724 | 4,567 | 0.2201 | 0.2442 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 1.0000 | 8,034 | 0.1242 | 0.1363 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.9777 | 3,633 | 0.2769 | 0.2963 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 1.0000 | 4,935 | 0.2018 | 0.2240 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.9829 | 2,701 | 0.3700 | 0.3972 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 1.0000 | 2,834 | 0.3491 | 0.3914 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.9890 | 1,859 | 0.5356 | 0.5816 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 1.0000 | 1,557 | 0.6352 | 0.7083 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.9932 | 1,184 | 0.8408 | 0.9090 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 10 | 1.0000 | 476 | 2.0741 | 2.2844 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 100 | 0.9951 | 427 | 2.3179 | 2.5221 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.9990 | 14,003 | 0.0708 | 0.0825 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.9528 | 5,018 | 0.1840 | 0.3134 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 1.0000 | 12,023 | 0.0829 | 0.0968 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.9598 | 3,115 | 0.3153 | 0.4511 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 1.0000 | 9,982 | 0.1005 | 0.1148 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.9667 | 2,047 | 0.4953 | 0.5434 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 1.0000 | 7,832 | 0.1285 | 0.1410 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.9725 | 1,737 | 0.5764 | 0.6250 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 1.0000 | 5,784 | 0.1735 | 0.1907 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.9778 | 1,463 | 0.6856 | 0.7238 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 1.0000 | 3,875 | 0.2577 | 0.2831 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.9836 | 1,204 | 0.8305 | 0.8798 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 1.0000 | 2,422 | 0.4102 | 0.4508 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9906 | 948 | 1.0544 | 1.1061 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 1.0000 | 1,412 | 0.7035 | 0.7751 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9959 | 704 | 1.4181 | 1.4990 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 10 | 1.0000 | 459 | 2.1522 | 2.3638 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9994 | 329 | 3.0298 | 3.2268 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.9620 | 24,912 | 0.0400 | 0.0471 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.9528 | 8,846 | 0.1197 | 0.1326 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.9630 | 23,725 | 0.0420 | 0.0471 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.9598 | 8,227 | 0.1231 | 0.1353 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.9630 | 22,106 | 0.0452 | 0.0501 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.9665 | 7,853 | 0.1280 | 0.1395 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.9630 | 19,784 | 0.0505 | 0.0560 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.9718 | 7,369 | 0.1358 | 0.1576 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.9630 | 16,530 | 0.0603 | 0.0684 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.9758 | 6,701 | 0.1494 | 0.1595 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.9630 | 12,837 | 0.0779 | 0.0850 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.9791 | 5,679 | 0.1762 | 0.1887 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.9630 | 9,084 | 0.1102 | 0.1196 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.9827 | 4,535 | 0.2205 | 0.2331 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.9630 | 6,163 | 0.1623 | 0.1719 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.9849 | 3,461 | 0.2889 | 0.3051 |
| PQ FP32 | nprobe=447, k_factor=4 | 10 | 0.9630 | 2,311 | 0.4325 | 0.4472 |
| PQ FP32 | nprobe=447, k_factor=4 | 100 | 0.9856 | 1,688 | 0.5908 | 0.6282 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.9990 | 16,381 | 0.0613 | 0.0679 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.9528 | 7,148 | 0.1293 | 0.2378 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 1.0000 | 15,656 | 0.0641 | 0.0713 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.9598 | 4,214 | 0.2284 | 0.3646 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 1.0000 | 14,527 | 0.0690 | 0.0760 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.9667 | 2,648 | 0.3830 | 0.4179 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 1.0000 | 13,111 | 0.0763 | 0.0835 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.9725 | 2,538 | 0.3962 | 0.4284 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 1.0000 | 11,215 | 0.0889 | 0.0985 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.9778 | 2,441 | 0.4108 | 0.4354 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 1.0000 | 8,977 | 0.1116 | 0.1207 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.9836 | 2,274 | 0.4401 | 0.4646 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 1.0000 | 6,740 | 0.1481 | 0.1581 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9898 | 2,005 | 0.4984 | 0.5312 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 1.0000 | 4,826 | 0.2068 | 0.2209 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9941 | 1,708 | 0.5854 | 0.6054 |
| PQ FP32 | nprobe=447, k_factor=16 | 10 | 1.0000 | 2,046 | 0.4878 | 0.5213 |
| PQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9960 | 1,035 | 0.9661 | 1.0152 |
| IVFFlat | nprobe=1 | 10 | 0.9990 | 18,216 | 0.0558 | 0.0751 |
| IVFFlat | nprobe=1 | 100 | 0.9528 | 14,279 | 0.0703 | 0.0957 |
| IVFFlat | nprobe=2 | 10 | 1.0000 | 12,967 | 0.0776 | 0.1057 |
| IVFFlat | nprobe=2 | 100 | 0.9598 | 10,826 | 0.0926 | 0.1247 |
| IVFFlat | nprobe=4 | 10 | 1.0000 | 8,218 | 0.1202 | 0.1564 |
| IVFFlat | nprobe=4 | 100 | 0.9667 | 7,281 | 0.1368 | 0.1770 |
| IVFFlat | nprobe=8 | 10 | 1.0000 | 4,755 | 0.2109 | 0.2585 |
| IVFFlat | nprobe=8 | 100 | 0.9725 | 4,429 | 0.2256 | 0.2725 |
| IVFFlat | nprobe=16 | 10 | 1.0000 | 2,582 | 0.3894 | 0.4507 |
| IVFFlat | nprobe=16 | 100 | 0.9778 | 2,483 | 0.4060 | 0.4661 |
| IVFFlat | nprobe=32 | 10 | 1.0000 | 1,344 | 0.7442 | 0.8341 |
| IVFFlat | nprobe=32 | 100 | 0.9838 | 1,316 | 0.7610 | 0.8512 |
| IVFFlat | nprobe=64 | 10 | 1.0000 | 688 | 1.4511 | 1.5912 |
| IVFFlat | nprobe=64 | 100 | 0.9908 | 681 | 1.4681 | 1.6057 |
| IVFFlat | nprobe=128 | 10 | 1.0000 | 349 | 2.8662 | 3.0145 |
| IVFFlat | nprobe=128 | 100 | 0.9962 | 347 | 2.8814 | 3.0516 |
| IVFFlat | nprobe=447 | 10 | 1.0000 | 101 | 9.8564 | 9.8949 |
| IVFFlat | nprobe=447 | 100 | 1.0000 | 101 | 9.8713 | 9.9084 |
| HNSWFlat | efSearch=16 | 10 | 0.9695 | 18,783 | 0.0501 | 0.0947 |
| HNSWFlat | efSearch=16 | 100 | 0.6532 | 16,228 | 0.0578 | 0.1031 |
| HNSWFlat | efSearch=64 | 10 | 0.9980 | 10,553 | 0.0907 | 0.1428 |
| HNSWFlat | efSearch=64 | 100 | 0.6854 | 9,028 | 0.1057 | 0.1632 |
| HNSWFlat | efSearch=256 | 10 | 0.9995 | 2,048 | 0.4898 | 0.5385 |
| HNSWFlat | efSearch=256 | 100 | 0.7281 | 1,992 | 0.5026 | 0.5552 |
| HNSWFlat | efSearch=1024 | 10 | 1.0000 | 397 | 2.5186 | 2.5967 |
| HNSWFlat | efSearch=1024 | 100 | 0.7702 | 395 | 2.5339 | 2.6274 |
| USearch FP16 | expansion_search=16 | 10 | 0.9700 | 16,131 | 0.0586 | 0.1148 |
| USearch FP16 | expansion_search=16 | 100 | 0.7582 | 5,958 | 0.1682 | 0.2545 |
| USearch FP16 | expansion_search=64 | 10 | 1.0000 | 9,349 | 0.1041 | 0.1748 |
| USearch FP16 | expansion_search=64 | 100 | 0.7582 | 5,964 | 0.1689 | 0.2497 |
| USearch FP16 | expansion_search=256 | 10 | 1.0000 | 1,858 | 0.5375 | 0.6565 |
| USearch FP16 | expansion_search=256 | 100 | 0.7873 | 1,866 | 0.5361 | 0.6299 |
| USearch FP16 | expansion_search=1024 | 10 | 1.0000 | 436 | 2.2968 | 2.4519 |
| USearch FP16 | expansion_search=1024 | 100 | 0.8270 | 436 | 2.2946 | 2.4571 |
| FlatIP | exhaustive | 10 | 1.0000 | 106 | 9.4593 | 9.5012 |
| FlatIP | exhaustive | 100 | 1.0000 | 105 | 9.5168 | 9.6036 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.8035 | 23,933 | 0.0416 | 0.0463 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.9416 | 16,115 | 0.0616 | 0.0689 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.8040 | 20,866 | 0.0477 | 0.0538 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.9418 | 13,964 | 0.0710 | 0.0829 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.8050 | 18,660 | 0.0535 | 0.0590 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.9391 | 12,652 | 0.0791 | 0.0890 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.8050 | 16,967 | 0.0587 | 0.0649 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.9363 | 11,525 | 0.0870 | 0.0975 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.8045 | 14,422 | 0.0692 | 0.0754 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.9315 | 10,121 | 0.0992 | 0.1098 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.8050 | 12,584 | 0.0793 | 0.0872 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.9272 | 9,085 | 0.1103 | 0.1222 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.8050 | 10,082 | 0.0990 | 0.1077 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.9200 | 7,541 | 0.1334 | 0.1469 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.8050 | 8,436 | 0.1181 | 0.1312 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.9153 | 6,536 | 0.1533 | 0.1685 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.8045 | 6,369 | 0.1560 | 0.1745 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.9079 | 5,137 | 0.1945 | 0.2154 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.8050 | 5,126 | 0.1930 | 0.2168 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.9025 | 4,268 | 0.2333 | 0.2580 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.8055 | 3,715 | 0.2650 | 0.3005 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.8955 | 3,212 | 0.3088 | 0.3433 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.8060 | 2,912 | 0.3387 | 0.3833 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.8910 | 2,582 | 0.3844 | 0.4268 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.8050 | 2,045 | 0.4824 | 0.5449 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.8848 | 1,862 | 0.5312 | 0.5950 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.8045 | 1,589 | 0.6198 | 0.7025 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.8809 | 1,478 | 0.6688 | 0.7476 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.8050 | 1,091 | 0.9047 | 1.0113 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.8769 | 1,033 | 0.9563 | 1.0636 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.8055 | 827 | 1.1935 | 1.3351 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.8743 | 793 | 1.2473 | 1.3894 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 10 | 0.8065 | 664 | 1.4861 | 1.6566 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 100 | 0.8735 | 641 | 1.5435 | 1.7053 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 10 | 0.8055 | 479 | 2.0618 | 2.2797 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 100 | 0.8726 | 467 | 2.1182 | 2.3303 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.9990 | 20,941 | 0.0476 | 0.0518 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.9528 | 9,207 | 0.1101 | 0.1307 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 1.0000 | 18,050 | 0.0552 | 0.0618 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.9598 | 7,633 | 0.1305 | 0.1503 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 1.0000 | 16,212 | 0.0616 | 0.0686 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.9638 | 6,758 | 0.1471 | 0.1697 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 1.0000 | 14,800 | 0.0679 | 0.0727 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.9667 | 6,220 | 0.1604 | 0.1801 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 1.0000 | 12,700 | 0.0786 | 0.0867 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.9700 | 5,514 | 0.1812 | 0.2032 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 1.0000 | 11,199 | 0.0894 | 0.0976 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.9722 | 5,050 | 0.1988 | 0.2190 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 1.0000 | 9,120 | 0.1092 | 0.1212 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.9748 | 4,349 | 0.2314 | 0.2499 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 1.0000 | 7,729 | 0.1291 | 0.1438 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.9772 | 3,907 | 0.2576 | 0.2768 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 1.0000 | 5,939 | 0.1678 | 0.1863 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.9799 | 3,281 | 0.3067 | 0.3309 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 1.0000 | 4,820 | 0.2058 | 0.2297 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.9822 | 2,857 | 0.3502 | 0.3784 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 1.0000 | 3,537 | 0.2795 | 0.3138 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.9856 | 2,281 | 0.4372 | 0.4788 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 1.0000 | 2,800 | 0.3524 | 0.3979 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.9878 | 1,936 | 0.5144 | 0.5604 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 1.0000 | 1,986 | 0.4974 | 0.5586 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.9904 | 1,483 | 0.6701 | 0.7373 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 1.0000 | 1,553 | 0.6352 | 0.7099 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.9919 | 1,218 | 0.8157 | 0.8851 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 1.0000 | 1,072 | 0.9202 | 1.0239 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.9933 | 895 | 1.1080 | 1.2109 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 1.0000 | 815 | 1.2121 | 1.3508 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.9935 | 703 | 1.4118 | 1.5492 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 10 | 1.0000 | 657 | 1.5051 | 1.6707 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 100 | 0.9936 | 580 | 1.7080 | 1.8740 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 10 | 1.0000 | 475 | 2.0780 | 2.2993 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 100 | 0.9936 | 432 | 2.2910 | 2.5124 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.9990 | 14,696 | 0.0679 | 0.0770 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.9528 | 5,970 | 0.1565 | 0.2489 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 1.0000 | 12,363 | 0.0806 | 0.0983 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.9598 | 3,873 | 0.2561 | 0.3478 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 1.0000 | 11,287 | 0.0890 | 0.1020 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.9638 | 2,993 | 0.3372 | 0.3997 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 1.0000 | 10,353 | 0.0975 | 0.1083 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.9667 | 2,592 | 0.3900 | 0.4293 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 1.0000 | 9,008 | 0.1118 | 0.1249 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.9701 | 2,304 | 0.4346 | 0.4748 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 1.0000 | 8,086 | 0.1248 | 0.1365 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.9725 | 2,113 | 0.4733 | 0.5114 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 1.0000 | 6,783 | 0.1485 | 0.1644 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.9752 | 1,866 | 0.5366 | 0.5709 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 1.0000 | 5,886 | 0.1706 | 0.1862 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.9778 | 1,708 | 0.5875 | 0.6173 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 1.0000 | 4,719 | 0.2121 | 0.2348 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.9810 | 1,500 | 0.6666 | 0.7083 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 1.0000 | 3,949 | 0.2530 | 0.2798 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.9837 | 1,359 | 0.7360 | 0.7798 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 1.0000 | 2,981 | 0.3311 | 0.4387 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.9878 | 1,134 | 0.8593 | 1.7873 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 1.0000 | 2,431 | 0.4083 | 0.4543 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.9903 | 1,023 | 0.9725 | 1.0788 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 1.0000 | 1,788 | 0.5534 | 0.6188 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.9937 | 867 | 1.1501 | 1.2182 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 1.0000 | 1,419 | 0.6975 | 0.7744 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9956 | 754 | 1.3232 | 1.4153 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 1.0000 | 1,005 | 0.9850 | 1.0958 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9980 | 600 | 1.6577 | 1.7815 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 1.0000 | 776 | 1.2764 | 1.4215 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9984 | 501 | 1.9862 | 2.1348 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 10 | 1.0000 | 629 | 1.5710 | 1.7433 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 100 | 0.9987 | 432 | 2.3007 | 2.4596 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 10 | 1.0000 | 460 | 2.1512 | 2.3688 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 100 | 0.9988 | 341 | 2.9167 | 3.1199 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.9990 | 7,904 | 0.1203 | 0.1695 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 1.0000 | 5,792 | 0.1725 | 0.2010 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 1.0000 | 5,155 | 0.1939 | 0.2215 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 1.0000 | 4,782 | 0.2088 | 0.2331 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 1.0000 | 4,245 | 0.2347 | 0.2627 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 1.0000 | 3,875 | 0.2580 | 0.2834 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 1.0000 | 3,411 | 0.2936 | 0.3199 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 1.0000 | 3,065 | 0.3271 | 0.3482 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 1.0000 | 2,624 | 0.3824 | 0.4109 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 1.0000 | 2,328 | 0.4296 | 0.4619 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 1.0000 | 1,909 | 0.5240 | 0.5622 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 1.0000 | 1,642 | 0.6070 | 0.6542 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 1.0000 | 1,295 | 0.7684 | 0.8317 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 1.0000 | 1,084 | 0.9181 | 0.9922 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 1.0000 | 812 | 1.2241 | 1.3290 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 1.0000 | 652 | 1.5224 | 1.6604 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=64 | 10 | 1.0000 | 543 | 1.8258 | 1.9934 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 10 | 1.0000 | 410 | 2.4173 | 2.6318 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.4160 | 4,127 | 0.2410 | 0.2552 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.4018 | 3,950 | 0.2531 | 0.2637 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.6405 | 4,016 | 0.2481 | 0.2543 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.6735 | 3,796 | 0.2632 | 0.2703 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.7330 | 3,959 | 0.2518 | 0.2579 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.8127 | 3,721 | 0.2680 | 0.2775 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.7760 | 3,904 | 0.2552 | 0.2626 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.8860 | 3,665 | 0.2723 | 0.2822 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.8010 | 3,796 | 0.2625 | 0.2748 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.9343 | 3,557 | 0.2804 | 0.3017 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.8050 | 3,705 | 0.2696 | 0.2752 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.9455 | 3,451 | 0.2892 | 0.2969 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.8070 | 3,520 | 0.2836 | 0.2930 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.9440 | 3,271 | 0.3055 | 0.3170 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.8050 | 3,358 | 0.2971 | 0.3079 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.9408 | 3,119 | 0.3203 | 0.3325 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.8055 | 3,070 | 0.3246 | 0.3395 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.9345 | 2,843 | 0.3510 | 0.3665 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.8040 | 2,835 | 0.3512 | 0.3701 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.9284 | 2,622 | 0.3803 | 0.4008 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.8030 | 2,472 | 0.4021 | 0.4277 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.9214 | 2,296 | 0.4337 | 0.4604 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.8030 | 2,177 | 0.4556 | 0.4905 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.9153 | 2,037 | 0.4877 | 0.5233 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.8040 | 1,774 | 0.5577 | 0.6108 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.9081 | 1,673 | 0.5925 | 0.6372 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.8040 | 1,515 | 0.6534 | 0.7144 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.9016 | 1,425 | 0.6941 | 0.7898 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.8030 | 1,163 | 0.8492 | 0.9334 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.8941 | 1,112 | 0.8889 | 0.9757 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.8035 | 945 | 1.0444 | 1.1641 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.8891 | 909 | 1.0873 | 1.2022 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.8035 | 795 | 1.2423 | 1.3903 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.8859 | 769 | 1.2855 | 1.4230 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.8040 | 541 | 1.8237 | 2.0476 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.8804 | 529 | 1.8646 | 2.0794 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.8025 | 297 | 3.3199 | 3.7358 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.8758 | 293 | 3.3637 | 3.7679 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.8015 | 157 | 6.3031 | 7.0695 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.8738 | 155 | 6.3509 | 7.1365 |
| RaBitQ FP16, matched bytes | nprobe=4764, k_factor=1 | 10 | 0.8035 | 64 | 15.3153 | 17.0204 |
| RaBitQ FP16, matched bytes | nprobe=4764, k_factor=1 | 100 | 0.8736 | 64 | 15.3914 | 17.0641 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.4325 | 4,075 | 0.2447 | 0.2513 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.4023 | 3,841 | 0.2585 | 0.2807 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.7115 | 3,944 | 0.2529 | 0.2591 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.6751 | 3,617 | 0.2760 | 0.2935 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.8520 | 3,885 | 0.2566 | 0.2633 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.8156 | 3,483 | 0.2857 | 0.3132 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.9345 | 3,829 | 0.2604 | 0.2672 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.8924 | 3,397 | 0.2918 | 0.3248 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.9870 | 3,718 | 0.2684 | 0.2771 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.9465 | 3,186 | 0.3101 | 0.3430 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.9980 | 3,625 | 0.2754 | 0.2834 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.9648 | 3,012 | 0.3336 | 0.3551 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 1.0000 | 3,439 | 0.2905 | 0.2992 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.9730 | 2,766 | 0.3625 | 0.3785 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 1.0000 | 3,278 | 0.3047 | 0.3158 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.9770 | 2,616 | 0.3822 | 0.3986 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 1.0000 | 2,998 | 0.3329 | 0.3471 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.9816 | 2,372 | 0.4214 | 0.4428 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 1.0000 | 2,769 | 0.3594 | 0.3797 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.9842 | 2,191 | 0.4560 | 0.4771 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 1.0000 | 2,414 | 0.4118 | 0.4370 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.9884 | 1,935 | 0.5159 | 0.5411 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 1.0000 | 2,138 | 0.4646 | 0.4973 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.9905 | 1,729 | 0.5767 | 0.6103 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 1.0000 | 1,744 | 0.5681 | 0.6152 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.9930 | 1,442 | 0.6897 | 0.7357 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 1.0000 | 1,490 | 0.6648 | 0.7244 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.9940 | 1,249 | 0.7957 | 0.8543 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 1.0000 | 1,146 | 0.8622 | 0.9472 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.9952 | 989 | 1.0025 | 1.0823 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 1.0000 | 933 | 1.0580 | 1.1717 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.9954 | 824 | 1.2012 | 1.3140 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 1.0000 | 787 | 1.2546 | 1.3986 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.9953 | 705 | 1.4043 | 1.5361 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 1.0000 | 537 | 1.8360 | 2.0540 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.9950 | 495 | 1.9931 | 2.2053 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 1.0000 | 296 | 3.3306 | 3.7278 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.9942 | 281 | 3.5067 | 3.9185 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 1.0000 | 156 | 6.3134 | 7.0917 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.9936 | 152 | 6.5077 | 7.2271 |
| RaBitQ FP16, matched bytes | nprobe=4764, k_factor=4 | 10 | 1.0000 | 64 | 15.3454 | 16.9914 |
| RaBitQ FP16, matched bytes | nprobe=4764, k_factor=4 | 100 | 0.9935 | 63 | 15.5690 | 17.2962 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.4325 | 3,965 | 0.2511 | 0.2660 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.4023 | 3,503 | 0.2824 | 0.3127 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.7115 | 3,698 | 0.2695 | 0.2841 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.6751 | 3,254 | 0.3059 | 0.3316 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.8520 | 3,665 | 0.2730 | 0.2810 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.8156 | 3,166 | 0.3141 | 0.3537 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.9345 | 3,615 | 0.2760 | 0.2840 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.8924 | 3,068 | 0.3221 | 0.3763 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.9870 | 3,471 | 0.2878 | 0.2971 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.9465 | 2,878 | 0.3420 | 0.4048 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.9980 | 3,385 | 0.2951 | 0.3045 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.9648 | 2,696 | 0.3696 | 0.4236 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 1.0000 | 3,174 | 0.3150 | 0.3257 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.9730 | 2,379 | 0.4161 | 0.4906 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 1.0000 | 3,014 | 0.3319 | 0.3441 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.9770 | 2,130 | 0.4684 | 0.5547 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 1.0000 | 2,764 | 0.3618 | 0.3783 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.9817 | 1,778 | 0.5606 | 0.6422 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 1.0000 | 2,551 | 0.3921 | 0.4094 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.9843 | 1,561 | 0.6411 | 0.7075 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 1.0000 | 2,229 | 0.4471 | 0.4739 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.9888 | 1,321 | 0.7565 | 0.7938 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 1.0000 | 1,980 | 0.5025 | 0.5346 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.9912 | 1,189 | 0.8399 | 0.8848 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 1.0000 | 1,631 | 0.6090 | 0.6535 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.9943 | 1,015 | 0.9827 | 1.0306 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 1.0000 | 1,400 | 0.7091 | 0.7640 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.9958 | 894 | 1.1136 | 1.1826 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 1.0000 | 1,090 | 0.9070 | 0.9932 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.9978 | 735 | 1.3532 | 1.4328 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 1.0000 | 892 | 1.1088 | 1.2253 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.9984 | 629 | 1.5774 | 1.6956 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 1.0000 | 757 | 1.3035 | 1.4458 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.9988 | 552 | 1.7977 | 1.9336 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 1.0000 | 522 | 1.8898 | 2.1028 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9991 | 408 | 2.4289 | 2.6354 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 1.0000 | 291 | 3.3918 | 3.8010 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9991 | 247 | 3.9998 | 4.3882 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 1.0000 | 155 | 6.3804 | 7.1513 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9990 | 140 | 7.0579 | 7.8197 |
| RaBitQ FP16, matched bytes | nprobe=4764, k_factor=16 | 10 | 1.0000 | 64 | 15.4902 | 17.4480 |
| RaBitQ FP16, matched bytes | nprobe=4764, k_factor=16 | 100 | 0.9989 | 61 | 16.2206 | 17.9333 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.4325 | 3,794 | 0.2615 | 0.2872 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.7115 | 3,565 | 0.2798 | 0.2983 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.8520 | 3,455 | 0.2885 | 0.3159 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.9345 | 3,348 | 0.2955 | 0.3457 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.9870 | 3,162 | 0.3116 | 0.3628 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.9980 | 2,954 | 0.3360 | 0.3869 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 1.0000 | 2,609 | 0.3837 | 0.4212 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 1.0000 | 2,411 | 0.4178 | 0.4449 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 1.0000 | 2,176 | 0.4593 | 0.4800 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 1.0000 | 2,006 | 0.4981 | 0.5250 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 1.0000 | 1,754 | 0.5698 | 0.5974 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 1.0000 | 1,577 | 0.6324 | 0.6659 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 1.0000 | 1,322 | 0.7528 | 0.7992 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 1.0000 | 1,156 | 0.8601 | 0.9223 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 1.0000 | 924 | 1.0726 | 1.1588 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 1.0000 | 773 | 1.2823 | 1.3958 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 1.0000 | 667 | 1.4851 | 1.6247 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 1.0000 | 474 | 2.0829 | 2.2923 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 1.0000 | 274 | 3.6083 | 4.0101 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 1.0000 | 149 | 6.6405 | 7.3727 |
| RaBitQ FP16, matched bytes | nprobe=4764, k_factor=64 | 10 | 1.0000 | 63 | 15.7352 | 17.4078 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=10 | 10 | 0.7045 | 46,077 | 0.0216 | 0.0258 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=40 | 10 | 0.8655 | 41,815 | 0.0239 | 0.0284 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=160 | 10 | 0.8655 | 34,380 | 0.0299 | 0.0361 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=640 | 10 | 0.8655 | 27,811 | 0.0336 | 0.0607 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=100 | 100 | 0.8009 | 33,758 | 0.0297 | 0.0348 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=400 | 100 | 0.8058 | 26,477 | 0.0365 | 0.0544 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=1600 | 100 | 0.8058 | 25,875 | 0.0366 | 0.0642 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=6400 | 100 | 0.8058 | 25,752 | 0.0367 | 0.0631 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=10 | 10 | 0.7455 | 40,514 | 0.0246 | 0.0286 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=40 | 10 | 0.9160 | 36,889 | 0.0268 | 0.0336 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=160 | 10 | 0.9160 | 28,633 | 0.0345 | 0.0421 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=640 | 10 | 0.9160 | 17,214 | 0.0591 | 0.0794 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=100 | 100 | 0.8471 | 29,766 | 0.0334 | 0.0385 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=400 | 100 | 0.8549 | 19,350 | 0.0520 | 0.0653 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=1600 | 100 | 0.8549 | 15,240 | 0.0647 | 0.1067 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=6400 | 100 | 0.8549 | 15,274 | 0.0641 | 0.1098 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=10 | 10 | 0.7780 | 27,717 | 0.0359 | 0.0428 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=40 | 10 | 0.9535 | 25,381 | 0.0392 | 0.0467 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=160 | 10 | 0.9535 | 19,942 | 0.0501 | 0.0587 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=640 | 10 | 0.9535 | 12,143 | 0.0821 | 0.0948 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=100 | 100 | 0.8804 | 21,223 | 0.0470 | 0.0536 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=400 | 100 | 0.8917 | 14,170 | 0.0701 | 0.0844 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=1600 | 100 | 0.8917 | 7,164 | 0.1396 | 0.1673 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=6400 | 100 | 0.8917 | 6,033 | 0.1626 | 0.2454 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=10 | 10 | 0.8045 | 11,133 | 0.0895 | 0.1005 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=40 | 10 | 0.9880 | 10,577 | 0.0940 | 0.1086 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=160 | 10 | 0.9880 | 9,053 | 0.1099 | 0.1236 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=640 | 10 | 0.9880 | 6,339 | 0.1576 | 0.1747 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=100 | 100 | 0.9071 | 9,582 | 0.1038 | 0.1168 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=400 | 100 | 0.9253 | 7,146 | 0.1391 | 0.1571 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=1600 | 100 | 0.9253 | 4,313 | 0.2315 | 0.2586 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=6400 | 100 | 0.9253 | 1,796 | 0.5536 | 0.6181 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=10 | 10 | 0.8110 | 1,000 | 0.9991 | 1.0144 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=40 | 10 | 1.0000 | 991 | 1.0058 | 1.1318 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=160 | 10 | 1.0000 | 971 | 1.0294 | 1.0463 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=640 | 10 | 1.0000 | 913 | 1.0955 | 1.1134 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=100 | 100 | 0.9581 | 981 | 1.0190 | 1.0376 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=400 | 100 | 0.9991 | 935 | 1.0697 | 1.0861 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=1600 | 100 | 1.0000 | 834 | 1.1984 | 1.2320 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=6400 | 100 | 1.0000 | 601 | 1.6594 | 1.7450 |

## Per-vector 100×

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 1.0000 | 23,884 | 0.0398 | 0.0734 |
| Hinny | auto | 100 | 0.9976 | 1,304 | 0.7707 | 0.8787 |
| Hinny | nprobe=1 | 10 | 1.0000 | 26,361 | 0.0360 | 0.0694 |
| Hinny | nprobe=1 | 100 | 0.6169 | 10,511 | 0.0929 | 0.1357 |
| Hinny | nprobe=2 | 10 | 1.0000 | 25,430 | 0.0374 | 0.0707 |
| Hinny | nprobe=2 | 100 | 0.6280 | 8,926 | 0.1094 | 0.1528 |
| Hinny | nprobe=3 | 10 | 1.0000 | 24,673 | 0.0385 | 0.0725 |
| Hinny | nprobe=3 | 100 | 0.6364 | 8,115 | 0.1209 | 0.1684 |
| Hinny | nprobe=4 | 10 | 1.0000 | 24,007 | 0.0398 | 0.0738 |
| Hinny | nprobe=4 | 100 | 0.6430 | 7,568 | 0.1303 | 0.1756 |
| Hinny | nprobe=6 | 10 | 1.0000 | 22,757 | 0.0421 | 0.0755 |
| Hinny | nprobe=6 | 100 | 0.6516 | 6,785 | 0.1462 | 0.1926 |
| Hinny | nprobe=8 | 10 | 1.0000 | 21,734 | 0.0439 | 0.0773 |
| Hinny | nprobe=8 | 100 | 0.6610 | 6,241 | 0.1592 | 0.2052 |
| Hinny | nprobe=12 | 10 | 1.0000 | 20,038 | 0.0478 | 0.0808 |
| Hinny | nprobe=12 | 100 | 0.6770 | 5,504 | 0.1805 | 0.2245 |
| Hinny | nprobe=16 | 10 | 1.0000 | 18,565 | 0.0518 | 0.0850 |
| Hinny | nprobe=16 | 100 | 0.6887 | 4,981 | 0.1995 | 0.2443 |
| Hinny | nprobe=24 | 10 | 1.0000 | 16,230 | 0.0593 | 0.0923 |
| Hinny | nprobe=24 | 100 | 0.7155 | 4,281 | 0.2323 | 0.2874 |
| Hinny | nprobe=32 | 10 | 1.0000 | 14,574 | 0.0662 | 0.0993 |
| Hinny | nprobe=32 | 100 | 0.7372 | 3,831 | 0.2596 | 0.3191 |
| Hinny | nprobe=48 | 10 | 1.0000 | 12,172 | 0.0797 | 0.1135 |
| Hinny | nprobe=48 | 100 | 0.7720 | 3,250 | 0.3068 | 0.3782 |
| Hinny | nprobe=64 | 10 | 1.0000 | 10,497 | 0.0928 | 0.1265 |
| Hinny | nprobe=64 | 100 | 0.8013 | 2,872 | 0.3483 | 0.4181 |
| Hinny | nprobe=96 | 10 | 1.0000 | 8,317 | 0.1178 | 0.1517 |
| Hinny | nprobe=96 | 100 | 0.8354 | 2,387 | 0.4202 | 0.5018 |
| Hinny | nprobe=128 | 10 | 1.0000 | 6,941 | 0.1420 | 0.1754 |
| Hinny | nprobe=128 | 100 | 0.8615 | 2,087 | 0.4802 | 0.5634 |
| Hinny | nprobe=192 | 10 | 1.0000 | 5,240 | 0.1893 | 0.2253 |
| Hinny | nprobe=192 | 100 | 0.9162 | 1,716 | 0.5840 | 0.6818 |
| Hinny | nprobe=256 | 10 | 1.0000 | 4,259 | 0.2331 | 0.2696 |
| Hinny | nprobe=256 | 100 | 0.9805 | 1,474 | 0.6819 | 0.7890 |
| Hinny | nprobe=320 | 10 | 1.0000 | 3,652 | 0.2719 | 0.3068 |
| Hinny | nprobe=320 | 100 | 0.9973 | 1,305 | 0.7712 | 0.8808 |
| Hinny | nprobe=632 | 10 | 1.0000 | 2,194 | 0.4546 | 0.4900 |
| Hinny | nprobe=632 | 100 | 0.9998 | 933 | 1.0774 | 1.2068 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.9950 | 24,480 | 0.0406 | 0.0485 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.6201 | 9,858 | 0.1028 | 0.1205 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 1.0000 | 20,736 | 0.0481 | 0.0538 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.6511 | 8,033 | 0.1244 | 0.1408 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 1.0000 | 16,709 | 0.0597 | 0.0695 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.6856 | 6,613 | 0.1509 | 0.1724 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 1.0000 | 12,264 | 0.0815 | 0.0905 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.7264 | 5,239 | 0.1917 | 0.2105 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 1.0000 | 8,185 | 0.1208 | 0.1379 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.7729 | 4,069 | 0.2457 | 0.2694 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 1.0000 | 4,948 | 0.1984 | 0.2302 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.8182 | 2,906 | 0.3411 | 0.3795 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 1.0000 | 2,813 | 0.3446 | 0.4109 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.8600 | 1,953 | 0.5030 | 0.5695 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 1.0000 | 1,540 | 0.6279 | 0.7538 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.8893 | 1,214 | 0.8030 | 0.9285 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 10 | 1.0000 | 467 | 2.0632 | 2.4905 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 100 | 0.9021 | 426 | 2.2751 | 2.6995 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.9950 | 16,388 | 0.0616 | 0.0688 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.6201 | 6,260 | 0.1515 | 0.2303 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 1.0000 | 13,505 | 0.0740 | 0.0876 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.6511 | 3,966 | 0.2465 | 0.3545 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 1.0000 | 11,205 | 0.0894 | 0.1000 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.6857 | 2,665 | 0.3804 | 0.4228 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 1.0000 | 8,637 | 0.1165 | 0.1295 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.7274 | 2,167 | 0.4632 | 0.4965 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 1.0000 | 6,184 | 0.1609 | 0.1801 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.7776 | 1,744 | 0.5731 | 0.6134 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 1.0000 | 4,055 | 0.2435 | 0.2768 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.8324 | 1,386 | 0.7193 | 0.7623 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 1.0000 | 2,466 | 0.3961 | 0.4599 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.8907 | 1,060 | 0.9362 | 1.0099 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 1.0000 | 1,413 | 0.6869 | 0.8131 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9416 | 760 | 1.3001 | 1.4258 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 10 | 1.0000 | 453 | 2.1308 | 2.5662 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 100 | 0.9785 | 338 | 2.8876 | 3.3117 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.9950 | 23,553 | 0.0423 | 0.0478 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.6201 | 7,727 | 0.1344 | 0.1522 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 1.0000 | 20,078 | 0.0497 | 0.0553 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.6511 | 6,497 | 0.1545 | 0.1746 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 1.0000 | 16,254 | 0.0615 | 0.0686 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.6856 | 5,586 | 0.1793 | 0.2040 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 1.0000 | 11,988 | 0.0833 | 0.0923 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.7264 | 4,629 | 0.2171 | 0.2360 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 1.0000 | 8,034 | 0.1230 | 0.1396 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.7729 | 3,681 | 0.2718 | 0.2959 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 1.0000 | 4,902 | 0.2000 | 0.2316 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.8182 | 2,713 | 0.3660 | 0.4049 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 1.0000 | 2,788 | 0.3471 | 0.4155 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.8600 | 1,862 | 0.5285 | 0.5966 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 1.0000 | 1,536 | 0.6294 | 0.7559 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.8893 | 1,176 | 0.8298 | 0.9545 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 10 | 1.0000 | 466 | 2.0712 | 2.5013 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 100 | 0.9021 | 420 | 2.3080 | 2.7322 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.9950 | 14,307 | 0.0697 | 0.0793 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.6201 | 5,027 | 0.1838 | 0.3027 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 1.0000 | 12,189 | 0.0821 | 0.0924 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.6511 | 3,111 | 0.3088 | 0.4758 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 1.0000 | 10,139 | 0.0990 | 0.1099 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.6857 | 2,062 | 0.4955 | 0.5468 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 1.0000 | 8,029 | 0.1251 | 0.1378 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.7274 | 1,751 | 0.5731 | 0.6163 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 1.0000 | 5,830 | 0.1707 | 0.1911 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.7776 | 1,483 | 0.6746 | 0.7132 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 1.0000 | 3,906 | 0.2526 | 0.2884 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8324 | 1,221 | 0.8160 | 0.8645 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 1.0000 | 2,405 | 0.4059 | 0.4729 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.8907 | 962 | 1.0334 | 1.1158 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 1.0000 | 1,393 | 0.6956 | 0.8223 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9416 | 707 | 1.3973 | 1.5263 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 10 | 1.0000 | 450 | 2.1489 | 2.5741 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9786 | 326 | 2.9938 | 3.4240 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.9950 | 24,905 | 0.0401 | 0.0451 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.6201 | 8,958 | 0.1177 | 0.1333 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 1.0000 | 23,739 | 0.0420 | 0.0474 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.6511 | 8,312 | 0.1220 | 0.1368 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 1.0000 | 18,424 | 0.0466 | 0.2072 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.6854 | 8,219 | 0.1215 | 0.1393 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 1.0000 | 19,697 | 0.0508 | 0.0568 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.7240 | 7,750 | 0.1294 | 0.1421 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 1.0000 | 16,528 | 0.0605 | 0.0668 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.7630 | 7,046 | 0.1418 | 0.1513 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 1.0000 | 12,591 | 0.0793 | 0.0882 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.7955 | 5,956 | 0.1678 | 0.1799 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 1.0000 | 9,040 | 0.1108 | 0.1194 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.8218 | 4,689 | 0.2130 | 0.2247 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 1.0000 | 6,115 | 0.1634 | 0.1744 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.8393 | 3,535 | 0.2828 | 0.2971 |
| PQ FP32 | nprobe=447, k_factor=4 | 10 | 1.0000 | 2,298 | 0.4356 | 0.4450 |
| PQ FP32 | nprobe=447, k_factor=4 | 100 | 0.8417 | 1,711 | 0.5840 | 0.6009 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.9950 | 16,875 | 0.0598 | 0.0658 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.6201 | 7,294 | 0.1286 | 0.2159 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 1.0000 | 15,964 | 0.0630 | 0.0695 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.6511 | 4,297 | 0.2238 | 0.3651 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 1.0000 | 14,908 | 0.0671 | 0.0752 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.6857 | 2,764 | 0.3713 | 0.4084 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 1.0000 | 13,393 | 0.0747 | 0.0823 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.7274 | 2,586 | 0.3881 | 0.4293 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 1.0000 | 11,459 | 0.0871 | 0.0953 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.7773 | 2,544 | 0.3934 | 0.4220 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 1.0000 | 9,113 | 0.1096 | 0.1184 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8304 | 2,398 | 0.4176 | 0.4439 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 1.0000 | 6,653 | 0.1497 | 0.1647 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.8831 | 2,144 | 0.4661 | 0.4886 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 1.0000 | 4,831 | 0.2070 | 0.2170 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9236 | 1,797 | 0.5544 | 0.6016 |
| PQ FP32 | nprobe=447, k_factor=16 | 10 | 1.0000 | 2,043 | 0.4895 | 0.5031 |
| PQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9460 | 1,065 | 0.9385 | 0.9635 |
| IVFFlat | nprobe=1 | 10 | 0.9950 | 18,243 | 0.0562 | 0.0710 |
| IVFFlat | nprobe=1 | 100 | 0.6201 | 14,355 | 0.0719 | 0.0909 |
| IVFFlat | nprobe=2 | 10 | 1.0000 | 12,956 | 0.0774 | 0.1055 |
| IVFFlat | nprobe=2 | 100 | 0.6511 | 10,641 | 0.0938 | 0.1267 |
| IVFFlat | nprobe=4 | 10 | 1.0000 | 8,294 | 0.1185 | 0.1598 |
| IVFFlat | nprobe=4 | 100 | 0.6857 | 7,212 | 0.1376 | 0.1824 |
| IVFFlat | nprobe=8 | 10 | 1.0000 | 4,750 | 0.2097 | 0.2636 |
| IVFFlat | nprobe=8 | 100 | 0.7274 | 4,341 | 0.2284 | 0.2838 |
| IVFFlat | nprobe=16 | 10 | 1.0000 | 2,578 | 0.3909 | 0.4603 |
| IVFFlat | nprobe=16 | 100 | 0.7778 | 2,441 | 0.4085 | 0.4918 |
| IVFFlat | nprobe=32 | 10 | 1.0000 | 1,339 | 0.7467 | 0.8450 |
| IVFFlat | nprobe=32 | 100 | 0.8332 | 1,300 | 0.7680 | 0.8685 |
| IVFFlat | nprobe=64 | 10 | 1.0000 | 687 | 1.4578 | 1.6074 |
| IVFFlat | nprobe=64 | 100 | 0.8941 | 675 | 1.4823 | 1.6203 |
| IVFFlat | nprobe=128 | 10 | 1.0000 | 349 | 2.8710 | 3.0748 |
| IVFFlat | nprobe=128 | 100 | 0.9509 | 346 | 2.8955 | 3.0905 |
| IVFFlat | nprobe=447 | 10 | 1.0000 | 101 | 9.8592 | 9.8963 |
| IVFFlat | nprobe=447 | 100 | 1.0000 | 101 | 9.8834 | 9.9262 |
| HNSWFlat | efSearch=16 | 10 | 0.9825 | 24,450 | 0.0385 | 0.0689 |
| HNSWFlat | efSearch=16 | 100 | 0.5887 | 16,844 | 0.0565 | 0.0984 |
| HNSWFlat | efSearch=64 | 10 | 0.9950 | 9,499 | 0.1038 | 0.1448 |
| HNSWFlat | efSearch=64 | 100 | 0.6694 | 8,125 | 0.1203 | 0.1702 |
| HNSWFlat | efSearch=256 | 10 | 0.9990 | 1,971 | 0.5068 | 0.5462 |
| HNSWFlat | efSearch=256 | 100 | 0.7949 | 1,911 | 0.5218 | 0.5757 |
| HNSWFlat | efSearch=1024 | 10 | 1.0000 | 408 | 2.4528 | 2.5323 |
| HNSWFlat | efSearch=1024 | 100 | 0.8614 | 406 | 2.4623 | 2.5363 |
| USearch FP16 | expansion_search=16 | 10 | 0.9800 | 16,626 | 0.0580 | 0.0944 |
| USearch FP16 | expansion_search=16 | 100 | 0.7305 | 4,566 | 0.2182 | 0.2775 |
| USearch FP16 | expansion_search=64 | 10 | 1.0000 | 7,852 | 0.1253 | 0.1869 |
| USearch FP16 | expansion_search=64 | 100 | 0.7305 | 4,450 | 0.2231 | 0.2905 |
| USearch FP16 | expansion_search=256 | 10 | 1.0000 | 1,647 | 0.6071 | 0.6822 |
| USearch FP16 | expansion_search=256 | 100 | 0.8177 | 1,646 | 0.6072 | 0.6900 |
| USearch FP16 | expansion_search=1024 | 10 | 1.0000 | 432 | 2.3116 | 2.4604 |
| USearch FP16 | expansion_search=1024 | 100 | 0.8959 | 429 | 2.3185 | 2.5635 |
| FlatIP | exhaustive | 10 | 1.0000 | 106 | 9.4579 | 9.4967 |
| FlatIP | exhaustive | 100 | 1.0000 | 105 | 9.5196 | 9.5521 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.8835 | 24,094 | 0.0414 | 0.0460 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.6200 | 16,180 | 0.0618 | 0.0686 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.8895 | 20,903 | 0.0477 | 0.0523 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.6481 | 14,017 | 0.0715 | 0.0798 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.8885 | 18,761 | 0.0532 | 0.0586 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.6626 | 12,680 | 0.0788 | 0.0873 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.8890 | 17,049 | 0.0586 | 0.0648 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.6733 | 11,713 | 0.0854 | 0.0958 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.8885 | 14,499 | 0.0689 | 0.0756 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.6873 | 10,191 | 0.0987 | 0.1091 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.8895 | 12,631 | 0.0791 | 0.0880 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.6934 | 9,129 | 0.1098 | 0.1197 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.8890 | 10,092 | 0.0981 | 0.1116 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.6976 | 7,506 | 0.1328 | 0.1482 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.8880 | 8,409 | 0.1173 | 0.1338 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.6982 | 6,556 | 0.1513 | 0.1700 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.8880 | 6,324 | 0.1550 | 0.1801 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.6932 | 5,144 | 0.1924 | 0.2184 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.8880 | 5,073 | 0.1921 | 0.2268 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.6885 | 4,250 | 0.2311 | 0.2676 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.8885 | 3,653 | 0.2661 | 0.3185 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.6813 | 3,183 | 0.3079 | 0.3591 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.8885 | 2,860 | 0.3381 | 0.4060 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.6760 | 2,555 | 0.3805 | 0.4490 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.8890 | 2,004 | 0.4805 | 0.5844 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.6691 | 1,838 | 0.5275 | 0.6303 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.8885 | 1,554 | 0.6191 | 0.7540 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.6644 | 1,448 | 0.6652 | 0.8030 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.8885 | 1,065 | 0.9028 | 1.1004 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.6589 | 1,015 | 0.9494 | 1.1501 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.8885 | 807 | 1.1904 | 1.4546 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.6531 | 775 | 1.2421 | 1.5050 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 10 | 0.8885 | 648 | 1.4836 | 1.8071 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 100 | 0.6501 | 627 | 1.5356 | 1.8610 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 10 | 0.8880 | 468 | 2.0529 | 2.4995 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 100 | 0.6474 | 456 | 2.1076 | 2.5509 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.9950 | 21,023 | 0.0475 | 0.0518 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.6201 | 9,254 | 0.1093 | 0.1265 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 1.0000 | 18,189 | 0.0548 | 0.0615 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.6511 | 7,639 | 0.1312 | 0.1475 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 1.0000 | 16,381 | 0.0611 | 0.0673 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.6701 | 6,868 | 0.1459 | 0.1646 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 1.0000 | 14,990 | 0.0667 | 0.0743 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.6856 | 6,216 | 0.1604 | 0.1822 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 1.0000 | 12,854 | 0.0778 | 0.0859 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.7101 | 5,604 | 0.1791 | 0.1966 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 1.0000 | 11,323 | 0.0882 | 0.0973 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.7267 | 5,071 | 0.1977 | 0.2166 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 1.0000 | 9,168 | 0.1081 | 0.1230 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.7517 | 4,378 | 0.2282 | 0.2482 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 1.0000 | 7,750 | 0.1272 | 0.1448 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.7738 | 3,959 | 0.2521 | 0.2761 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 1.0000 | 5,918 | 0.1652 | 0.1924 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.7985 | 3,296 | 0.3024 | 0.3340 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 1.0000 | 4,801 | 0.2037 | 0.2377 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.8186 | 2,850 | 0.3491 | 0.3860 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 1.0000 | 3,497 | 0.2784 | 0.3285 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.8431 | 2,288 | 0.4312 | 0.4849 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 1.0000 | 2,763 | 0.3500 | 0.4195 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.8575 | 1,930 | 0.5082 | 0.5801 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 1.0000 | 1,948 | 0.4957 | 0.5990 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.8775 | 1,469 | 0.6653 | 0.7708 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 1.0000 | 1,522 | 0.6331 | 0.7684 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.8870 | 1,199 | 0.8102 | 0.9449 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 1.0000 | 1,049 | 0.9159 | 1.1134 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.8962 | 877 | 1.1063 | 1.3060 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 1.0000 | 798 | 1.2047 | 1.4642 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.8972 | 690 | 1.4022 | 1.6699 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 10 | 1.0000 | 642 | 1.4961 | 1.8226 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 100 | 0.8977 | 568 | 1.7028 | 2.0244 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 10 | 1.0000 | 465 | 2.0686 | 2.5164 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 100 | 0.8973 | 424 | 2.2813 | 2.7246 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.9950 | 14,698 | 0.0683 | 0.0758 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.6201 | 5,959 | 0.1591 | 0.2363 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 1.0000 | 12,526 | 0.0801 | 0.0889 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.6511 | 3,864 | 0.2528 | 0.3605 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 1.0000 | 11,203 | 0.0892 | 0.1004 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.6701 | 3,005 | 0.3361 | 0.4033 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 1.0000 | 10,323 | 0.0974 | 0.1094 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.6857 | 2,623 | 0.3856 | 0.4324 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 1.0000 | 9,042 | 0.1112 | 0.1224 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.7105 | 2,311 | 0.4339 | 0.4711 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 1.0000 | 8,130 | 0.1235 | 0.1362 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.7273 | 2,123 | 0.4727 | 0.5057 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 1.0000 | 6,805 | 0.1466 | 0.1632 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.7536 | 1,885 | 0.5308 | 0.5688 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 1.0000 | 5,838 | 0.1704 | 0.1933 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.7776 | 1,727 | 0.5786 | 0.6149 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 1.0000 | 4,713 | 0.2098 | 0.2383 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.8069 | 1,507 | 0.6627 | 0.7074 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 1.0000 | 3,922 | 0.2517 | 0.2874 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.8322 | 1,374 | 0.7260 | 0.7759 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 1.0000 | 2,987 | 0.3279 | 0.3813 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.8691 | 1,182 | 0.8422 | 0.9030 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 1.0000 | 2,407 | 0.4052 | 0.4741 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.8917 | 1,048 | 0.9484 | 1.0287 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 1.0000 | 1,762 | 0.5500 | 0.6523 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.9240 | 868 | 1.1394 | 1.2521 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 1.0000 | 1,401 | 0.6907 | 0.8281 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9419 | 753 | 1.3090 | 1.4493 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 1.0000 | 986 | 0.9787 | 1.1803 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9634 | 596 | 1.6502 | 1.8692 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 1.0000 | 759 | 1.2702 | 1.5341 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9717 | 497 | 1.9673 | 2.2378 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 10 | 1.0000 | 616 | 1.5638 | 1.8890 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 100 | 0.9761 | 428 | 2.2880 | 2.6206 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 10 | 1.0000 | 450 | 2.1376 | 2.5878 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 100 | 0.9780 | 337 | 2.8917 | 3.3425 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.9950 | 7,993 | 0.1203 | 0.1649 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 1.0000 | 5,880 | 0.1707 | 0.1938 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 1.0000 | 5,275 | 0.1900 | 0.2143 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 1.0000 | 4,868 | 0.2054 | 0.2344 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 1.0000 | 4,307 | 0.2328 | 0.2541 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 1.0000 | 3,891 | 0.2581 | 0.2803 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 1.0000 | 3,460 | 0.2888 | 0.3142 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 1.0000 | 3,132 | 0.3191 | 0.3465 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 1.0000 | 2,664 | 0.3737 | 0.4088 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 1.0000 | 2,338 | 0.4258 | 0.4673 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 1.0000 | 1,921 | 0.5160 | 0.5715 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 1.0000 | 1,646 | 0.5996 | 0.6711 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 1.0000 | 1,290 | 0.7599 | 0.8675 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 1.0000 | 1,074 | 0.9093 | 1.0411 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 1.0000 | 803 | 1.2115 | 1.4272 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 1.0000 | 640 | 1.5153 | 1.7816 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=64 | 10 | 1.0000 | 534 | 1.8182 | 2.1444 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 10 | 1.0000 | 403 | 2.4033 | 2.8489 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=32 | 100 | 0.9920 | 269 | 3.6545 | 4.1099 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.5085 | 4,292 | 0.2322 | 0.2385 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.3124 | 4,078 | 0.2455 | 0.2524 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.7200 | 4,206 | 0.2370 | 0.2431 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.4630 | 3,964 | 0.2518 | 0.2582 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.8095 | 4,146 | 0.2405 | 0.2462 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.5482 | 3,891 | 0.2564 | 0.2641 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.8555 | 4,089 | 0.2440 | 0.2500 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.5897 | 3,815 | 0.2610 | 0.2828 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.8835 | 3,966 | 0.2519 | 0.2587 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.6298 | 3,711 | 0.2691 | 0.2798 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.8900 | 3,863 | 0.2585 | 0.2668 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.6521 | 3,577 | 0.2798 | 0.2892 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.8940 | 3,661 | 0.2722 | 0.2841 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.6831 | 3,382 | 0.2955 | 0.3073 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.8930 | 3,477 | 0.2862 | 0.3018 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.7017 | 3,192 | 0.3125 | 0.3296 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.8925 | 3,169 | 0.3130 | 0.3352 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.7240 | 2,930 | 0.3388 | 0.3617 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.8930 | 2,910 | 0.3390 | 0.3712 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.7347 | 2,687 | 0.3686 | 0.3997 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.8940 | 2,513 | 0.3907 | 0.4372 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.7400 | 2,329 | 0.4234 | 0.4678 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.8935 | 2,208 | 0.4432 | 0.5021 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.7373 | 2,053 | 0.4784 | 0.5361 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.8935 | 1,786 | 0.5431 | 0.6330 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.7297 | 1,675 | 0.5802 | 0.6708 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.8930 | 1,509 | 0.6402 | 0.7614 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.7198 | 1,429 | 0.6776 | 0.7983 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.8935 | 1,148 | 0.8373 | 1.0217 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.7071 | 1,097 | 0.8766 | 1.0607 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.8935 | 928 | 1.0315 | 1.2798 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.6957 | 894 | 1.0748 | 1.3183 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.8935 | 779 | 1.2271 | 1.5342 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.6889 | 754 | 1.2698 | 1.5758 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.8930 | 526 | 1.8087 | 2.3108 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.6763 | 514 | 1.8517 | 2.3499 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.8935 | 287 | 3.2945 | 4.2800 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.6613 | 284 | 3.3459 | 4.3295 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.8940 | 151 | 6.2941 | 8.2409 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.6528 | 150 | 6.3440 | 8.2887 |
| RaBitQ FP16, matched bytes | nprobe=4558, k_factor=1 | 10 | 0.8940 | 65 | 14.7623 | 19.0189 |
| RaBitQ FP16, matched bytes | nprobe=4558, k_factor=1 | 100 | 0.6505 | 64 | 14.7774 | 19.0606 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.5190 | 4,217 | 0.2368 | 0.2418 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.3124 | 3,907 | 0.2556 | 0.2707 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.7585 | 4,123 | 0.2419 | 0.2472 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.4630 | 3,733 | 0.2681 | 0.2806 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.8780 | 4,059 | 0.2456 | 0.2513 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.5482 | 3,634 | 0.2745 | 0.2919 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.9415 | 3,998 | 0.2497 | 0.2557 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.5898 | 3,524 | 0.2812 | 0.3171 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.9860 | 3,863 | 0.2586 | 0.2670 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.6302 | 3,322 | 0.2978 | 0.3310 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.9950 | 3,772 | 0.2643 | 0.2738 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.6535 | 3,115 | 0.3229 | 0.3472 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 1.0000 | 3,573 | 0.2792 | 0.2915 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.6886 | 2,861 | 0.3505 | 0.3675 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 1.0000 | 3,396 | 0.2929 | 0.3086 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.7140 | 2,681 | 0.3735 | 0.3946 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 1.0000 | 3,095 | 0.3203 | 0.3438 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.7510 | 2,430 | 0.4108 | 0.4410 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 1.0000 | 2,846 | 0.3469 | 0.3771 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.7782 | 2,248 | 0.4429 | 0.4781 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 1.0000 | 2,458 | 0.3999 | 0.4450 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.8154 | 1,950 | 0.5080 | 0.5571 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 1.0000 | 2,161 | 0.4522 | 0.5129 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.8413 | 1,742 | 0.5663 | 0.6273 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 1.0000 | 1,748 | 0.5553 | 0.6445 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.8747 | 1,430 | 0.6797 | 0.7705 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 1.0000 | 1,485 | 0.6501 | 0.7728 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.8948 | 1,242 | 0.7858 | 0.9057 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 1.0000 | 1,133 | 0.8476 | 1.0344 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.9130 | 980 | 0.9881 | 1.1689 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 1.0000 | 917 | 1.0453 | 1.2881 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.9190 | 810 | 1.1914 | 1.4370 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 1.0000 | 770 | 1.2402 | 1.5491 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.9235 | 691 | 1.3903 | 1.7012 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 1.0000 | 522 | 1.8192 | 2.3278 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.9242 | 482 | 1.9839 | 2.4761 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 1.0000 | 286 | 3.3139 | 4.2899 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.9131 | 273 | 3.4965 | 4.4607 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 1.0000 | 151 | 6.3042 | 8.2328 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.9036 | 146 | 6.4912 | 8.4243 |
| RaBitQ FP16, matched bytes | nprobe=4558, k_factor=4 | 10 | 1.0000 | 65 | 14.7482 | 19.0644 |
| RaBitQ FP16, matched bytes | nprobe=4558, k_factor=4 | 100 | 0.9015 | 64 | 14.9688 | 19.2764 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.5190 | 4,039 | 0.2483 | 0.2577 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.3124 | 3,551 | 0.2816 | 0.3010 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.7585 | 3,854 | 0.2594 | 0.2689 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.4630 | 3,380 | 0.2952 | 0.3120 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.8780 | 3,800 | 0.2629 | 0.2726 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.5482 | 3,286 | 0.3033 | 0.3266 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.9415 | 3,750 | 0.2664 | 0.2744 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.5898 | 3,189 | 0.3103 | 0.3640 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.9860 | 3,617 | 0.2762 | 0.2870 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.6302 | 2,968 | 0.3295 | 0.3993 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.9950 | 3,503 | 0.2858 | 0.2954 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.6535 | 2,758 | 0.3608 | 0.4286 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 1.0000 | 3,302 | 0.3031 | 0.3156 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.6886 | 2,430 | 0.4087 | 0.4873 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 1.0000 | 3,120 | 0.3201 | 0.3375 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.7140 | 2,158 | 0.4619 | 0.5378 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 1.0000 | 2,836 | 0.3505 | 0.3751 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.7511 | 1,800 | 0.5553 | 0.6656 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 1.0000 | 2,613 | 0.3793 | 0.4108 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.7788 | 1,554 | 0.6465 | 0.7109 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 1.0000 | 2,262 | 0.4367 | 0.4824 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.8167 | 1,323 | 0.7536 | 0.8166 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 1.0000 | 1,990 | 0.4941 | 0.5535 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.8439 | 1,194 | 0.8334 | 0.9087 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 1.0000 | 1,634 | 0.5959 | 0.6861 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.8829 | 1,010 | 0.9789 | 1.0756 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 1.0000 | 1,395 | 0.6961 | 0.8159 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.9090 | 889 | 1.1087 | 1.2383 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 1.0000 | 1,077 | 0.8959 | 1.0765 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.9399 | 727 | 1.3479 | 1.5221 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 1.0000 | 878 | 1.0964 | 1.3373 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.9556 | 621 | 1.5706 | 1.8177 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 1.0000 | 742 | 1.2931 | 1.6010 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.9667 | 544 | 1.7905 | 2.0947 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 1.0000 | 509 | 1.8763 | 2.3694 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9811 | 400 | 2.4141 | 2.9012 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 1.0000 | 282 | 3.3686 | 4.3595 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9856 | 241 | 3.9751 | 4.9406 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 1.0000 | 149 | 6.3649 | 8.3082 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9826 | 135 | 7.0473 | 8.9813 |
| RaBitQ FP16, matched bytes | nprobe=4558, k_factor=16 | 10 | 1.0000 | 64 | 14.8235 | 19.1254 |
| RaBitQ FP16, matched bytes | nprobe=4558, k_factor=16 | 100 | 0.9803 | 61 | 15.5897 | 19.8762 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.5190 | 3,849 | 0.2601 | 0.2745 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.7585 | 3,697 | 0.2705 | 0.2829 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.8780 | 3,600 | 0.2770 | 0.2946 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.9415 | 3,481 | 0.2847 | 0.3226 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.9860 | 3,277 | 0.3002 | 0.3572 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.9950 | 3,047 | 0.3267 | 0.3834 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 1.0000 | 2,695 | 0.3719 | 0.4076 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 1.0000 | 2,468 | 0.4091 | 0.4334 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 1.0000 | 2,215 | 0.4513 | 0.4826 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 1.0000 | 2,040 | 0.4884 | 0.5255 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 1.0000 | 1,780 | 0.5580 | 0.6071 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 1.0000 | 1,596 | 0.6195 | 0.6819 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 1.0000 | 1,326 | 0.7407 | 0.8247 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 1.0000 | 1,148 | 0.8517 | 0.9685 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 1.0000 | 916 | 1.0606 | 1.2390 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 1.0000 | 762 | 1.2705 | 1.5133 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 1.0000 | 656 | 1.4704 | 1.7766 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 1.0000 | 463 | 2.0706 | 2.5580 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 1.0000 | 266 | 3.5823 | 4.5529 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 1.0000 | 144 | 6.5990 | 8.5319 |
| RaBitQ FP16, matched bytes | nprobe=4558, k_factor=64 | 10 | 1.0000 | 63 | 15.1104 | 19.4065 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=32 | 100 | 0.9941 | 211 | 4.5735 | 5.5327 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=32 | 100 | 0.9943 | 124 | 7.7229 | 9.6632 |
| RaBitQ FP16, matched bytes | nprobe=4558, k_factor=32 | 100 | 0.9929 | 58 | 16.4063 | 20.6956 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=10 | 10 | 0.8545 | 48,451 | 0.0205 | 0.0244 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=40 | 10 | 0.9685 | 44,341 | 0.0225 | 0.0278 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=160 | 10 | 0.9685 | 37,958 | 0.0263 | 0.0347 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=640 | 10 | 0.9685 | 37,802 | 0.0262 | 0.0336 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=100 | 100 | 0.5046 | 36,435 | 0.0275 | 0.0337 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=400 | 100 | 0.5046 | 34,175 | 0.0293 | 0.0366 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=1600 | 100 | 0.5046 | 34,235 | 0.0293 | 0.0380 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=6400 | 100 | 0.5046 | 34,126 | 0.0293 | 0.0357 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=10 | 10 | 0.8735 | 44,074 | 0.0226 | 0.0266 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=40 | 10 | 0.9885 | 40,108 | 0.0248 | 0.0288 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=160 | 10 | 0.9885 | 31,802 | 0.0312 | 0.0375 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=640 | 10 | 0.9885 | 25,385 | 0.0386 | 0.0525 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=100 | 100 | 0.5667 | 32,132 | 0.0310 | 0.0366 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=400 | 100 | 0.5676 | 23,754 | 0.0419 | 0.0555 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=1600 | 100 | 0.5676 | 23,480 | 0.0418 | 0.0574 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=6400 | 100 | 0.5676 | 23,534 | 0.0418 | 0.0573 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=10 | 10 | 0.8825 | 32,189 | 0.0310 | 0.0355 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=40 | 10 | 0.9995 | 29,092 | 0.0342 | 0.0402 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=160 | 10 | 0.9995 | 22,761 | 0.0438 | 0.0503 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=640 | 10 | 0.9995 | 14,122 | 0.0704 | 0.0843 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=100 | 100 | 0.6385 | 23,501 | 0.0424 | 0.0482 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=400 | 100 | 0.6510 | 16,446 | 0.0605 | 0.0709 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=1600 | 100 | 0.6510 | 9,317 | 0.1067 | 0.1353 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=6400 | 100 | 0.6510 | 9,456 | 0.1046 | 0.1387 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=10 | 10 | 0.8825 | 14,543 | 0.0686 | 0.0776 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=40 | 10 | 0.9995 | 13,660 | 0.0730 | 0.0810 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=160 | 10 | 0.9995 | 11,187 | 0.0893 | 0.0991 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=640 | 10 | 0.9995 | 7,878 | 0.1265 | 0.1406 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=100 | 100 | 0.7115 | 11,760 | 0.0847 | 0.0934 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=400 | 100 | 0.7839 | 8,748 | 0.1139 | 0.1275 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=1600 | 100 | 0.7861 | 5,185 | 0.1925 | 0.2161 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=6400 | 100 | 0.7861 | 2,332 | 0.4290 | 0.4758 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=10 | 10 | 0.8825 | 1,028 | 0.9721 | 0.9871 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=40 | 10 | 1.0000 | 1,024 | 0.9768 | 0.9935 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=160 | 10 | 1.0000 | 1,001 | 0.9989 | 1.0162 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=640 | 10 | 1.0000 | 950 | 1.0522 | 1.0702 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=100 | 100 | 0.8083 | 1,009 | 0.9913 | 1.0068 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=400 | 100 | 0.9818 | 969 | 1.0315 | 1.0480 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=1600 | 100 | 0.9996 | 882 | 1.1329 | 1.1644 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=6400 | 100 | 1.0000 | 644 | 1.5505 | 1.6372 |

## Per-topic 10×

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 0.9990 | 2,014 | 0.5243 | 0.8378 |
| Hinny | auto | 100 | 0.9976 | 1,218 | 0.8872 | 1.4867 |
| Hinny | nprobe=1 | 10 | 0.3120 | 12,302 | 0.0991 | 0.1241 |
| Hinny | nprobe=1 | 100 | 0.3168 | 6,782 | 0.1624 | 0.2015 |
| Hinny | nprobe=2 | 10 | 0.3830 | 10,320 | 0.1146 | 0.1635 |
| Hinny | nprobe=2 | 100 | 0.3821 | 5,713 | 0.1901 | 0.2595 |
| Hinny | nprobe=3 | 10 | 0.4060 | 9,280 | 0.1247 | 0.1881 |
| Hinny | nprobe=3 | 100 | 0.4049 | 5,129 | 0.2160 | 0.2998 |
| Hinny | nprobe=4 | 10 | 0.4245 | 8,532 | 0.1324 | 0.2035 |
| Hinny | nprobe=4 | 100 | 0.4198 | 4,745 | 0.2308 | 0.3276 |
| Hinny | nprobe=6 | 10 | 0.4740 | 7,570 | 0.1494 | 0.2312 |
| Hinny | nprobe=6 | 100 | 0.4621 | 4,216 | 0.2656 | 0.3768 |
| Hinny | nprobe=8 | 10 | 0.5050 | 6,882 | 0.1653 | 0.2646 |
| Hinny | nprobe=8 | 100 | 0.4904 | 3,847 | 0.2911 | 0.4352 |
| Hinny | nprobe=12 | 10 | 0.5650 | 5,946 | 0.1907 | 0.2985 |
| Hinny | nprobe=12 | 100 | 0.5412 | 3,333 | 0.3425 | 0.5026 |
| Hinny | nprobe=16 | 10 | 0.5935 | 5,334 | 0.2126 | 0.3395 |
| Hinny | nprobe=16 | 100 | 0.5726 | 3,009 | 0.3842 | 0.5731 |
| Hinny | nprobe=24 | 10 | 0.6805 | 4,620 | 0.2438 | 0.3896 |
| Hinny | nprobe=24 | 100 | 0.6528 | 2,614 | 0.4450 | 0.6478 |
| Hinny | nprobe=32 | 10 | 0.7420 | 4,168 | 0.2725 | 0.4220 |
| Hinny | nprobe=32 | 100 | 0.7007 | 2,364 | 0.4876 | 0.7245 |
| Hinny | nprobe=48 | 10 | 0.8200 | 3,588 | 0.3039 | 0.4952 |
| Hinny | nprobe=48 | 100 | 0.7710 | 2,046 | 0.5599 | 0.8512 |
| Hinny | nprobe=64 | 10 | 0.8825 | 3,214 | 0.3328 | 0.5798 |
| Hinny | nprobe=64 | 100 | 0.8312 | 1,839 | 0.5952 | 0.9599 |
| Hinny | nprobe=96 | 10 | 0.9710 | 2,718 | 0.3874 | 0.6443 |
| Hinny | nprobe=96 | 100 | 0.9394 | 1,577 | 0.7121 | 1.1245 |
| Hinny | nprobe=128 | 10 | 0.9915 | 2,404 | 0.4359 | 0.7299 |
| Hinny | nprobe=128 | 100 | 0.9780 | 1,416 | 0.7717 | 1.2464 |
| Hinny | nprobe=192 | 10 | 0.9990 | 2,011 | 0.5239 | 0.8412 |
| Hinny | nprobe=192 | 100 | 0.9976 | 1,220 | 0.8818 | 1.4712 |
| Hinny | nprobe=256 | 10 | 0.9990 | 1,771 | 0.6049 | 0.9364 |
| Hinny | nprobe=256 | 100 | 0.9994 | 1,112 | 0.9741 | 1.5624 |
| Hinny | nprobe=320 | 10 | 0.9990 | 1,612 | 0.6713 | 1.0217 |
| Hinny | nprobe=320 | 100 | 0.9994 | 1,034 | 1.0450 | 1.7154 |
| Hinny | nprobe=632 | 10 | 0.9990 | 1,350 | 0.8227 | 1.2302 |
| Hinny | nprobe=632 | 100 | 0.9994 | 902 | 1.2318 | 1.8979 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.4520 | 24,110 | 0.0414 | 0.0473 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.5827 | 9,830 | 0.1049 | 0.1228 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 0.5115 | 20,246 | 0.0493 | 0.0559 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.6373 | 7,837 | 0.1272 | 0.1543 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 0.5595 | 16,276 | 0.0612 | 0.0696 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.6881 | 6,537 | 0.1533 | 0.1834 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 0.6080 | 12,024 | 0.0828 | 0.0937 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.7405 | 5,253 | 0.1910 | 0.2268 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 0.6335 | 8,103 | 0.1234 | 0.1385 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.7987 | 4,044 | 0.2475 | 0.2874 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 0.6315 | 4,947 | 0.2020 | 0.2285 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.8270 | 2,878 | 0.3485 | 0.4006 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 0.6435 | 2,844 | 0.3488 | 0.3881 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.8445 | 1,946 | 0.5144 | 0.5697 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 0.6360 | 1,566 | 0.6332 | 0.6996 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.8389 | 1,220 | 0.8166 | 0.8960 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 10 | 0.6350 | 478 | 2.0748 | 2.2683 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 100 | 0.8309 | 433 | 2.2967 | 2.4766 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.5340 | 16,151 | 0.0629 | 0.0718 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.5828 | 5,927 | 0.1656 | 0.2695 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 0.6060 | 13,667 | 0.0730 | 0.0881 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.6381 | 3,907 | 0.2550 | 0.3704 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 0.6730 | 11,099 | 0.0897 | 0.1104 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.6921 | 2,663 | 0.3833 | 0.4365 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 0.7445 | 8,533 | 0.1171 | 0.1415 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.7556 | 2,153 | 0.4626 | 0.5227 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 0.8130 | 6,114 | 0.1642 | 0.1883 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.8369 | 1,756 | 0.5674 | 0.6444 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 0.8350 | 4,020 | 0.2496 | 0.2793 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.8899 | 1,377 | 0.7256 | 0.8160 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 0.8575 | 2,475 | 0.4046 | 0.4453 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.9317 | 1,043 | 0.9577 | 1.0496 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 0.8535 | 1,432 | 0.6959 | 0.7607 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9449 | 749 | 1.3343 | 1.4421 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 10 | 0.8505 | 462 | 2.1453 | 2.3408 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 100 | 0.9449 | 341 | 2.9234 | 3.1102 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.4520 | 23,220 | 0.0430 | 0.0497 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.5827 | 7,621 | 0.1376 | 0.1607 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 0.5115 | 19,640 | 0.0508 | 0.0574 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.6374 | 6,324 | 0.1594 | 0.1858 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 0.5595 | 15,809 | 0.0630 | 0.0715 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.6881 | 5,487 | 0.1828 | 0.2160 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 0.6080 | 11,740 | 0.0848 | 0.0969 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.7406 | 4,552 | 0.2185 | 0.2549 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 0.6335 | 7,956 | 0.1255 | 0.1412 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.7987 | 3,646 | 0.2740 | 0.3165 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 0.6315 | 4,900 | 0.2037 | 0.2273 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.8270 | 2,670 | 0.3753 | 0.4267 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 0.6435 | 2,812 | 0.3527 | 0.3940 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.8446 | 1,840 | 0.5430 | 0.6054 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 0.6360 | 1,559 | 0.6364 | 0.7016 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.8390 | 1,179 | 0.8461 | 0.9223 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 10 | 0.6350 | 477 | 2.0787 | 2.2720 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 100 | 0.8309 | 427 | 2.3324 | 2.5123 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.5345 | 13,983 | 0.0723 | 0.0829 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.5828 | 4,811 | 0.1987 | 0.3558 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 0.6065 | 12,024 | 0.0829 | 0.0993 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.6382 | 3,068 | 0.3232 | 0.4790 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 0.6735 | 9,992 | 0.0997 | 0.1213 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.6922 | 2,070 | 0.4940 | 0.5505 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 0.7450 | 7,785 | 0.1280 | 0.1536 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.7556 | 1,749 | 0.5714 | 0.6370 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 0.8135 | 5,746 | 0.1739 | 0.2011 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.8370 | 1,483 | 0.6744 | 0.7546 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 0.8355 | 3,833 | 0.2616 | 0.2914 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8899 | 1,209 | 0.8245 | 0.9227 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 0.8580 | 2,394 | 0.4177 | 0.4621 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9317 | 943 | 1.0586 | 1.1501 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 0.8540 | 1,400 | 0.7117 | 0.7706 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9449 | 697 | 1.4342 | 1.5341 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 10 | 0.8510 | 459 | 2.1620 | 2.3430 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9450 | 327 | 3.0452 | 3.5951 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.3555 | 24,621 | 0.0404 | 0.0476 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.5827 | 8,820 | 0.1212 | 0.1347 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.4025 | 23,399 | 0.0426 | 0.0476 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.6374 | 7,994 | 0.1270 | 0.1403 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.4300 | 21,824 | 0.0457 | 0.0515 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.6825 | 7,773 | 0.1296 | 0.1431 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.4500 | 19,521 | 0.0510 | 0.0585 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.7271 | 7,251 | 0.1386 | 0.1519 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.4675 | 16,503 | 0.0604 | 0.0675 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.7619 | 6,604 | 0.1518 | 0.1648 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.4640 | 12,793 | 0.0781 | 0.0870 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.7702 | 5,703 | 0.1752 | 0.1902 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.4645 | 9,066 | 0.1103 | 0.1194 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.7748 | 4,585 | 0.2181 | 0.2341 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.4635 | 6,159 | 0.1622 | 0.1741 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.7673 | 3,566 | 0.2807 | 0.2960 |
| PQ FP32 | nprobe=447, k_factor=4 | 10 | 0.4605 | 2,335 | 0.4278 | 0.4426 |
| PQ FP32 | nprobe=447, k_factor=4 | 100 | 0.7593 | 1,741 | 0.5742 | 0.5944 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.5315 | 16,115 | 0.0623 | 0.0697 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.5828 | 6,801 | 0.1385 | 0.2755 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 0.5970 | 15,597 | 0.0642 | 0.0713 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.6382 | 4,103 | 0.2398 | 0.3824 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 0.6525 | 14,596 | 0.0686 | 0.0752 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.6922 | 2,693 | 0.3781 | 0.4208 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 0.7080 | 12,857 | 0.0777 | 0.0889 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.7550 | 2,544 | 0.3953 | 0.4339 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 0.7465 | 11,477 | 0.0872 | 0.0973 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.8317 | 2,453 | 0.4080 | 0.4365 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 0.7485 | 9,259 | 0.1079 | 0.1197 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8736 | 2,285 | 0.4384 | 0.4651 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 0.7555 | 6,902 | 0.1454 | 0.1594 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9011 | 2,030 | 0.4922 | 0.5181 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 0.7585 | 4,959 | 0.2023 | 0.2161 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9017 | 1,728 | 0.5781 | 0.6092 |
| PQ FP32 | nprobe=447, k_factor=16 | 10 | 0.7530 | 2,100 | 0.4772 | 0.4921 |
| PQ FP32 | nprobe=447, k_factor=16 | 100 | 0.8948 | 1,068 | 0.9364 | 0.9716 |
| IVFFlat | nprobe=1 | 10 | 0.5350 | 17,757 | 0.0574 | 0.0811 |
| IVFFlat | nprobe=1 | 100 | 0.5828 | 14,040 | 0.0731 | 0.1025 |
| IVFFlat | nprobe=2 | 10 | 0.6090 | 12,642 | 0.0790 | 0.1197 |
| IVFFlat | nprobe=2 | 100 | 0.6382 | 10,472 | 0.0950 | 0.1413 |
| IVFFlat | nprobe=4 | 10 | 0.6815 | 8,068 | 0.1223 | 0.1799 |
| IVFFlat | nprobe=4 | 100 | 0.6922 | 7,039 | 0.1413 | 0.2075 |
| IVFFlat | nprobe=8 | 10 | 0.7640 | 4,729 | 0.2083 | 0.2809 |
| IVFFlat | nprobe=8 | 100 | 0.7557 | 4,325 | 0.2280 | 0.3076 |
| IVFFlat | nprobe=16 | 10 | 0.8595 | 2,596 | 0.3845 | 0.4876 |
| IVFFlat | nprobe=16 | 100 | 0.8393 | 2,461 | 0.4067 | 0.5155 |
| IVFFlat | nprobe=32 | 10 | 0.9110 | 1,340 | 0.7463 | 0.8796 |
| IVFFlat | nprobe=32 | 100 | 0.9000 | 1,302 | 0.7653 | 0.9196 |
| IVFFlat | nprobe=64 | 10 | 0.9650 | 688 | 1.4570 | 1.6261 |
| IVFFlat | nprobe=64 | 100 | 0.9570 | 678 | 1.4768 | 1.6645 |
| IVFFlat | nprobe=128 | 10 | 0.9910 | 350 | 2.8515 | 3.0521 |
| IVFFlat | nprobe=128 | 100 | 0.9859 | 347 | 2.8746 | 3.0830 |
| IVFFlat | nprobe=447 | 10 | 1.0000 | 101 | 9.8532 | 9.9057 |
| IVFFlat | nprobe=447 | 100 | 1.0000 | 101 | 9.8777 | 9.9346 |
| HNSWFlat | efSearch=16 | 10 | 0.5445 | 22,640 | 0.0409 | 0.0772 |
| HNSWFlat | efSearch=16 | 100 | 0.4675 | 16,537 | 0.0558 | 0.1063 |
| HNSWFlat | efSearch=64 | 10 | 0.7685 | 8,352 | 0.1166 | 0.2021 |
| HNSWFlat | efSearch=64 | 100 | 0.7003 | 7,203 | 0.1368 | 0.2286 |
| HNSWFlat | efSearch=256 | 10 | 0.8845 | 2,395 | 0.4001 | 0.5996 |
| HNSWFlat | efSearch=256 | 100 | 0.8258 | 2,327 | 0.4120 | 0.6128 |
| HNSWFlat | efSearch=1024 | 10 | 0.9440 | 427 | 2.3298 | 2.6116 |
| HNSWFlat | efSearch=1024 | 100 | 0.9131 | 425 | 2.3440 | 2.6213 |
| USearch FP16 | expansion_search=16 | 10 | 0.5655 | 15,790 | 0.0609 | 0.1052 |
| USearch FP16 | expansion_search=16 | 100 | 0.7365 | 5,030 | 0.1931 | 0.3742 |
| USearch FP16 | expansion_search=64 | 10 | 0.7330 | 6,807 | 0.1410 | 0.2700 |
| USearch FP16 | expansion_search=64 | 100 | 0.7365 | 4,963 | 0.1955 | 0.3738 |
| USearch FP16 | expansion_search=256 | 10 | 0.8780 | 2,170 | 0.4230 | 0.7366 |
| USearch FP16 | expansion_search=256 | 100 | 0.8275 | 2,171 | 0.4224 | 0.7342 |
| USearch FP16 | expansion_search=1024 | 10 | 0.9460 | 470 | 2.1073 | 2.5687 |
| USearch FP16 | expansion_search=1024 | 100 | 0.9197 | 470 | 2.1059 | 2.5911 |
| FlatIP | exhaustive | 10 | 1.0000 | 106 | 9.4499 | 9.4926 |
| FlatIP | exhaustive | 100 | 1.0000 | 105 | 9.5238 | 9.6185 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.2340 | 23,109 | 0.0424 | 0.0569 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.4531 | 14,703 | 0.0670 | 0.0910 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.2625 | 20,737 | 0.0480 | 0.0539 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.4907 | 13,745 | 0.0727 | 0.0838 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.2785 | 18,488 | 0.0538 | 0.0609 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.5071 | 12,430 | 0.0802 | 0.0959 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.2875 | 16,808 | 0.0593 | 0.0669 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.5181 | 11,468 | 0.0867 | 0.1022 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.2925 | 14,329 | 0.0695 | 0.0776 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.5281 | 10,002 | 0.1003 | 0.1158 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.2990 | 12,510 | 0.0795 | 0.0880 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.5331 | 8,952 | 0.1114 | 0.1299 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.3085 | 10,031 | 0.0990 | 0.1108 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.5430 | 7,507 | 0.1331 | 0.1494 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.3140 | 8,401 | 0.1187 | 0.1326 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.5464 | 6,451 | 0.1546 | 0.1741 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.3085 | 6,342 | 0.1568 | 0.1785 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.5437 | 5,014 | 0.1989 | 0.2228 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.3135 | 5,096 | 0.1955 | 0.2227 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.5445 | 4,204 | 0.2384 | 0.2656 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.3130 | 3,689 | 0.2692 | 0.3076 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.5411 | 3,162 | 0.3156 | 0.3521 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.3120 | 2,900 | 0.3407 | 0.3850 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.5375 | 2,562 | 0.3881 | 0.4320 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.3140 | 2,036 | 0.4870 | 0.5450 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.5304 | 1,825 | 0.5450 | 0.6062 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.3115 | 1,519 | 0.6540 | 0.7425 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.5262 | 1,460 | 0.6806 | 0.7533 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.3095 | 1,088 | 0.9100 | 1.0138 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.5210 | 1,027 | 0.9656 | 1.0600 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.3100 | 824 | 1.2004 | 1.3278 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.5198 | 787 | 1.2585 | 1.3852 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 10 | 0.3105 | 659 | 1.4949 | 1.8538 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 100 | 0.5191 | 639 | 1.5496 | 1.6875 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 10 | 0.3110 | 479 | 2.0675 | 2.2557 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 100 | 0.5190 | 465 | 2.1341 | 2.3188 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.4455 | 20,597 | 0.0484 | 0.0542 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.5827 | 9,101 | 0.1128 | 0.1325 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 0.4975 | 17,745 | 0.0564 | 0.0640 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.6375 | 7,387 | 0.1354 | 0.1608 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 0.5260 | 15,958 | 0.0626 | 0.0704 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.6676 | 6,716 | 0.1490 | 0.1795 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 0.5490 | 14,583 | 0.0684 | 0.0793 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.6873 | 6,047 | 0.1659 | 0.1983 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 0.5735 | 12,561 | 0.0795 | 0.0913 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.7161 | 5,525 | 0.1800 | 0.2113 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 0.5900 | 11,076 | 0.0899 | 0.1012 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.7389 | 5,065 | 0.1976 | 0.2321 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 0.6100 | 9,048 | 0.1103 | 0.1230 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.7769 | 4,394 | 0.2272 | 0.2626 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 0.6190 | 7,656 | 0.1303 | 0.1466 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.7985 | 3,914 | 0.2554 | 0.2954 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 0.6195 | 5,877 | 0.1694 | 0.1894 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.8137 | 3,270 | 0.3041 | 0.3576 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 0.6280 | 4,772 | 0.2084 | 0.2348 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.8282 | 2,826 | 0.3544 | 0.4088 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 0.6335 | 3,513 | 0.2825 | 0.3198 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.8360 | 2,271 | 0.4393 | 0.4959 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 0.6280 | 2,784 | 0.3559 | 0.4004 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.8385 | 1,917 | 0.5205 | 0.5764 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 0.6310 | 1,970 | 0.5027 | 0.5638 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.8343 | 1,471 | 0.6792 | 0.7468 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 0.6290 | 1,544 | 0.6430 | 0.7100 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.8320 | 1,209 | 0.8251 | 0.9126 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 0.6210 | 1,068 | 0.9275 | 1.0273 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.8273 | 881 | 1.1313 | 1.2439 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 0.6195 | 813 | 1.2166 | 1.3404 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.8246 | 698 | 1.4243 | 1.5516 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 10 | 0.6190 | 655 | 1.5097 | 1.6554 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 100 | 0.8224 | 578 | 1.7176 | 1.8674 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 10 | 0.6165 | 474 | 2.0915 | 2.2787 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 100 | 0.8215 | 429 | 2.3126 | 2.5051 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.5340 | 14,531 | 0.0697 | 0.0795 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.5828 | 5,676 | 0.1736 | 0.2747 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 0.6030 | 12,426 | 0.0806 | 0.0987 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.6381 | 3,794 | 0.2612 | 0.3776 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 0.6430 | 11,208 | 0.0892 | 0.1089 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.6698 | 2,976 | 0.3383 | 0.4158 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 0.6715 | 10,310 | 0.0966 | 0.1182 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.6921 | 2,618 | 0.3886 | 0.4420 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 0.7115 | 8,964 | 0.1121 | 0.1327 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.7265 | 2,291 | 0.4353 | 0.4936 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 0.7405 | 7,821 | 0.1281 | 0.1536 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.7555 | 2,117 | 0.4701 | 0.5324 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 0.7855 | 6,727 | 0.1487 | 0.1720 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.8054 | 1,883 | 0.5295 | 0.5893 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 0.8085 | 5,887 | 0.1704 | 0.1973 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.8374 | 1,729 | 0.5784 | 0.6543 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 0.8140 | 4,674 | 0.2130 | 0.2412 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.8649 | 1,509 | 0.6610 | 0.7461 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 0.8315 | 3,913 | 0.2557 | 0.2910 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.8908 | 1,350 | 0.7392 | 0.8252 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 0.8495 | 2,977 | 0.3358 | 0.3753 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.9172 | 1,141 | 0.8591 | 1.4269 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 0.8550 | 2,424 | 0.4124 | 0.4587 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.9315 | 1,033 | 0.9663 | 1.0676 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 0.8600 | 1,773 | 0.5614 | 0.6227 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.9405 | 858 | 1.1615 | 1.2736 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 0.8555 | 1,415 | 0.7042 | 0.7763 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9435 | 747 | 1.3379 | 1.4535 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 0.8500 | 999 | 0.9959 | 1.0934 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9437 | 594 | 1.6808 | 1.8180 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 0.8470 | 773 | 1.2833 | 1.4082 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9428 | 499 | 1.9976 | 2.1506 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 10 | 0.8465 | 629 | 1.5771 | 1.7126 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 100 | 0.9420 | 430 | 2.3148 | 2.4967 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 10 | 0.8465 | 459 | 2.1613 | 2.3462 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 100 | 0.9411 | 341 | 2.9212 | 3.1375 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.5345 | 7,802 | 0.1290 | 0.1714 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 0.6085 | 5,864 | 0.1734 | 0.2011 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 0.6505 | 5,208 | 0.1937 | 0.2284 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 0.6810 | 4,801 | 0.2085 | 0.2453 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 0.7250 | 4,285 | 0.2329 | 0.2713 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 0.7615 | 3,943 | 0.2542 | 0.2982 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 0.8175 | 3,467 | 0.2876 | 0.3347 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 0.8535 | 3,124 | 0.3207 | 0.3695 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 0.8740 | 2,649 | 0.3778 | 0.4379 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 0.9005 | 2,321 | 0.4314 | 0.4936 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 0.9305 | 1,901 | 0.5244 | 0.5928 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 0.9385 | 1,628 | 0.6116 | 0.6796 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 0.9485 | 1,288 | 0.7727 | 0.8554 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 0.9500 | 1,077 | 0.9249 | 1.0261 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 0.9525 | 809 | 1.2336 | 1.3498 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 0.9510 | 648 | 1.5337 | 1.6681 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=64 | 10 | 0.9500 | 541 | 1.8328 | 1.9822 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 10 | 0.9495 | 409 | 2.4322 | 2.6267 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=128 | 10 | 0.9815 | 653 | 1.5277 | 1.6660 |
| RaBitQ FP16, rotated | nprobe=384, k_factor=128 | 10 | 0.9810 | 404 | 2.4588 | 2.6585 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=128 | 10 | 0.9805 | 361 | 2.7597 | 2.9648 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=256 | 10 | 0.9905 | 478 | 2.0914 | 2.2377 |
| RaBitQ FP16, rotated | nprobe=384, k_factor=256 | 10 | 0.9915 | 323 | 3.0851 | 3.2762 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=256 | 10 | 0.9910 | 294 | 3.3930 | 3.6215 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=32 | 100 | 0.9736 | 426 | 2.3437 | 2.5092 |
| RaBitQ FP16, rotated | nprobe=384, k_factor=32 | 100 | 0.9732 | 293 | 3.3971 | 3.6224 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=32 | 100 | 0.9732 | 268 | 3.7235 | 3.9711 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 100 | 0.9889 | 281 | 3.5638 | 3.7407 |
| RaBitQ FP16, rotated | nprobe=384, k_factor=64 | 100 | 0.9904 | 207 | 4.8304 | 5.0508 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 100 | 0.9903 | 192 | 5.1829 | 5.4256 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.1670 | 4,059 | 0.2455 | 0.2531 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.2333 | 3,886 | 0.2571 | 0.2670 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.2095 | 3,945 | 0.2509 | 0.2811 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.3602 | 3,743 | 0.2668 | 0.2745 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.2250 | 3,921 | 0.2542 | 0.2600 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.4145 | 3,653 | 0.2734 | 0.2813 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.2255 | 3,868 | 0.2577 | 0.2645 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.4370 | 3,608 | 0.2763 | 0.2845 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.2340 | 3,759 | 0.2653 | 0.2740 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.4586 | 3,517 | 0.2839 | 0.2919 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.2410 | 3,665 | 0.2723 | 0.2801 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.4652 | 3,410 | 0.2930 | 0.3026 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.2620 | 3,486 | 0.2865 | 0.2954 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.4850 | 3,231 | 0.3092 | 0.3212 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.2760 | 3,317 | 0.3012 | 0.3115 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.5019 | 3,084 | 0.3239 | 0.3355 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.2880 | 3,046 | 0.3277 | 0.3407 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.5193 | 2,821 | 0.3549 | 0.3689 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.2990 | 2,813 | 0.3540 | 0.3714 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.5293 | 2,604 | 0.3835 | 0.4013 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.3080 | 2,450 | 0.4065 | 0.4280 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.5402 | 2,270 | 0.4386 | 0.4656 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.3150 | 2,166 | 0.4594 | 0.4865 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.5489 | 2,022 | 0.4924 | 0.5218 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.3140 | 1,765 | 0.5626 | 0.6019 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.5526 | 1,657 | 0.6003 | 0.6403 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.3185 | 1,505 | 0.6589 | 0.7087 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.5548 | 1,423 | 0.6970 | 0.7531 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.3190 | 1,157 | 0.8575 | 0.9298 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.5557 | 1,105 | 0.8965 | 0.9741 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.3145 | 942 | 1.0514 | 1.1484 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.5524 | 905 | 1.0943 | 1.1938 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.3155 | 792 | 1.2500 | 1.3702 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.5508 | 767 | 1.2919 | 1.4171 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.3155 | 540 | 1.8339 | 2.0135 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.5434 | 526 | 1.8777 | 2.0747 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.3125 | 297 | 3.3315 | 3.6778 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.5296 | 293 | 3.3881 | 3.7257 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.3085 | 157 | 6.3154 | 6.9540 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.5206 | 155 | 6.3711 | 6.9979 |
| RaBitQ FP16, matched bytes | nprobe=4854, k_factor=1 | 10 | 0.3090 | 63 | 15.7525 | 17.1530 |
| RaBitQ FP16, matched bytes | nprobe=4854, k_factor=1 | 100 | 0.5191 | 63 | 15.7982 | 17.1885 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.2435 | 3,993 | 0.2495 | 0.2667 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.2416 | 3,775 | 0.2628 | 0.2854 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.3635 | 3,901 | 0.2555 | 0.2638 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.4002 | 3,569 | 0.2791 | 0.3045 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.4080 | 3,819 | 0.2611 | 0.2757 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.4917 | 3,456 | 0.2884 | 0.3145 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.4245 | 3,789 | 0.2632 | 0.2713 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.5398 | 3,331 | 0.2977 | 0.3326 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.4520 | 3,685 | 0.2707 | 0.2783 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.5827 | 3,097 | 0.3166 | 0.3719 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.4640 | 3,582 | 0.2787 | 0.2872 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.5978 | 2,983 | 0.3354 | 0.3624 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 0.4945 | 3,403 | 0.2937 | 0.3089 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.6257 | 2,734 | 0.3672 | 0.3837 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 0.5225 | 3,245 | 0.3077 | 0.3204 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.6493 | 2,590 | 0.3865 | 0.4080 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 0.5515 | 2,970 | 0.3363 | 0.3501 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.6817 | 2,358 | 0.4242 | 0.4464 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 0.5710 | 2,746 | 0.3633 | 0.3783 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.7016 | 2,177 | 0.4592 | 0.4832 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 0.5995 | 2,388 | 0.4166 | 0.4445 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.7349 | 1,915 | 0.5220 | 0.5501 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 0.6170 | 2,113 | 0.4706 | 0.5018 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.7583 | 1,715 | 0.5817 | 0.6152 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 0.6285 | 1,731 | 0.5734 | 0.6170 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.7903 | 1,427 | 0.6978 | 0.7458 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 0.6355 | 1,474 | 0.6740 | 0.7291 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.8089 | 1,243 | 0.8015 | 0.8583 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 0.6390 | 1,141 | 0.8709 | 0.9491 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.8317 | 986 | 1.0093 | 1.0928 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 0.6410 | 929 | 1.0665 | 1.1691 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.8401 | 820 | 1.2151 | 1.3057 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 0.6400 | 784 | 1.2630 | 1.3840 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.8448 | 702 | 1.4163 | 1.5341 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 0.6360 | 531 | 1.8668 | 2.0648 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.8506 | 493 | 2.0111 | 2.1900 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 0.6290 | 296 | 3.3437 | 3.6950 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.8409 | 281 | 3.5275 | 3.8587 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 0.6235 | 156 | 6.3202 | 6.9858 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.8287 | 152 | 6.5337 | 7.1723 |
| RaBitQ FP16, matched bytes | nprobe=4854, k_factor=4 | 10 | 0.6175 | 63 | 15.7559 | 17.1921 |
| RaBitQ FP16, matched bytes | nprobe=4854, k_factor=4 | 100 | 0.8246 | 62 | 15.9696 | 17.4128 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.2545 | 3,904 | 0.2550 | 0.2696 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.2416 | 3,454 | 0.2868 | 0.3181 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.4020 | 3,725 | 0.2686 | 0.2794 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.4002 | 3,241 | 0.3067 | 0.3428 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.4685 | 3,600 | 0.2770 | 0.2893 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.4917 | 3,140 | 0.3167 | 0.3580 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.4985 | 3,549 | 0.2815 | 0.2919 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.5398 | 3,043 | 0.3252 | 0.3752 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.5365 | 3,448 | 0.2895 | 0.2998 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.5827 | 2,848 | 0.3444 | 0.4086 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.5520 | 3,349 | 0.2982 | 0.3108 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.5978 | 2,678 | 0.3703 | 0.4328 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 0.5915 | 3,166 | 0.3157 | 0.3303 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.6260 | 2,359 | 0.4219 | 0.4877 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 0.6275 | 2,999 | 0.3333 | 0.3486 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.6500 | 2,129 | 0.4667 | 0.5369 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 0.6675 | 2,740 | 0.3651 | 0.3800 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.6845 | 1,785 | 0.5595 | 0.6378 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 0.6970 | 2,532 | 0.3948 | 0.4116 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.7074 | 1,546 | 0.6445 | 0.7134 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 0.7415 | 2,200 | 0.4539 | 0.4783 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.7464 | 1,311 | 0.7626 | 0.7993 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 0.7710 | 1,964 | 0.5074 | 0.5362 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.7750 | 1,188 | 0.8392 | 0.8870 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 0.8055 | 1,613 | 0.6172 | 0.6593 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.8185 | 1,015 | 0.9821 | 1.0444 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 0.8320 | 1,390 | 0.7151 | 0.7706 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.8461 | 899 | 1.1085 | 1.1750 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 0.8475 | 1,082 | 0.9179 | 0.9955 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.8842 | 737 | 1.3510 | 1.4453 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 0.8555 | 890 | 1.1141 | 1.2179 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.9035 | 632 | 1.5772 | 1.6757 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 0.8555 | 754 | 1.3137 | 1.4405 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.9182 | 554 | 1.7940 | 1.9168 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 0.8645 | 520 | 1.9016 | 2.1062 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9431 | 408 | 2.4406 | 2.6314 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 0.8625 | 291 | 3.4098 | 3.7469 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9521 | 247 | 4.0175 | 4.3887 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 0.8540 | 155 | 6.3985 | 7.0481 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9469 | 140 | 7.0873 | 7.7340 |
| RaBitQ FP16, matched bytes | nprobe=4854, k_factor=16 | 10 | 0.8520 | 63 | 15.8178 | 17.2458 |
| RaBitQ FP16, matched bytes | nprobe=4854, k_factor=16 | 100 | 0.9423 | 60 | 16.6267 | 18.0665 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.2545 | 3,739 | 0.2658 | 0.2906 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.4020 | 3,548 | 0.2807 | 0.3106 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.4690 | 3,424 | 0.2905 | 0.3208 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.4990 | 3,341 | 0.2963 | 0.3364 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.5380 | 3,125 | 0.3141 | 0.3706 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.5535 | 2,934 | 0.3381 | 0.3945 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 0.5935 | 2,608 | 0.3832 | 0.4192 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 0.6310 | 2,385 | 0.4223 | 0.4460 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 0.6755 | 2,139 | 0.4677 | 0.4926 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 0.7090 | 1,978 | 0.5036 | 0.5832 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 0.7590 | 1,750 | 0.5708 | 0.6014 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 0.7970 | 1,574 | 0.6354 | 0.6701 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 0.8420 | 1,321 | 0.7548 | 0.8005 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 0.8785 | 1,151 | 0.8646 | 0.9239 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 0.9065 | 923 | 1.0781 | 1.1554 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 0.9230 | 772 | 1.2875 | 1.3864 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 0.9350 | 666 | 1.4946 | 1.6144 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 0.9520 | 473 | 2.0962 | 2.2770 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 0.9580 | 273 | 3.6289 | 3.9718 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 0.9525 | 149 | 6.6379 | 7.2962 |
| RaBitQ FP16, matched bytes | nprobe=4854, k_factor=64 | 10 | 0.9490 | 62 | 16.1042 | 17.5391 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=128 | 10 | 0.9865 | 255 | 3.8925 | 4.2315 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=128 | 10 | 0.9820 | 143 | 6.9499 | 7.6018 |
| RaBitQ FP16, matched bytes | nprobe=4854, k_factor=128 | 10 | 0.9795 | 60 | 16.4325 | 17.9063 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=256 | 10 | 0.9930 | 227 | 4.3684 | 4.7273 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=256 | 10 | 0.9940 | 132 | 7.4889 | 8.1457 |
| RaBitQ FP16, matched bytes | nprobe=4854, k_factor=256 | 10 | 0.9925 | 58 | 17.0656 | 18.5067 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=32 | 100 | 0.9782 | 216 | 4.5911 | 4.9456 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=32 | 100 | 0.9764 | 128 | 7.7679 | 8.4273 |
| RaBitQ FP16, matched bytes | nprobe=4854, k_factor=32 | 100 | 0.9733 | 57 | 17.3757 | 18.7965 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 100 | 0.9892 | 177 | 5.6221 | 5.9460 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 100 | 0.9926 | 110 | 8.9940 | 9.6303 |
| RaBitQ FP16, matched bytes | nprobe=4854, k_factor=64 | 100 | 0.9907 | 53 | 18.8806 | 20.3506 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=10 | 10 | 0.4375 | 42,027 | 0.0220 | 0.0332 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=40 | 10 | 0.5935 | 42,953 | 0.0230 | 0.0273 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=160 | 10 | 0.6030 | 34,925 | 0.0289 | 0.0355 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=640 | 10 | 0.6030 | 32,055 | 0.0303 | 0.0525 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=100 | 100 | 0.4864 | 34,907 | 0.0285 | 0.0346 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=400 | 100 | 0.5417 | 29,609 | 0.0330 | 0.0509 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=1600 | 100 | 0.5417 | 29,538 | 0.0331 | 0.0550 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=6400 | 100 | 0.5417 | 29,417 | 0.0332 | 0.0554 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=10 | 10 | 0.5190 | 39,808 | 0.0250 | 0.0302 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=40 | 10 | 0.7385 | 36,154 | 0.0275 | 0.0323 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=160 | 10 | 0.7620 | 28,732 | 0.0344 | 0.0413 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=640 | 10 | 0.7635 | 17,375 | 0.0572 | 0.0756 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=100 | 100 | 0.6062 | 29,505 | 0.0336 | 0.0390 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=400 | 100 | 0.6896 | 19,424 | 0.0509 | 0.0618 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=1600 | 100 | 0.6896 | 15,023 | 0.0648 | 0.1053 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=6400 | 100 | 0.6896 | 14,791 | 0.0658 | 0.1181 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=10 | 10 | 0.5555 | 25,382 | 0.0393 | 0.0461 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=40 | 10 | 0.8245 | 23,230 | 0.0429 | 0.0501 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=160 | 10 | 0.8670 | 19,180 | 0.0520 | 0.0601 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=640 | 10 | 0.8700 | 11,476 | 0.0862 | 0.1024 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=100 | 100 | 0.6704 | 19,850 | 0.0502 | 0.0571 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=400 | 100 | 0.7996 | 13,449 | 0.0737 | 0.0867 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=1600 | 100 | 0.8015 | 6,894 | 0.1444 | 0.1750 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=6400 | 100 | 0.8015 | 4,838 | 0.2049 | 0.2759 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=10 | 10 | 0.5695 | 9,859 | 0.1008 | 0.1149 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=40 | 10 | 0.8720 | 9,414 | 0.1058 | 0.1199 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=160 | 10 | 0.9300 | 8,496 | 0.1173 | 0.1325 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=640 | 10 | 0.9400 | 6,128 | 0.1624 | 0.1799 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=100 | 100 | 0.7076 | 8,687 | 0.1149 | 0.1287 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=400 | 100 | 0.8809 | 6,782 | 0.1470 | 0.1655 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=1600 | 100 | 0.8929 | 4,191 | 0.2382 | 0.2722 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=6400 | 100 | 0.8931 | 1,782 | 0.5572 | 0.6337 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=10 | 10 | 0.5855 | 990 | 1.0094 | 1.0266 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=40 | 10 | 0.9055 | 984 | 1.0158 | 1.0338 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=160 | 10 | 0.9810 | 971 | 1.0302 | 1.0491 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=640 | 10 | 0.9995 | 925 | 1.0814 | 1.1036 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=100 | 100 | 0.7618 | 974 | 1.0264 | 1.0432 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=400 | 100 | 0.9739 | 942 | 1.0605 | 1.0795 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=1600 | 100 | 0.9982 | 857 | 1.1666 | 1.2030 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=6400 | 100 | 1.0000 | 624 | 1.6026 | 1.6836 |

## Per-topic 100×

| Engine | Setting | k | Recall | QPS | p50 ms | p99 ms |
|---|---|---|---|---|---|---|
| Hinny | auto | 10 | 0.9990 | 2,487 | 0.4284 | 0.6011 |
| Hinny | auto | 100 | 0.9997 | 1,444 | 0.7642 | 1.0377 |
| Hinny | nprobe=1 | 10 | 0.2140 | 18,842 | 0.0515 | 0.0734 |
| Hinny | nprobe=1 | 100 | 0.1983 | 8,879 | 0.1091 | 0.1466 |
| Hinny | nprobe=2 | 10 | 0.2615 | 15,803 | 0.0642 | 0.0984 |
| Hinny | nprobe=2 | 100 | 0.2434 | 7,581 | 0.1329 | 0.1799 |
| Hinny | nprobe=3 | 10 | 0.3105 | 13,968 | 0.0715 | 0.1118 |
| Hinny | nprobe=3 | 100 | 0.2897 | 6,804 | 0.1476 | 0.2146 |
| Hinny | nprobe=4 | 10 | 0.3295 | 12,614 | 0.0796 | 0.1275 |
| Hinny | nprobe=4 | 100 | 0.3045 | 6,271 | 0.1608 | 0.2435 |
| Hinny | nprobe=6 | 10 | 0.3620 | 10,829 | 0.0948 | 0.1502 |
| Hinny | nprobe=6 | 100 | 0.3365 | 5,490 | 0.1859 | 0.2747 |
| Hinny | nprobe=8 | 10 | 0.3965 | 9,556 | 0.1089 | 0.1700 |
| Hinny | nprobe=8 | 100 | 0.3708 | 4,919 | 0.2101 | 0.3125 |
| Hinny | nprobe=12 | 10 | 0.4455 | 7,937 | 0.1332 | 0.2038 |
| Hinny | nprobe=12 | 100 | 0.4208 | 4,154 | 0.2563 | 0.3603 |
| Hinny | nprobe=16 | 10 | 0.5305 | 6,970 | 0.1534 | 0.2315 |
| Hinny | nprobe=16 | 100 | 0.4936 | 3,682 | 0.2935 | 0.4073 |
| Hinny | nprobe=24 | 10 | 0.6510 | 5,814 | 0.1844 | 0.2684 |
| Hinny | nprobe=24 | 100 | 0.6047 | 3,100 | 0.3498 | 0.4684 |
| Hinny | nprobe=32 | 10 | 0.7660 | 5,165 | 0.2069 | 0.2967 |
| Hinny | nprobe=32 | 100 | 0.7014 | 2,757 | 0.3981 | 0.5280 |
| Hinny | nprobe=48 | 10 | 0.9260 | 4,391 | 0.2456 | 0.3504 |
| Hinny | nprobe=48 | 100 | 0.8535 | 2,349 | 0.4701 | 0.6156 |
| Hinny | nprobe=64 | 10 | 0.9745 | 3,911 | 0.2765 | 0.3980 |
| Hinny | nprobe=64 | 100 | 0.9313 | 2,101 | 0.5317 | 0.7062 |
| Hinny | nprobe=96 | 10 | 0.9985 | 3,321 | 0.3206 | 0.4650 |
| Hinny | nprobe=96 | 100 | 0.9891 | 1,808 | 0.6159 | 0.8136 |
| Hinny | nprobe=128 | 10 | 0.9990 | 2,974 | 0.3570 | 0.5110 |
| Hinny | nprobe=128 | 100 | 0.9960 | 1,644 | 0.6715 | 0.8987 |
| Hinny | nprobe=192 | 10 | 0.9990 | 2,485 | 0.4286 | 0.6066 |
| Hinny | nprobe=192 | 100 | 0.9997 | 1,437 | 0.7710 | 1.0509 |
| Hinny | nprobe=256 | 10 | 0.9990 | 2,189 | 0.4943 | 0.6802 |
| Hinny | nprobe=256 | 100 | 0.9997 | 1,313 | 0.8459 | 1.1316 |
| Hinny | nprobe=320 | 10 | 0.9990 | 2,053 | 0.5265 | 0.7456 |
| Hinny | nprobe=320 | 100 | 0.9997 | 1,230 | 0.9086 | 1.2022 |
| Hinny | nprobe=632 | 10 | 0.9990 | 1,925 | 0.5589 | 0.7809 |
| Hinny | nprobe=632 | 100 | 0.9997 | 1,166 | 0.9573 | 1.2610 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 10 | 0.2945 | 24,340 | 0.0407 | 0.0466 |
| RaBitQ FP16 | nprobe=1, k_factor=4 | 100 | 0.3760 | 9,933 | 0.1032 | 0.1284 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 10 | 0.3435 | 20,508 | 0.0482 | 0.0576 |
| RaBitQ FP16 | nprobe=2, k_factor=4 | 100 | 0.4340 | 8,055 | 0.1227 | 0.1571 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 10 | 0.4100 | 16,337 | 0.0608 | 0.0713 |
| RaBitQ FP16 | nprobe=4, k_factor=4 | 100 | 0.5123 | 6,639 | 0.1486 | 0.1882 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 10 | 0.4920 | 12,006 | 0.0832 | 0.0971 |
| RaBitQ FP16 | nprobe=8, k_factor=4 | 100 | 0.6140 | 5,362 | 0.1855 | 0.2324 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 10 | 0.5540 | 8,007 | 0.1244 | 0.1444 |
| RaBitQ FP16 | nprobe=16, k_factor=4 | 100 | 0.7077 | 4,008 | 0.2487 | 0.2995 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 10 | 0.5705 | 4,905 | 0.2007 | 0.2325 |
| RaBitQ FP16 | nprobe=32, k_factor=4 | 100 | 0.7678 | 2,867 | 0.3485 | 0.4159 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 10 | 0.5750 | 2,791 | 0.3502 | 0.4137 |
| RaBitQ FP16 | nprobe=64, k_factor=4 | 100 | 0.7923 | 1,935 | 0.5094 | 0.5943 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 10 | 0.5580 | 1,532 | 0.6310 | 0.7507 |
| RaBitQ FP16 | nprobe=128, k_factor=4 | 100 | 0.7851 | 1,204 | 0.8173 | 0.9393 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 10 | 0.5425 | 465 | 2.0786 | 2.4956 |
| RaBitQ FP16 | nprobe=447, k_factor=4 | 100 | 0.7674 | 421 | 2.3048 | 2.7114 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 10 | 0.3475 | 16,094 | 0.0616 | 0.0766 |
| RaBitQ FP16 | nprobe=1, k_factor=16 | 100 | 0.3760 | 5,892 | 0.1596 | 0.2983 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 10 | 0.4065 | 13,797 | 0.0711 | 0.0947 |
| RaBitQ FP16 | nprobe=2, k_factor=16 | 100 | 0.4340 | 3,858 | 0.2533 | 0.3871 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 10 | 0.4965 | 10,177 | 0.0948 | 0.1574 |
| RaBitQ FP16 | nprobe=4, k_factor=16 | 100 | 0.5141 | 2,677 | 0.3792 | 0.4401 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 10 | 0.6230 | 8,518 | 0.1172 | 0.1487 |
| RaBitQ FP16 | nprobe=8, k_factor=16 | 100 | 0.6250 | 2,179 | 0.4576 | 0.5151 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 10 | 0.7385 | 6,068 | 0.1644 | 0.1983 |
| RaBitQ FP16 | nprobe=16, k_factor=16 | 100 | 0.7456 | 1,777 | 0.5601 | 0.6538 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 10 | 0.8005 | 4,012 | 0.2472 | 0.2911 |
| RaBitQ FP16 | nprobe=32, k_factor=16 | 100 | 0.8468 | 1,400 | 0.7096 | 0.8170 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 10 | 0.8345 | 2,430 | 0.4071 | 0.4715 |
| RaBitQ FP16 | nprobe=64, k_factor=16 | 100 | 0.9193 | 1,054 | 0.9439 | 1.0771 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 10 | 0.8270 | 1,403 | 0.6970 | 0.8142 |
| RaBitQ FP16 | nprobe=128, k_factor=16 | 100 | 0.9422 | 749 | 1.3345 | 1.4765 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 10 | 0.8140 | 450 | 2.1493 | 2.5570 |
| RaBitQ FP16 | nprobe=447, k_factor=16 | 100 | 0.9312 | 335 | 2.9319 | 3.3226 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 10 | 0.2950 | 20,937 | 0.0469 | 0.0612 |
| RaBitQ FP32 | nprobe=1, k_factor=4 | 100 | 0.3760 | 7,646 | 0.1365 | 0.1645 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 10 | 0.3440 | 19,806 | 0.0501 | 0.0592 |
| RaBitQ FP32 | nprobe=2, k_factor=4 | 100 | 0.4340 | 6,473 | 0.1558 | 0.1916 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 10 | 0.4105 | 15,836 | 0.0626 | 0.0759 |
| RaBitQ FP32 | nprobe=4, k_factor=4 | 100 | 0.5123 | 5,613 | 0.1763 | 0.2201 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 10 | 0.4925 | 11,732 | 0.0855 | 0.0983 |
| RaBitQ FP32 | nprobe=8, k_factor=4 | 100 | 0.6141 | 4,684 | 0.2116 | 0.2616 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 10 | 0.5545 | 7,884 | 0.1266 | 0.1456 |
| RaBitQ FP32 | nprobe=16, k_factor=4 | 100 | 0.7077 | 3,665 | 0.2712 | 0.3233 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 10 | 0.5710 | 4,840 | 0.2034 | 0.2363 |
| RaBitQ FP32 | nprobe=32, k_factor=4 | 100 | 0.7678 | 2,680 | 0.3726 | 0.4378 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 10 | 0.5755 | 2,770 | 0.3536 | 0.4155 |
| RaBitQ FP32 | nprobe=64, k_factor=4 | 100 | 0.7924 | 1,845 | 0.5346 | 0.6187 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 10 | 0.5585 | 1,524 | 0.6334 | 0.7557 |
| RaBitQ FP32 | nprobe=128, k_factor=4 | 100 | 0.7851 | 1,166 | 0.8443 | 0.9678 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 10 | 0.5430 | 464 | 2.0811 | 2.4939 |
| RaBitQ FP32 | nprobe=447, k_factor=4 | 100 | 0.7674 | 418 | 2.3229 | 2.7281 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 10 | 0.3480 | 13,992 | 0.0714 | 0.0838 |
| RaBitQ FP32 | nprobe=1, k_factor=16 | 100 | 0.3760 | 4,720 | 0.1991 | 0.4091 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 10 | 0.4070 | 12,132 | 0.0814 | 0.1044 |
| RaBitQ FP32 | nprobe=2, k_factor=16 | 100 | 0.4340 | 3,029 | 0.3185 | 0.5133 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 10 | 0.4970 | 9,866 | 0.0999 | 0.1296 |
| RaBitQ FP32 | nprobe=4, k_factor=16 | 100 | 0.5142 | 2,075 | 0.4914 | 0.5634 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 10 | 0.6235 | 7,873 | 0.1258 | 0.1578 |
| RaBitQ FP32 | nprobe=8, k_factor=16 | 100 | 0.6250 | 1,769 | 0.5666 | 0.6296 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 10 | 0.7390 | 5,764 | 0.1725 | 0.2076 |
| RaBitQ FP32 | nprobe=16, k_factor=16 | 100 | 0.7456 | 1,500 | 0.6657 | 0.7615 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 10 | 0.8010 | 3,850 | 0.2580 | 0.3019 |
| RaBitQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8468 | 1,239 | 0.8028 | 0.9182 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 10 | 0.8350 | 2,373 | 0.4167 | 0.4805 |
| RaBitQ FP32 | nprobe=64, k_factor=16 | 100 | 0.9194 | 963 | 1.0327 | 1.1607 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 10 | 0.8275 | 1,384 | 0.7061 | 0.8210 |
| RaBitQ FP32 | nprobe=128, k_factor=16 | 100 | 0.9423 | 699 | 1.4284 | 1.5731 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 10 | 0.8145 | 447 | 2.1587 | 2.5740 |
| RaBitQ FP32 | nprobe=447, k_factor=16 | 100 | 0.9313 | 323 | 3.0338 | 3.4319 |
| PQ FP32 | nprobe=1, k_factor=4 | 10 | 0.2220 | 24,735 | 0.0403 | 0.0471 |
| PQ FP32 | nprobe=1, k_factor=4 | 100 | 0.3760 | 9,140 | 0.1121 | 0.1320 |
| PQ FP32 | nprobe=2, k_factor=4 | 10 | 0.2635 | 23,606 | 0.0420 | 0.0483 |
| PQ FP32 | nprobe=2, k_factor=4 | 100 | 0.4340 | 8,461 | 0.1197 | 0.1353 |
| PQ FP32 | nprobe=4, k_factor=4 | 10 | 0.3220 | 21,947 | 0.0452 | 0.0515 |
| PQ FP32 | nprobe=4, k_factor=4 | 100 | 0.5105 | 8,121 | 0.1241 | 0.1441 |
| PQ FP32 | nprobe=8, k_factor=4 | 10 | 0.3745 | 19,672 | 0.0508 | 0.0570 |
| PQ FP32 | nprobe=8, k_factor=4 | 100 | 0.6034 | 7,744 | 0.1293 | 0.1448 |
| PQ FP32 | nprobe=16, k_factor=4 | 10 | 0.4150 | 16,586 | 0.0602 | 0.0674 |
| PQ FP32 | nprobe=16, k_factor=4 | 100 | 0.6754 | 7,043 | 0.1424 | 0.1574 |
| PQ FP32 | nprobe=32, k_factor=4 | 10 | 0.4255 | 12,941 | 0.0770 | 0.0864 |
| PQ FP32 | nprobe=32, k_factor=4 | 100 | 0.7091 | 6,067 | 0.1648 | 0.1806 |
| PQ FP32 | nprobe=64, k_factor=4 | 10 | 0.4290 | 9,179 | 0.1085 | 0.1181 |
| PQ FP32 | nprobe=64, k_factor=4 | 100 | 0.7138 | 4,932 | 0.2029 | 0.2191 |
| PQ FP32 | nprobe=128, k_factor=4 | 10 | 0.4210 | 6,228 | 0.1604 | 0.1712 |
| PQ FP32 | nprobe=128, k_factor=4 | 100 | 0.7036 | 3,772 | 0.2652 | 0.2821 |
| PQ FP32 | nprobe=447, k_factor=4 | 10 | 0.4170 | 2,343 | 0.4266 | 0.4381 |
| PQ FP32 | nprobe=447, k_factor=4 | 100 | 0.6906 | 1,793 | 0.5573 | 0.5913 |
| PQ FP32 | nprobe=1, k_factor=16 | 10 | 0.3450 | 16,657 | 0.0603 | 0.0677 |
| PQ FP32 | nprobe=1, k_factor=16 | 100 | 0.3760 | 6,856 | 0.1375 | 0.2864 |
| PQ FP32 | nprobe=2, k_factor=16 | 10 | 0.4030 | 16,105 | 0.0623 | 0.0694 |
| PQ FP32 | nprobe=2, k_factor=16 | 100 | 0.4340 | 4,272 | 0.2250 | 0.3811 |
| PQ FP32 | nprobe=4, k_factor=16 | 10 | 0.4880 | 15,125 | 0.0662 | 0.0740 |
| PQ FP32 | nprobe=4, k_factor=16 | 100 | 0.5142 | 2,830 | 0.3639 | 0.4091 |
| PQ FP32 | nprobe=8, k_factor=16 | 10 | 0.5955 | 13,621 | 0.0734 | 0.0821 |
| PQ FP32 | nprobe=8, k_factor=16 | 100 | 0.6250 | 2,625 | 0.3816 | 0.4246 |
| PQ FP32 | nprobe=16, k_factor=16 | 10 | 0.6820 | 11,726 | 0.0851 | 0.0963 |
| PQ FP32 | nprobe=16, k_factor=16 | 100 | 0.7433 | 2,584 | 0.3879 | 0.4293 |
| PQ FP32 | nprobe=32, k_factor=16 | 10 | 0.7145 | 9,620 | 0.1040 | 0.1162 |
| PQ FP32 | nprobe=32, k_factor=16 | 100 | 0.8356 | 2,444 | 0.4087 | 0.4465 |
| PQ FP32 | nprobe=64, k_factor=16 | 10 | 0.7230 | 7,190 | 0.1391 | 0.1543 |
| PQ FP32 | nprobe=64, k_factor=16 | 100 | 0.8879 | 2,190 | 0.4565 | 0.4914 |
| PQ FP32 | nprobe=128, k_factor=16 | 10 | 0.7145 | 5,128 | 0.1948 | 0.2083 |
| PQ FP32 | nprobe=128, k_factor=16 | 100 | 0.8951 | 1,864 | 0.5353 | 0.5757 |
| PQ FP32 | nprobe=447, k_factor=16 | 10 | 0.7055 | 2,121 | 0.4712 | 0.4933 |
| PQ FP32 | nprobe=447, k_factor=16 | 100 | 0.8788 | 1,108 | 0.9002 | 0.9612 |
| IVFFlat | nprobe=1 | 10 | 0.3485 | 17,778 | 0.0529 | 0.0927 |
| IVFFlat | nprobe=1 | 100 | 0.3760 | 14,012 | 0.0685 | 0.1147 |
| IVFFlat | nprobe=2 | 10 | 0.4090 | 12,397 | 0.0782 | 0.1251 |
| IVFFlat | nprobe=2 | 100 | 0.4340 | 10,098 | 0.0966 | 0.1555 |
| IVFFlat | nprobe=4 | 10 | 0.5050 | 8,066 | 0.1215 | 0.1865 |
| IVFFlat | nprobe=4 | 100 | 0.5142 | 6,839 | 0.1445 | 0.2177 |
| IVFFlat | nprobe=8 | 10 | 0.6470 | 4,737 | 0.2104 | 0.2856 |
| IVFFlat | nprobe=8 | 100 | 0.6252 | 4,226 | 0.2357 | 0.3189 |
| IVFFlat | nprobe=16 | 10 | 0.7935 | 2,558 | 0.3878 | 0.4957 |
| IVFFlat | nprobe=16 | 100 | 0.7467 | 2,388 | 0.4155 | 0.5307 |
| IVFFlat | nprobe=32 | 10 | 0.8950 | 1,339 | 0.7506 | 0.8759 |
| IVFFlat | nprobe=32 | 100 | 0.8547 | 1,289 | 0.7785 | 0.9059 |
| IVFFlat | nprobe=64 | 10 | 0.9690 | 687 | 1.4587 | 1.6455 |
| IVFFlat | nprobe=64 | 100 | 0.9435 | 673 | 1.4912 | 1.6770 |
| IVFFlat | nprobe=128 | 10 | 0.9945 | 349 | 2.8604 | 3.1362 |
| IVFFlat | nprobe=128 | 100 | 0.9903 | 345 | 2.8970 | 3.1636 |
| IVFFlat | nprobe=447 | 10 | 1.0000 | 101 | 9.8622 | 9.9047 |
| IVFFlat | nprobe=447 | 100 | 1.0000 | 101 | 9.8932 | 9.9548 |
| HNSWFlat | efSearch=16 | 10 | 0.4490 | 18,733 | 0.0508 | 0.1007 |
| HNSWFlat | efSearch=16 | 100 | 0.3847 | 14,153 | 0.0672 | 0.1309 |
| HNSWFlat | efSearch=64 | 10 | 0.6605 | 7,306 | 0.1374 | 0.2382 |
| HNSWFlat | efSearch=64 | 100 | 0.5816 | 6,454 | 0.1554 | 0.2629 |
| HNSWFlat | efSearch=256 | 10 | 0.8390 | 2,037 | 0.5219 | 0.6820 |
| HNSWFlat | efSearch=256 | 100 | 0.7656 | 1,981 | 0.5344 | 0.7013 |
| HNSWFlat | efSearch=1024 | 10 | 0.9260 | 391 | 2.5662 | 2.8320 |
| HNSWFlat | efSearch=1024 | 100 | 0.8881 | 389 | 2.5921 | 2.8489 |
| USearch FP16 | expansion_search=16 | 10 | 0.4615 | 14,771 | 0.0647 | 0.1124 |
| USearch FP16 | expansion_search=16 | 100 | 0.6430 | 3,948 | 0.2824 | 0.4139 |
| USearch FP16 | expansion_search=64 | 10 | 0.6705 | 4,556 | 0.1995 | 0.8540 |
| USearch FP16 | expansion_search=64 | 100 | 0.6430 | 3,899 | 0.2859 | 0.4149 |
| USearch FP16 | expansion_search=256 | 10 | 0.8300 | 1,686 | 0.6582 | 0.8294 |
| USearch FP16 | expansion_search=256 | 100 | 0.7673 | 1,699 | 0.6564 | 0.8138 |
| USearch FP16 | expansion_search=1024 | 10 | 0.9235 | 388 | 2.5876 | 3.1142 |
| USearch FP16 | expansion_search=1024 | 100 | 0.8952 | 390 | 2.5827 | 3.0595 |
| FlatIP | exhaustive | 10 | 1.0000 | 106 | 9.4486 | 9.4860 |
| FlatIP | exhaustive | 100 | 1.0000 | 105 | 9.5117 | 9.5469 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 10 | 0.1485 | 23,956 | 0.0413 | 0.0470 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=1 | 100 | 0.2955 | 15,965 | 0.0623 | 0.0720 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 10 | 0.1745 | 20,848 | 0.0476 | 0.0545 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=1 | 100 | 0.3396 | 13,943 | 0.0712 | 0.0869 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 10 | 0.2015 | 18,680 | 0.0533 | 0.0598 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=1 | 100 | 0.3789 | 12,612 | 0.0780 | 0.0947 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 10 | 0.2120 | 16,967 | 0.0588 | 0.0655 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=1 | 100 | 0.3925 | 11,565 | 0.0856 | 0.1061 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 10 | 0.2295 | 14,401 | 0.0694 | 0.0783 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=1 | 100 | 0.4132 | 10,080 | 0.0980 | 0.1190 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 10 | 0.2510 | 12,565 | 0.0795 | 0.0889 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=1 | 100 | 0.4363 | 8,980 | 0.1113 | 0.1336 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 10 | 0.2640 | 10,017 | 0.0992 | 0.1136 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=1 | 100 | 0.4593 | 7,445 | 0.1338 | 0.1580 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 10 | 0.2655 | 8,357 | 0.1189 | 0.1364 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=1 | 100 | 0.4695 | 6,425 | 0.1551 | 0.1815 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 10 | 0.2680 | 6,287 | 0.1575 | 0.1827 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=1 | 100 | 0.4729 | 5,072 | 0.1964 | 0.2291 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 10 | 0.2680 | 5,063 | 0.1939 | 0.2260 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=1 | 100 | 0.4778 | 4,220 | 0.2350 | 0.2705 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 10 | 0.2695 | 3,644 | 0.2680 | 0.3150 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=1 | 100 | 0.4738 | 3,150 | 0.3146 | 0.3601 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 10 | 0.2675 | 2,848 | 0.3426 | 0.4073 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=1 | 100 | 0.4677 | 2,525 | 0.3904 | 0.4511 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 10 | 0.2655 | 1,992 | 0.4864 | 0.5838 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=1 | 100 | 0.4568 | 1,812 | 0.5381 | 0.6354 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 10 | 0.2620 | 1,545 | 0.6260 | 0.7474 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=1 | 100 | 0.4501 | 1,438 | 0.6750 | 0.7945 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 10 | 0.2605 | 1,060 | 0.9142 | 1.0983 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=1 | 100 | 0.4416 | 1,005 | 0.9642 | 1.1456 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 10 | 0.2600 | 804 | 1.2077 | 1.4430 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=1 | 100 | 0.4385 | 769 | 1.2603 | 1.4968 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 10 | 0.2595 | 646 | 1.4954 | 1.7828 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=1 | 100 | 0.4370 | 623 | 1.5547 | 1.8479 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 10 | 0.2610 | 467 | 2.0668 | 2.4781 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=1 | 100 | 0.4370 | 454 | 2.1254 | 2.5385 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 10 | 0.2895 | 20,852 | 0.0476 | 0.0545 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=4 | 100 | 0.3760 | 9,160 | 0.1110 | 0.1366 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 10 | 0.3360 | 17,949 | 0.0552 | 0.0636 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=4 | 100 | 0.4340 | 7,588 | 0.1299 | 0.1633 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 10 | 0.3910 | 16,115 | 0.0615 | 0.0709 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=4 | 100 | 0.4901 | 6,832 | 0.1440 | 0.1794 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 10 | 0.4065 | 14,712 | 0.0675 | 0.0791 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=4 | 100 | 0.5121 | 6,389 | 0.1549 | 0.1934 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 10 | 0.4435 | 12,608 | 0.0789 | 0.0903 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=4 | 100 | 0.5582 | 5,686 | 0.1735 | 0.2177 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 10 | 0.4885 | 11,101 | 0.0900 | 0.1035 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=4 | 100 | 0.6133 | 5,153 | 0.1929 | 0.2442 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 10 | 0.5325 | 8,954 | 0.1111 | 0.1295 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=4 | 100 | 0.6733 | 4,449 | 0.2239 | 0.2726 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 10 | 0.5450 | 7,602 | 0.1312 | 0.1505 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=4 | 100 | 0.7059 | 3,949 | 0.2527 | 0.3014 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 10 | 0.5550 | 5,845 | 0.1704 | 0.1966 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=4 | 100 | 0.7395 | 3,300 | 0.3022 | 0.3581 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 10 | 0.5655 | 4,753 | 0.2077 | 0.2405 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=4 | 100 | 0.7635 | 2,840 | 0.3506 | 0.4130 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 10 | 0.5690 | 3,468 | 0.2838 | 0.3276 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=4 | 100 | 0.7829 | 2,265 | 0.4377 | 0.5146 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 10 | 0.5620 | 2,730 | 0.3586 | 0.4198 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=4 | 100 | 0.7862 | 1,910 | 0.5175 | 0.5989 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 10 | 0.5510 | 1,926 | 0.5043 | 0.5988 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=4 | 100 | 0.7825 | 1,459 | 0.6764 | 0.7794 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 10 | 0.5435 | 1,503 | 0.6410 | 0.8177 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=4 | 100 | 0.7762 | 1,185 | 0.8276 | 0.9561 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 10 | 0.5355 | 1,042 | 0.9324 | 1.1093 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=4 | 100 | 0.7651 | 872 | 1.1192 | 1.3004 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 10 | 0.5325 | 792 | 1.2243 | 1.4592 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=4 | 100 | 0.7592 | 684 | 1.4271 | 1.6649 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 10 | 0.5320 | 638 | 1.5175 | 1.8034 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=4 | 100 | 0.7559 | 565 | 1.7168 | 2.0150 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 10 | 0.5335 | 462 | 2.0911 | 2.4979 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=4 | 100 | 0.7550 | 421 | 2.3047 | 2.7090 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 10 | 0.3475 | 14,676 | 0.0678 | 0.0808 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=16 | 100 | 0.3760 | 5,574 | 0.1694 | 0.3121 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 10 | 0.4075 | 12,753 | 0.0774 | 0.1006 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=16 | 100 | 0.4340 | 3,777 | 0.2601 | 0.3896 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 10 | 0.4760 | 11,469 | 0.0852 | 0.1118 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=16 | 100 | 0.4916 | 3,014 | 0.3367 | 0.4199 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 10 | 0.4985 | 10,447 | 0.0948 | 0.1234 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=16 | 100 | 0.5142 | 2,632 | 0.3860 | 0.4469 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 10 | 0.5575 | 8,872 | 0.1114 | 0.1403 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=16 | 100 | 0.5647 | 2,323 | 0.4315 | 0.4890 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 10 | 0.6255 | 8,083 | 0.1227 | 0.1530 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=16 | 100 | 0.6251 | 2,144 | 0.4658 | 0.5222 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 10 | 0.7045 | 6,748 | 0.1473 | 0.1807 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=16 | 100 | 0.7009 | 1,921 | 0.5184 | 0.5811 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 10 | 0.7435 | 5,858 | 0.1698 | 0.2039 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=16 | 100 | 0.7457 | 1,756 | 0.5689 | 0.6625 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 10 | 0.7750 | 4,689 | 0.2126 | 0.2524 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=16 | 100 | 0.8041 | 1,535 | 0.6470 | 0.7608 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 10 | 0.8025 | 3,915 | 0.2546 | 0.2988 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=16 | 100 | 0.8475 | 1,388 | 0.7154 | 0.8325 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 10 | 0.8285 | 2,972 | 0.3333 | 0.3821 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=16 | 100 | 0.8975 | 1,190 | 0.8389 | 0.9658 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 10 | 0.8290 | 2,396 | 0.4131 | 0.4745 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=16 | 100 | 0.9159 | 1,039 | 0.9564 | 1.0863 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 10 | 0.8240 | 1,745 | 0.5612 | 0.6565 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=16 | 100 | 0.9327 | 860 | 1.1542 | 1.2945 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 10 | 0.8175 | 1,389 | 0.7038 | 0.8218 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=16 | 100 | 0.9364 | 743 | 1.3393 | 1.4911 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 10 | 0.8075 | 979 | 0.9910 | 1.1718 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=16 | 100 | 0.9322 | 591 | 1.6768 | 1.8862 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 10 | 0.8040 | 753 | 1.2913 | 1.5251 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=16 | 100 | 0.9272 | 493 | 2.0007 | 2.2610 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 10 | 0.8025 | 612 | 1.5833 | 1.8737 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=16 | 100 | 0.9245 | 424 | 2.3184 | 2.6240 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 10 | 0.8030 | 448 | 2.1594 | 2.5710 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=16 | 100 | 0.9227 | 334 | 2.9323 | 3.3395 |
| RaBitQ FP16, rotated | nprobe=1, k_factor=64 | 10 | 0.3480 | 7,929 | 0.1257 | 0.1793 |
| RaBitQ FP16, rotated | nprobe=2, k_factor=64 | 10 | 0.4085 | 5,930 | 0.1688 | 0.2108 |
| RaBitQ FP16, rotated | nprobe=3, k_factor=64 | 10 | 0.4800 | 5,279 | 0.1874 | 0.2276 |
| RaBitQ FP16, rotated | nprobe=4, k_factor=64 | 10 | 0.5045 | 4,884 | 0.2021 | 0.2463 |
| RaBitQ FP16, rotated | nprobe=6, k_factor=64 | 10 | 0.5710 | 4,420 | 0.2244 | 0.2732 |
| RaBitQ FP16, rotated | nprobe=8, k_factor=64 | 10 | 0.6455 | 4,033 | 0.2475 | 0.3017 |
| RaBitQ FP16, rotated | nprobe=12, k_factor=64 | 10 | 0.7370 | 3,527 | 0.2828 | 0.3374 |
| RaBitQ FP16, rotated | nprobe=16, k_factor=64 | 10 | 0.7875 | 3,164 | 0.3166 | 0.3778 |
| RaBitQ FP16, rotated | nprobe=24, k_factor=64 | 10 | 0.8410 | 2,673 | 0.3739 | 0.4390 |
| RaBitQ FP16, rotated | nprobe=32, k_factor=64 | 10 | 0.8830 | 2,350 | 0.4228 | 0.4957 |
| RaBitQ FP16, rotated | nprobe=48, k_factor=64 | 10 | 0.9270 | 1,923 | 0.5193 | 0.6007 |
| RaBitQ FP16, rotated | nprobe=64, k_factor=64 | 10 | 0.9385 | 1,636 | 0.6060 | 0.6939 |
| RaBitQ FP16, rotated | nprobe=96, k_factor=64 | 10 | 0.9485 | 1,279 | 0.7756 | 0.8909 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 10 | 0.9495 | 1,066 | 0.9273 | 1.0590 |
| RaBitQ FP16, rotated | nprobe=192, k_factor=64 | 10 | 0.9465 | 796 | 1.2308 | 1.4147 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 10 | 0.9440 | 637 | 1.5349 | 1.7745 |
| RaBitQ FP16, rotated | nprobe=320, k_factor=64 | 10 | 0.9415 | 532 | 1.8315 | 2.1212 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 10 | 0.9425 | 402 | 2.4200 | 2.8178 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=128 | 10 | 0.9750 | 822 | 1.2107 | 1.3548 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=128 | 10 | 0.9730 | 533 | 1.8402 | 2.0990 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=128 | 10 | 0.9725 | 354 | 2.7564 | 3.1628 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=256 | 10 | 0.9890 | 589 | 1.6893 | 1.8714 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=256 | 10 | 0.9905 | 407 | 2.4371 | 2.6968 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=256 | 10 | 0.9900 | 289 | 3.3902 | 3.8066 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=32 | 100 | 0.9726 | 515 | 1.9311 | 2.1314 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=32 | 100 | 0.9705 | 368 | 2.7013 | 2.9685 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=32 | 100 | 0.9671 | 265 | 3.6965 | 4.1165 |
| RaBitQ FP16, rotated | nprobe=128, k_factor=64 | 100 | 0.9848 | 331 | 3.0066 | 3.2426 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=64 | 100 | 0.9898 | 251 | 3.9636 | 4.2732 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=64 | 100 | 0.9885 | 193 | 5.1184 | 5.5470 |
| RaBitQ FP16, rotated | nprobe=256, k_factor=128 | 100 | 0.9961 | 160 | 6.2403 | 6.5524 |
| RaBitQ FP16, rotated | nprobe=447, k_factor=128 | 100 | 0.9957 | 128 | 7.7421 | 8.2835 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 10 | 0.0920 | 4,026 | 0.2464 | 0.2728 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=1 | 100 | 0.1404 | 3,883 | 0.2574 | 0.2673 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 10 | 0.1305 | 3,966 | 0.2513 | 0.2578 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=1 | 100 | 0.2235 | 3,737 | 0.2670 | 0.2748 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 10 | 0.1345 | 3,912 | 0.2549 | 0.2606 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=1 | 100 | 0.2558 | 3,665 | 0.2722 | 0.2789 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 10 | 0.1405 | 3,852 | 0.2590 | 0.2663 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=1 | 100 | 0.2716 | 3,581 | 0.2789 | 0.2890 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 10 | 0.1485 | 3,750 | 0.2659 | 0.2744 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=1 | 100 | 0.2882 | 3,503 | 0.2851 | 0.2971 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 10 | 0.1635 | 3,650 | 0.2738 | 0.2823 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=1 | 100 | 0.3045 | 3,390 | 0.2946 | 0.3055 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 10 | 0.1780 | 3,445 | 0.2885 | 0.3172 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=1 | 100 | 0.3299 | 3,231 | 0.3088 | 0.3258 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 10 | 0.1860 | 3,301 | 0.3015 | 0.3168 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=1 | 100 | 0.3438 | 3,064 | 0.3257 | 0.3421 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 10 | 0.2015 | 3,018 | 0.3289 | 0.3494 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=1 | 100 | 0.3704 | 2,785 | 0.3575 | 0.3806 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 10 | 0.2130 | 2,784 | 0.3558 | 0.3855 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=1 | 100 | 0.3864 | 2,565 | 0.3884 | 0.4160 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 10 | 0.2325 | 2,414 | 0.4079 | 0.4477 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=1 | 100 | 0.4113 | 2,248 | 0.4394 | 0.4846 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 10 | 0.2410 | 2,134 | 0.4600 | 0.5135 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=1 | 100 | 0.4296 | 1,992 | 0.4945 | 0.5495 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 10 | 0.2560 | 1,729 | 0.5657 | 0.6475 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=1 | 100 | 0.4536 | 1,633 | 0.5996 | 0.6797 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 10 | 0.2650 | 1,472 | 0.6606 | 0.7713 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=1 | 100 | 0.4653 | 1,396 | 0.6969 | 0.8096 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 10 | 0.2680 | 1,125 | 0.8601 | 1.0325 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=1 | 100 | 0.4753 | 1,077 | 0.8996 | 1.0706 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 10 | 0.2675 | 913 | 1.0580 | 1.2821 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=1 | 100 | 0.4784 | 880 | 1.0958 | 1.3241 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 10 | 0.2665 | 769 | 1.2537 | 1.5345 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=1 | 100 | 0.4793 | 746 | 1.2957 | 1.5757 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 10 | 0.2740 | 523 | 1.8377 | 2.2965 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=1 | 100 | 0.4749 | 511 | 1.8788 | 2.3313 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 10 | 0.2670 | 286 | 3.3487 | 4.2635 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=1 | 100 | 0.4575 | 282 | 3.3871 | 4.3033 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 10 | 0.2605 | 150 | 6.3422 | 8.1748 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=1 | 100 | 0.4418 | 149 | 6.3995 | 8.2343 |
| RaBitQ FP16, matched bytes | nprobe=4852, k_factor=1 | 10 | 0.2585 | 61 | 15.7626 | 20.0308 |
| RaBitQ FP16, matched bytes | nprobe=4852, k_factor=1 | 100 | 0.4364 | 61 | 15.8200 | 20.1154 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 10 | 0.1315 | 3,997 | 0.2496 | 0.2552 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=4 | 100 | 0.1419 | 3,769 | 0.2634 | 0.2865 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 10 | 0.2170 | 3,879 | 0.2571 | 0.2645 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=4 | 100 | 0.2417 | 3,575 | 0.2781 | 0.3011 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 10 | 0.2480 | 3,834 | 0.2600 | 0.2663 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=4 | 100 | 0.3019 | 3,444 | 0.2896 | 0.3151 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 10 | 0.2710 | 3,779 | 0.2640 | 0.2725 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=4 | 100 | 0.3362 | 3,333 | 0.2976 | 0.3331 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 10 | 0.2880 | 3,665 | 0.2725 | 0.2804 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=4 | 100 | 0.3679 | 3,157 | 0.3129 | 0.3464 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 10 | 0.3085 | 3,570 | 0.2795 | 0.2903 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=4 | 100 | 0.3886 | 2,961 | 0.3381 | 0.3643 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 10 | 0.3375 | 3,392 | 0.2935 | 0.3091 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=4 | 100 | 0.4182 | 2,731 | 0.3666 | 0.3874 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 10 | 0.3515 | 3,227 | 0.3082 | 0.3238 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=4 | 100 | 0.4368 | 2,570 | 0.3882 | 0.4139 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 10 | 0.3945 | 2,946 | 0.3371 | 0.3588 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=4 | 100 | 0.4798 | 2,352 | 0.4237 | 0.4493 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 10 | 0.4145 | 2,718 | 0.3646 | 0.3925 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=4 | 100 | 0.5063 | 2,184 | 0.4561 | 0.4873 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 10 | 0.4510 | 2,363 | 0.4164 | 0.4582 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=4 | 100 | 0.5542 | 1,913 | 0.5183 | 0.5637 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 10 | 0.4785 | 2,088 | 0.4697 | 0.5244 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=4 | 100 | 0.5911 | 1,706 | 0.5791 | 0.6364 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 10 | 0.5185 | 1,695 | 0.5763 | 0.6568 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=4 | 100 | 0.6480 | 1,418 | 0.6916 | 0.7775 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 10 | 0.5470 | 1,447 | 0.6715 | 0.7853 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=4 | 100 | 0.6835 | 1,228 | 0.7954 | 0.9078 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 10 | 0.5645 | 1,109 | 0.8734 | 1.0438 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=4 | 100 | 0.7271 | 967 | 1.0038 | 1.1763 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 10 | 0.5700 | 901 | 1.0699 | 1.2985 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=4 | 100 | 0.7525 | 801 | 1.2112 | 1.4418 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 10 | 0.5670 | 762 | 1.2654 | 1.5455 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=4 | 100 | 0.7690 | 678 | 1.4299 | 1.7324 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 10 | 0.5715 | 517 | 1.8529 | 2.3023 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=4 | 100 | 0.7898 | 480 | 2.0037 | 2.4612 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 10 | 0.5535 | 285 | 3.3574 | 4.2689 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=4 | 100 | 0.7841 | 272 | 3.5257 | 4.4415 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 10 | 0.5320 | 150 | 6.3761 | 8.1858 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=4 | 100 | 0.7651 | 146 | 6.5471 | 8.3812 |
| RaBitQ FP16, matched bytes | nprobe=4852, k_factor=4 | 10 | 0.5300 | 61 | 15.7606 | 20.0848 |
| RaBitQ FP16, matched bytes | nprobe=4852, k_factor=4 | 100 | 0.7554 | 60 | 15.9746 | 20.2653 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 10 | 0.1355 | 3,899 | 0.2555 | 0.2702 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=16 | 100 | 0.1419 | 3,458 | 0.2874 | 0.3199 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 10 | 0.2345 | 3,722 | 0.2686 | 0.2780 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=16 | 100 | 0.2417 | 3,258 | 0.3053 | 0.3374 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 10 | 0.2825 | 3,621 | 0.2759 | 0.2862 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=16 | 100 | 0.3019 | 3,152 | 0.3153 | 0.3467 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 10 | 0.3145 | 3,556 | 0.2806 | 0.2913 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=16 | 100 | 0.3362 | 3,048 | 0.3251 | 0.3678 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 10 | 0.3410 | 3,410 | 0.2929 | 0.3062 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=16 | 100 | 0.3679 | 2,844 | 0.3454 | 0.4027 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 10 | 0.3645 | 3,310 | 0.3020 | 0.3169 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=16 | 100 | 0.3886 | 2,654 | 0.3730 | 0.4431 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 10 | 0.3990 | 3,140 | 0.3183 | 0.3339 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=16 | 100 | 0.4183 | 2,343 | 0.4232 | 0.5041 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 10 | 0.4180 | 2,992 | 0.3335 | 0.3510 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=16 | 100 | 0.4370 | 2,101 | 0.4725 | 0.5584 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 10 | 0.4715 | 2,716 | 0.3667 | 0.3892 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=16 | 100 | 0.4804 | 1,749 | 0.5723 | 0.6546 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 10 | 0.5050 | 2,506 | 0.3969 | 0.4253 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=16 | 100 | 0.5077 | 1,538 | 0.6504 | 0.7245 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 10 | 0.5625 | 2,187 | 0.4526 | 0.4943 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=16 | 100 | 0.5583 | 1,306 | 0.7626 | 0.8163 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 10 | 0.6065 | 1,943 | 0.5072 | 0.5632 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=16 | 100 | 0.5995 | 1,186 | 0.8384 | 0.9028 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 10 | 0.6790 | 1,593 | 0.6152 | 0.6975 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=16 | 100 | 0.6669 | 1,011 | 0.9788 | 1.0759 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 10 | 0.7250 | 1,366 | 0.7129 | 0.8224 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=16 | 100 | 0.7130 | 895 | 1.1043 | 1.2210 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 10 | 0.7680 | 1,055 | 0.9186 | 1.0922 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=16 | 100 | 0.7768 | 732 | 1.3410 | 1.5114 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 10 | 0.7900 | 866 | 1.1178 | 1.3466 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=16 | 100 | 0.8181 | 624 | 1.5640 | 1.8065 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 10 | 0.8025 | 735 | 1.3133 | 1.5959 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=16 | 100 | 0.8520 | 545 | 1.7851 | 2.0772 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 10 | 0.8330 | 505 | 1.9036 | 2.3529 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=16 | 100 | 0.9073 | 400 | 2.4255 | 2.8738 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 10 | 0.8215 | 280 | 3.4146 | 4.3196 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=16 | 100 | 0.9379 | 239 | 4.0190 | 4.9484 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 10 | 0.8105 | 149 | 6.4210 | 8.2477 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=16 | 100 | 0.9323 | 135 | 7.1312 | 8.9467 |
| RaBitQ FP16, matched bytes | nprobe=4852, k_factor=16 | 10 | 0.8020 | 60 | 15.8407 | 20.1407 |
| RaBitQ FP16, matched bytes | nprobe=4852, k_factor=16 | 100 | 0.9228 | 58 | 16.6348 | 20.9400 |
| RaBitQ FP16, matched bytes | nprobe=1, k_factor=64 | 10 | 0.1355 | 3,740 | 0.2657 | 0.2922 |
| RaBitQ FP16, matched bytes | nprobe=2, k_factor=64 | 10 | 0.2345 | 3,557 | 0.2798 | 0.3044 |
| RaBitQ FP16, matched bytes | nprobe=3, k_factor=64 | 10 | 0.2830 | 3,434 | 0.2898 | 0.3155 |
| RaBitQ FP16, matched bytes | nprobe=4, k_factor=64 | 10 | 0.3150 | 3,328 | 0.2980 | 0.3356 |
| RaBitQ FP16, matched bytes | nprobe=6, k_factor=64 | 10 | 0.3415 | 3,130 | 0.3153 | 0.3628 |
| RaBitQ FP16, matched bytes | nprobe=8, k_factor=64 | 10 | 0.3650 | 2,929 | 0.3384 | 0.3958 |
| RaBitQ FP16, matched bytes | nprobe=12, k_factor=64 | 10 | 0.3995 | 2,590 | 0.3863 | 0.4272 |
| RaBitQ FP16, matched bytes | nprobe=16, k_factor=64 | 10 | 0.4190 | 2,372 | 0.4224 | 0.4590 |
| RaBitQ FP16, matched bytes | nprobe=24, k_factor=64 | 10 | 0.4750 | 2,150 | 0.4644 | 0.4961 |
| RaBitQ FP16, matched bytes | nprobe=32, k_factor=64 | 10 | 0.5105 | 1,985 | 0.5024 | 0.5364 |
| RaBitQ FP16, matched bytes | nprobe=48, k_factor=64 | 10 | 0.5750 | 1,744 | 0.5703 | 0.6145 |
| RaBitQ FP16, matched bytes | nprobe=64, k_factor=64 | 10 | 0.6255 | 1,575 | 0.6291 | 0.6852 |
| RaBitQ FP16, matched bytes | nprobe=96, k_factor=64 | 10 | 0.7050 | 1,314 | 0.7488 | 0.8350 |
| RaBitQ FP16, matched bytes | nprobe=128, k_factor=64 | 10 | 0.7585 | 1,143 | 0.8569 | 0.9725 |
| RaBitQ FP16, matched bytes | nprobe=192, k_factor=64 | 10 | 0.8155 | 907 | 1.0746 | 1.2464 |
| RaBitQ FP16, matched bytes | nprobe=256, k_factor=64 | 10 | 0.8540 | 758 | 1.2802 | 1.5098 |
| RaBitQ FP16, matched bytes | nprobe=320, k_factor=64 | 10 | 0.8840 | 652 | 1.4853 | 1.7661 |
| RaBitQ FP16, matched bytes | nprobe=512, k_factor=64 | 10 | 0.9405 | 462 | 2.0846 | 2.5519 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=64 | 10 | 0.9525 | 265 | 3.6203 | 4.5450 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 10 | 0.9460 | 144 | 6.6637 | 8.4873 |
| RaBitQ FP16, matched bytes | nprobe=4852, k_factor=64 | 10 | 0.9410 | 59 | 16.1214 | 20.4361 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=128 | 10 | 0.9780 | 247 | 3.8879 | 4.8144 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=128 | 10 | 0.9770 | 138 | 6.9621 | 8.7898 |
| RaBitQ FP16, matched bytes | nprobe=4852, k_factor=128 | 10 | 0.9720 | 58 | 16.4366 | 20.7230 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=256 | 10 | 0.9890 | 222 | 4.3546 | 5.2597 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=256 | 10 | 0.9925 | 128 | 7.5179 | 9.3902 |
| RaBitQ FP16, matched bytes | nprobe=4852, k_factor=256 | 10 | 0.9910 | 56 | 17.1354 | 21.4124 |
| RaBitQ FP16, matched bytes | nprobe=1024, k_factor=32 | 100 | 0.9689 | 211 | 4.5878 | 5.5101 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=32 | 100 | 0.9734 | 123 | 7.8030 | 9.6401 |
| RaBitQ FP16, matched bytes | nprobe=4852, k_factor=32 | 100 | 0.9675 | 55 | 17.4921 | 21.8075 |
| RaBitQ FP16, matched bytes | nprobe=2048, k_factor=64 | 100 | 0.9906 | 107 | 9.0201 | 10.8303 |
| RaBitQ FP16, matched bytes | nprobe=4096, k_factor=64 | 100 | 0.9889 | 62 | 15.5850 | 19.2399 |
| RaBitQ FP16, matched bytes | nprobe=4852, k_factor=64 | 100 | 0.9888 | 51 | 19.0077 | 23.2952 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=10 | 10 | 0.3995 | 45,426 | 0.0211 | 0.0284 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=40 | 10 | 0.5495 | 43,593 | 0.0228 | 0.0271 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=160 | 10 | 0.5595 | 35,717 | 0.0284 | 0.0347 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=640 | 10 | 0.5595 | 34,379 | 0.0293 | 0.0410 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=100 | 100 | 0.4739 | 35,423 | 0.0282 | 0.0344 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=400 | 100 | 0.5161 | 31,114 | 0.0323 | 0.0449 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=1600 | 100 | 0.5161 | 31,135 | 0.0323 | 0.0442 |
| ScaNN tree-AH | leaves_to_search=1, pre_reorder_num_neighbors=6400 | 100 | 0.5161 | 31,178 | 0.0323 | 0.0437 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=10 | 10 | 0.5280 | 40,401 | 0.0246 | 0.0280 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=40 | 10 | 0.7800 | 36,709 | 0.0272 | 0.0320 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=160 | 10 | 0.8085 | 29,264 | 0.0341 | 0.0413 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=640 | 10 | 0.8110 | 18,462 | 0.0539 | 0.0694 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=100 | 100 | 0.6534 | 29,829 | 0.0334 | 0.0401 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=400 | 100 | 0.7529 | 20,109 | 0.0493 | 0.0608 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=1600 | 100 | 0.7530 | 16,646 | 0.0589 | 0.0889 |
| ScaNN tree-AH | leaves_to_search=4, pre_reorder_num_neighbors=6400 | 100 | 0.7530 | 16,508 | 0.0593 | 0.0943 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=10 | 10 | 0.5580 | 26,046 | 0.0382 | 0.0435 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=40 | 10 | 0.8620 | 23,623 | 0.0423 | 0.0493 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=160 | 10 | 0.9220 | 19,287 | 0.0517 | 0.0608 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=640 | 10 | 0.9310 | 12,091 | 0.0822 | 0.0966 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=100 | 100 | 0.7218 | 20,009 | 0.0496 | 0.0583 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=400 | 100 | 0.9106 | 13,955 | 0.0710 | 0.0843 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=1600 | 100 | 0.9163 | 7,333 | 0.1354 | 0.1610 |
| ScaNN tree-AH | leaves_to_search=16, pre_reorder_num_neighbors=6400 | 100 | 0.9163 | 5,388 | 0.1839 | 0.2317 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=10 | 10 | 0.5680 | 10,195 | 0.0981 | 0.1070 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=40 | 10 | 0.8890 | 9,752 | 0.1027 | 0.1109 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=160 | 10 | 0.9660 | 8,766 | 0.1140 | 0.1243 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=640 | 10 | 0.9845 | 6,436 | 0.1548 | 0.1720 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=100 | 100 | 0.7349 | 8,986 | 0.1112 | 0.1218 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=400 | 100 | 0.9608 | 7,203 | 0.1384 | 0.1527 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=1600 | 100 | 0.9801 | 4,502 | 0.2210 | 0.2486 |
| ScaNN tree-AH | leaves_to_search=64, pre_reorder_num_neighbors=6400 | 100 | 0.9806 | 1,894 | 0.5230 | 0.6133 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=10 | 10 | 0.5680 | 985 | 1.0147 | 1.0308 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=40 | 10 | 0.8895 | 981 | 1.0186 | 1.0345 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=160 | 10 | 0.9730 | 969 | 1.0318 | 1.0473 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=640 | 10 | 0.9990 | 931 | 1.0746 | 1.0955 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=100 | 100 | 0.7361 | 972 | 1.0292 | 1.0474 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=400 | 100 | 0.9696 | 946 | 1.0575 | 1.0766 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=1600 | 100 | 0.9980 | 854 | 1.1409 | 2.0388 |
| ScaNN tree-AH | leaves_to_search=447, pre_reorder_num_neighbors=6400 | 100 | 1.0000 | 666 | 1.4984 | 1.5815 |
