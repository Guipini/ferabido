# ferabido vs. git: git version 2.56.1.ferabido.0.1.2

- ferabido: git version 2.56.1.ferabido.0.1.2 (commit `552892ded975`)
- git: git version 2.56.1 (reference build)
- Machine: runnervmdxvd2, AMD EPYC 7763 64-Core Processor, 4 CPUs, 16 GB RAM, kernel 7.0.0-1020-azure, CPU governor unknown
- hyperfine 1.18.0, warm cache, 5 runs after 1 warmups (3 runs without warmup when one validation run takes over 60 s); 1000 files dirty for status-dirty, add-A, commit
- Run 2026-12-22T11:06:06Z – 2026-12-22T14:35:50Z

Times are hyperfine medians (wall clock); CPU is mean user + system time per run; RSS is the peak resident set size of one validation run (`/usr/bin/time -v`). Ratio = ferabido / git (below 1 means ferabido is faster).

| Scenario | Repo | git | ferabido | ferabido/git | CPU git | CPU ferabido | RSS git | RSS ferabido | Runs | Status |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|---|
| index-pack | git | 21.31 s | 14.01 s | 0.66× | 48.5 s | 30.17 s | 585 MB | 578 MB | 5 | ok |
| pack-objects | git | 2.04 s | 1.3 s | 0.64× | 2.11 s | 1.9 s | 363 MB | 443 MB | 5 | ok |
| repack-ad | git | 10.49 s | 6.54 s | 0.62× | 10.08 s | 11.32 s | 560 MB | 761 MB | 5 | ok |
| gc | git | 11.48 s | 7.37 s | 0.64× | 11.05 s | 12.14 s | 559 MB | 796 MB | 5 | ok |
| status-clean | git | 12 ms | 15 ms | 1.21× | 19 ms | 27 ms | 7 MB | 21 MB | 5 | ok |
| status-dirty | git | 25 ms | 22 ms | 0.9× | 31 ms | 37 ms | 8 MB | 26 MB | 5 | ok |
| log-oneline | git | 762 ms | 580 ms | 0.76× | 766 ms | 581 ms | 66 MB | 115 MB | 5 | ok |
| log-p-200 | git | 284 ms | 203 ms | 0.71× | 284 ms | 204 ms | 65 MB | 123 MB | 5 | ok |
| log-L | git | 1.15 s | 1.06 s | 0.91× | 1.15 s | 1.05 s | 356 MB | 436 MB | 5 | ok |
| rev-list-objects | git | 4.11 s | 2.54 s | 0.62× | 4.11 s | 2.53 s | 387 MB | 438 MB | 5 | ok |
| fsck-connectivity | git | 5.34 s | 2.07 s | 0.39× | 5.33 s | 7.71 s | 423 MB | 339 MB | 5 | ok |
| cat-file-batch-check | git | 653 ms | 604 ms | 0.93× | 652 ms | 627 ms | 311 MB | 343 MB | 5 | ok |
| diff-stat | git | 691 ms | 642 ms | 0.93× | 692 ms | 665 ms | 107 MB | 205 MB | 5 | ok |
| blame | git | 1.09 s | 659 ms | 0.61× | 1.09 s | 660 ms | 287 MB | 511 MB | 5 | ok |
| log-path | git | 639 ms | 571 ms | 0.89× | 638 ms | 576 ms | 288 MB | 414 MB | 5 | ok |
| rev-list-count-dir | git | 1.15 s | 914 ms | 0.79× | 1.15 s | 917 ms | 304 MB | 434 MB | 5 | ok |
| grep | git | 67 ms | 30 ms | 0.45× | 246 ms | 66 ms | 10 MB | 35 MB | 5 | ok |
| fetch-noop | git | 4 ms | 5 ms | 1.06× | 4 ms | 4 ms | 8 MB | 18 MB | 5 | ok |
| clone-local | git | 299 ms | 176 ms | 0.59× | 299 ms | 245 ms | 76 MB | 93 MB | 5 | ok |
| checkout-full | git | 289 ms | 179 ms | 0.62× | 289 ms | 262 ms | 93 MB | 113 MB | 5 | ok |
| checkout-switch | git | 353 ms | 208 ms | 0.59× | 344 ms | 293 ms | 87 MB | 106 MB | 5 | ok |
| pull-ff | git | 2.14 s | 1.58 s | 0.74× | 2.69 s | 2.15 s | 180 MB | 179 MB | 5 | ok |
| add-A | git | 58 ms | 46 ms | 0.8× | 62 ms | 89 ms | 17 MB | 21 MB | 5 | ok |
| commit | git | 50 ms | 36 ms | 0.71× | 56 ms | 46 ms | 17 MB | 36 MB | 5 | ok |
| index-pack | homebrew-core | 180 s | 109 s | 0.61× | 442 s | 250 s | 2 GB | 2 GB | 3 | ok |
| pack-objects | homebrew-core | 15.75 s | 10.6 s | 0.67× | 16.51 s | 19.49 s | 1.9 GB | 2.4 GB | 5 | ok |
| repack-ad | homebrew-core | 294 s | 102 s | 0.35× | 293 s | 222 s | 2.8 GB | 2.9 GB | 3 | ok |
| gc | homebrew-core | 319 s | 117 s | 0.37× | 316 s | 238 s | 2.8 GB | 2.9 GB | 3 | ok |
| status-clean | homebrew-core | 9 ms | 10 ms | 1.14× | 15 ms | 20 ms | 7 MB | 23 MB | 5 | ok |
| status-dirty | homebrew-core | 12 ms | 14 ms | 1.13× | 19 ms | 23 ms | 8 MB | 24 MB | 5 | ok |
| log-oneline | homebrew-core | 8.19 s | 6.11 s | 0.75× | 8.18 s | 6.14 s | 810 MB | 1 GB | 5 | ok |
| log-p-200 | homebrew-core | 18 ms | 18 ms | 0.98× | 18 ms | 18 ms | 106 MB | 124 MB | 5 | ok |
| log-L | homebrew-core | 9.82 s | 8.55 s | 0.87× | 9.79 s | 8.54 s | 2.3 GB | 2.3 GB | 5 | ok |
| rev-list-objects | homebrew-core | 83.25 s | 34.33 s | 0.41× | 82.5 s | 34.34 s | 1.9 GB | 2.1 GB | 3 | ok |
| fsck-connectivity | homebrew-core | 154 s | 62.01 s | 0.4× | 154 s | 241 s | 2 GB | 1.1 GB | 3 | ok |
| cat-file-batch-check | homebrew-core | 5.62 s | 4.57 s | 0.81× | 5.62 s | 4.58 s | 1.6 GB | 1.9 GB | 5 | ok |
| diff-stat | homebrew-core | 630 ms | 543 ms | 0.86× | 631 ms | 557 ms | 252 MB | 340 MB | 5 | ok |
| blame | homebrew-core | 5.07 s | 4.14 s | 0.82× | 5.05 s | 4.14 s | 1.3 GB | 1.5 GB | 5 | ok |
| log-path | homebrew-core | 5.45 s | 3.8 s | 0.7× | 5.44 s | 3.8 s | 1.7 GB | 1.4 GB | 5 | ok |
| rev-list-count-dir | homebrew-core | 38.08 s | 15.47 s | 0.41× | 38.21 s | 15.43 s | 1.5 GB | 1.9 GB | 5 | ok |
| grep | homebrew-core | 35 ms | 25 ms | 0.7× | 109 ms | 57 ms | 9 MB | 26 MB | 5 | ok |
| fetch-noop | homebrew-core | 6 ms | 5 ms | 0.96× | 6 ms | 5 ms | 8 MB | 18 MB | 5 | ok |
| clone-local | homebrew-core | 425 ms | 282 ms | 0.66× | 423 ms | 436 ms | 151 MB | 192 MB | 5 | ok |
| checkout-full | homebrew-core | 416 ms | 302 ms | 0.73× | 414 ms | 482 ms | 151 MB | 196 MB | 5 | ok |
| checkout-switch | homebrew-core | 496 ms | 329 ms | 0.66× | 503 ms | 582 ms | 152 MB | 198 MB | 5 | ok |
| pull-ff | homebrew-core | 462 ms | 327 ms | 0.71× | 496 ms | 418 ms | 191 MB | 190 MB | 5 | ok |
| add-A | homebrew-core | 41 ms | 42 ms | 1.02× | 49 ms | 75 ms | 81 MB | 19 MB | 5 | ok |
| commit | homebrew-core | 42 ms | 34 ms | 0.81× | 53 ms | 50 ms | 105 MB | 113 MB | 5 | ok |
| index-pack | linux | 498 s | 292 s | 0.59× | 1050 s | 590 s | 8.1 GB | 7.6 GB | 3 | ok |
| pack-objects | linux | 70.66 s | 44.95 s | 0.64× | 72.5 s | 76.51 s | 8.2 GB | 9.2 GB | 3 | ok |
| repack-ad | linux | 246 s | 182 s | 0.74× | 258 s | 281 s | 10.4 GB | 5.1 GB | 3 | ok |
| gc | linux | 281 s | 206 s | 0.73× | 276 s | 306 s | 10.3 GB | 5.1 GB | 3 | ok |
| status-clean | linux | 220 ms | 166 ms | 0.75× | 397 ms | 479 ms | 30 MB | 47 MB | 5 | ok |
| status-dirty | linux | 251 ms | 175 ms | 0.7× | 416 ms | 498 ms | 30 MB | 72 MB | 5 | ok |
| log-oneline | linux | 14.37 s | 11.42 s | 0.79× | 14.28 s | 11.44 s | 1.4 GB | 1.6 GB | 5 | ok |
| log-p-200 | linux | 198 ms | 137 ms | 0.69× | 197 ms | 139 ms | 344 MB | 364 MB | 5 | ok |
| log-L | linux | 14.56 s | 12.97 s | 0.89× | 14.29 s | 12.93 s | 3.6 GB | 2.8 GB | 5 | ok |
| rev-list-objects | linux | 96 s | 58.74 s | 0.61× | 93.31 s | 58.25 s | 6.6 GB | 6.3 GB | 3 | ok |
| fsck-connectivity | linux | 102 s | 42.02 s | 0.41× | 102 s | 146 s | 6.9 GB | 5.3 GB | 3 | ok |
| cat-file-batch-check | linux | 21.54 s | 16.63 s | 0.77× | 21.5 s | 16.68 s | 7.5 GB | 6.7 GB | 5 | ok |
| diff-stat | linux | 7.81 s | 6.2 s | 0.79× | 7.81 s | 6.29 s | 1.4 GB | 2.8 GB | 5 | ok |
| blame | linux | 1.67 s | 1.34 s | 0.8× | 1.68 s | 1.34 s | 1.7 GB | 1.8 GB | 5 | ok |
| log-path | linux | 1.4 s | 1.1 s | 0.78× | 1.4 s | 1.09 s | 1.7 GB | 1.6 GB | 5 | ok |
| rev-list-count-dir | linux | 1.69 s | 1.32 s | 0.78× | 1.69 s | 1.32 s | 1.7 GB | 1.7 GB | 5 | ok |
| grep | linux | 1.27 s | 334 ms | 0.26× | 4.81 s | 1.08 s | 78 MB | 261 MB | 5 | ok |
| fetch-noop | linux | 13 ms | 5 ms | 0.43× | 12 ms | 5 ms | 30 MB | 26 MB | 5 | ok |
| clone-local | linux | 5.86 s | 2.79 s | 0.48× | 5.83 s | 4.33 s | 813 MB | 822 MB | 5 | ok |
| checkout-full | linux | 5.19 s | 2.72 s | 0.52× | 5.17 s | 4.31 s | 869 MB | 1010 MB | 5 | ok |
| checkout-switch | linux | 3.89 s | 1.95 s | 0.5× | 3.8 s | 3.07 s | 950 MB | 1.1 GB | 5 | ok |
| pull-ff | linux | 20.43 s | 12.61 s | 0.62× | 24.49 s | 16.87 s | 1.6 GB | 1.6 GB | 5 | ok |
| add-A | linux | 213 ms | 212 ms | 1× | 302 ms | 397 ms | 302 MB | 40 MB | 5 | ok |
| commit | linux | 191 ms | 108 ms | 0.57× | 284 ms | 165 ms | 295 MB | 312 MB | 5 | ok |
| index-pack | nixpkgs | 347 s | 265 s | 0.76× | 829 s | 545 s | 5.5 GB | 4.4 GB | 3 | ok |
| pack-objects | nixpkgs | 35.26 s | 23.46 s | 0.67× | 37.32 s | 40.61 s | 4.5 GB | 4.7 GB | 5 | ok |
| repack-ad | nixpkgs | 381 s | 176 s | 0.46× | 380 s | 312 s | 6.3 GB | 4 GB | 3 | ok |
| gc | nixpkgs | 395 s | 185 s | 0.47× | 393 s | 319 s | 6.3 GB | 4 GB | 3 | ok |
| status-clean | nixpkgs | 388 ms | 261 ms | 0.67× | 524 ms | 687 ms | 27 MB | 60 MB | 5 | ok |
| status-dirty | nixpkgs | 399 ms | 272 ms | 0.68× | 530 ms | 716 ms | 26 MB | 76 MB | 5 | ok |
| log-oneline | nixpkgs | 9.11 s | 6.89 s | 0.76× | 9.08 s | 6.9 s | 976 MB | 1.2 GB | 5 | ok |
| log-p-200 | nixpkgs | 54 ms | 49 ms | 0.91× | 54 ms | 49 ms | 211 MB | 237 MB | 5 | ok |
| log-L | nixpkgs | 10.54 s | 9.54 s | 0.91× | 10.52 s | 9.6 s | 2.6 GB | 2.4 GB | 5 | ok |
| rev-list-objects | nixpkgs | 127 s | 82.89 s | 0.65× | 126 s | 83.67 s | 3.8 GB | 3.6 GB | 3 | ok |
| fsck-connectivity | nixpkgs | 136 s | 101 s | 0.74× | 135 s | 382 s | 4.2 GB | 2.4 GB | 3 | ok |
| cat-file-batch-check | nixpkgs | 13.02 s | 7.93 s | 0.61× | 13.01 s | 7.92 s | 3 GB | 3.4 GB | 5 | ok |
| diff-stat | nixpkgs | 820 ms | 684 ms | 0.83× | 817 ms | 705 ms | 499 MB | 634 MB | 5 | ok |
| blame | nixpkgs | 4.14 s | 3.68 s | 0.89× | 4.14 s | 3.69 s | 1.5 GB | 1.6 GB | 5 | ok |
| log-path | nixpkgs | 4.3 s | 3.13 s | 0.73× | 4.27 s | 3.16 s | 1.8 GB | 1.6 GB | 5 | ok |
| rev-list-count-dir | nixpkgs | 53.63 s | 25.81 s | 0.48× | 53.15 s | 25.91 s | 2.4 GB | 2.8 GB | 5 | ok |
| grep | nixpkgs | 478 ms | 173 ms | 0.36× | 1.25 s | 600 ms | 39 MB | 117 MB | 5 | ok |
| fetch-noop | nixpkgs | 26 ms | 10 ms | 0.38× | 26 ms | 9 ms | 26 MB | 21 MB | 5 | ok |
| clone-local | nixpkgs | 5.16 s | 3.53 s | 0.68× | 4.87 s | 4.91 s | 395 MB | 390 MB | 5 | ok |
| checkout-full | nixpkgs | 5.08 s | 3.79 s | 0.75× | 4.85 s | 5.59 s | 395 MB | 465 MB | 5 | ok |
| checkout-switch | nixpkgs | 1.48 s | 1.08 s | 0.73× | 1.52 s | 1.44 s | 419 MB | 475 MB | 5 | ok |
| pull-ff | nixpkgs | 6.43 s | 4.76 s | 0.74× | 6.88 s | 5.29 s | 613 MB | 628 MB | 5 | ok |
| add-A | nixpkgs | 621 ms | 383 ms | 0.62× | 778 ms | 1.07 s | 252 MB | 36 MB | 5 | ok |
| commit | nixpkgs | 306 ms | 228 ms | 0.75× | 452 ms | 254 ms | 220 MB | 262 MB | 5 | ok |
| index-pack | winget-pkgs | 73.66 s | 54.13 s | 0.73× | 114 s | 83.11 s | 1.6 GB | 2 GB | 3 | ok |
| pack-objects | winget-pkgs | 15.42 s | 13.1 s | 0.85× | 16.44 s | 21.47 s | 1.6 GB | 2.3 GB | 5 | ok |
| repack-ad | winget-pkgs | 65.43 s | 47.52 s | 0.73× | 61.41 s | 68.33 s | 2.4 GB | 2.1 GB | 3 | ok |
| gc | winget-pkgs | 75.71 s | 53.92 s | 0.71× | 70.37 s | 74.96 s | 2.4 GB | 2.1 GB | 3 | ok |
| status-clean | winget-pkgs | 3.45 s | 2.37 s | 0.69× | 5.33 s | 6.77 s | 317 MB | 396 MB | 5 | ok, output differs |
| status-dirty | winget-pkgs | 3.42 s | 2.36 s | 0.69× | 5.19 s | 6.68 s | 317 MB | 402 MB | 5 | ok, output differs |
| log-oneline | winget-pkgs | 4.25 s | 3.22 s | 0.76× | 4.26 s | 3.21 s | 515 MB | 600 MB | 5 | ok |
| log-p-200 | winget-pkgs | 48 ms | 55 ms | 1.15× | 48 ms | 56 ms | 137 MB | 163 MB | 5 | ok |
| log-L | winget-pkgs | 5.8 s | 5.77 s | 0.99× | 5.77 s | 5.71 s | 1.4 GB | 1.1 GB | 5 | ok |
| rev-list-objects | winget-pkgs | 21.88 s | 13.51 s | 0.62× | 21.8 s | 13.52 s | 1.7 GB | 1.6 GB | 5 | ok |
| fsck-connectivity | winget-pkgs | 25.06 s | 12.17 s | 0.49× | 24.55 s | 41.57 s | 1.7 GB | 1.1 GB | 5 | ok |
| cat-file-batch-check | winget-pkgs | 4.72 s | 4.41 s | 0.93× | 4.72 s | 4.46 s | 1.2 GB | 1.6 GB | 5 | ok |
| diff-stat | winget-pkgs | 1.45 s | 1.46 s | 1× | 1.45 s | 1.57 s | 485 MB | 708 MB | 5 | ok |
| blame | winget-pkgs | 5.32 s | 5.78 s | 1.09× | 5.3 s | 6.21 s | 987 MB | 1.3 GB | 5 | ok |
| log-path | winget-pkgs | 5.06 s | 3.88 s | 0.77× | 5.05 s | 3.86 s | 1.2 GB | 856 MB | 5 | ok |
| rev-list-count-dir | winget-pkgs | 8.6 s | 6.43 s | 0.75× | 8.58 s | 6.45 s | 996 MB | 1 GB | 5 | ok |
| grep | winget-pkgs | 5.62 s | 2.35 s | 0.42× | 11.6 s | 8.68 s | 317 MB | 314 MB | 3 | ok |
| fetch-noop | winget-pkgs | 172 ms | 17 ms | 0.1× | 173 ms | 16 ms | 317 MB | 130 MB | 5 | ok |
| clone-local | winget-pkgs | 48.26 s | 40.14 s | 0.83× | 32.58 s | 38.83 s | 706 MB | 754 MB | 3 | ok |
| checkout-full | winget-pkgs | 45.82 s | 43.13 s | 0.94× | 32.49 s | 43.41 s | 706 MB | 1.2 GB | 5 | ok |
| checkout-switch | winget-pkgs | 6.54 s | 6.17 s | 0.94× | 6.29 s | 7.47 s | 726 MB | 994 MB | 5 | ok |
| pull-ff | winget-pkgs | 3.77 s | 4.9 s | 1.3× | 4.85 s | 7 s | 496 MB | 628 MB | 5 | ok |
| add-A | winget-pkgs | 4.31 s | 2.84 s | 0.66× | 5.63 s | 7.2 s | 411 MB | 409 MB | 5 | ok |
| commit | winget-pkgs | 1.75 s | 1.02 s | 0.58× | 3.14 s | 612 ms | 319 MB | 427 MB | 5 | ok |
