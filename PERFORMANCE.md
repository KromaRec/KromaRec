# KromaRec 0.11.0 · Linux x86-64 measurements

The two static releases had the same median idle RSS. With ten synthetic peers the combined snapshot rose by 136 KiB, of which 124 KiB was in unchanged Luxon. No consistent speed or memory improvement is established.

## Backend alone

Executables on the same ext4 volume. Three fresh runs per binary, respective release's HTTP smoke workload, median values. RSS is from smaps_rollup in KiB. Warm includes 100 open keep-alives. CPU is process time in seconds. Zero idle CPU means no change at clock-tick granularity over two seconds.

| Build | Bytes | Idle RSS | Warm RSS | VmHWM median | Idle CPU | HTTP CPU |
|---|---:|---:|---:|---:|---:|---:|
| 0.10.9 musl | 3952032 | 4060 | 6668 | 23540 | 0.000 | 0.480 |
| 0.11.0 musl | 3956128 | 4060 | 6664 | 23536 | 0.000 | 0.440 |
| 0.10.9 GNU | 3840712 | 4928 | 26488 | 26488 | 0.000 | 0.470 |
| 0.11.0 GNU | 3843080 | 4796 | 26464 | 26464 | 0.000 | 0.360 |

VmHWM includes password hashing. One of three 0.11.0 GNU runs retained 45932 KiB at the warm sample, also its high-water mark. The other two were 26464 and 26336 KiB. Another GNU batch had a 26580 KiB warm median. Cause of variation unresolved. Prefer the static backend for a constrained machine and allow headroom for authentication. RSS is neither an upper bound nor total system cost.

An initial 0.10.9 run from tmpfs showed 3524 KiB idle. Moving the identical executable to ext4 reproduced the earlier release's roughly 4 MiB. After one Discovery request, anonymous memory was 704 KiB on both paths for the old binary and 704–708 KiB for the new one. The primary table controls for executable storage. The original 0.10.9 report recorded 4064/6664 KiB and 7944 KiB combined for two peers.

## Synthetic Realtime workload

One run per version with both musl executables on ext4. Same glibc Luxon, loopback UDP, private gate and disposable baseline schema 11 fixture. Excludes harness, Caddy and client runtime. Process RSS sums may count shared pages twice.

| Version | Actors | Backend + Luxon RSS, KiB | Sum | Work | CPU seconds, backend / Luxon |
|---|---:|---|---:|---|---|
| 0.10.9 | 2 | 4204 + 3720 | 7924 | 15 bidirectional exchanges in 15 s | 0.010 / 0.010 |
| 0.11.0 | 2 | 4240 + 3740 | 7980 | 15 bidirectional exchanges in 15 s | 0.010 / 0.030 |
| 0.10.9 | 10 | 4192 + 5096 | 9288 | 900 deliveries in 10.558 s | 0.010 / 0.030 |
| 0.11.0 | 10 | 4204 + 5220 | 9424 | 900 deliveries in 10.439 s | 0.010 / 0.070 |

One local 100-request probe per endpoint. Discovery median/p95 in ms went from 0.180/0.293 to 0.153/0.391. GET /rooms/13 went from 0.243/0.464 to 0.331/0.489. Fresh start took 6.084 and 6.930 ms respectively. These timings are sensitive to host scheduling.

From each release directory use its own tests. OLD points at the extracted 0.10.9 directory. Keep both versions on the same filesystem.

```sh
python3 tools/memory_rss.py bin/kromarec bin/kromarec-x86_64-linux-gnu
python3 tools/startup_probe.py bin/kromarec
python3 tools/rooms_smoke.py bin/kromarec --baseline "$OLD/bin/kromarec" --baseline-schema 11 --secure-luxon bin/luxon-kromarec-x86_64-linux-gnu
```
