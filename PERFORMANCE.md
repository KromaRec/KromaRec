# Linux x86-64 measurements

Same Linux worker, stock 0.10.5 package versus 0.10.6, static musl backend and the same glibc Luxon. RSS values use smaps_rollup in KiB. The median of three backend launches was taken at idle and after the HTTP smoke workload with 100 open keep-alives. The process CPU clock has tick granularity. VmHWM reports the lifetime peak sampled at the measurement point, including Argon2 password operations. Values fluctuate with scheduling and other workloads.

| Test | 0.10.5 | 0.10.6 |
|---|---:|---:|
| Static executable bytes | 3,833,248 | 3,943,840 |
| Idle RSS | 3,496 | 4,052 |
| Warm RSS | 6,488 | 6,644 |
| Median sampled high-water RSS | 23,336 | 23,512 |
| Idle CPU seconds over two seconds | 0.000 | 0.000 |
| HTTP CPU seconds | 0.540 | 0.550 |
| Two players, backend + Luxon | 3,824 + 3,732 | 4,192 + 3,804 |
| Twenty players, backend + Luxon | 3,856 + 6,680 | 4,236 + 6,756 |
| Twenty-player event loop CPU seconds | 0.010 + 0.080 | 0.000 + 0.100 |
| Twenty-player loop wall seconds | 10.211 | 10.500 |
| Startup to listening log in ms, one run | 6.664 | 6.373 |
| Directory GET / p50 and p95 in ms | 0.142 / 0.294 | 0.118 / 0.237 |
| GET /rooms/13 p50 and p95 in ms | 0.288 / 0.694 | 0.306 / 0.432 |

The 0.10.6 idle median was 44 KiB below 4 MiB. Warm RSS increased 156 KiB and 20-player RSS increased 456 KiB. The release embeds route text for the CLI and enables rusqlite online backup. Per-feature memory attribution was not measured. Maintain the existing password policy when sizing for peaks. HTTP timing used 100 fresh loopback connections per path. These samples do not establish a general speedup.

| Synthetic players | Location | Deliveries | RSS backend / Luxon KiB | Sampled peak KiB | CPU seconds | Wall s |
|---|---|---:|---|---|---|---:|
| 10 | RecCenter | 900/900 | 4172 / 5056 | 23564 / 5056 | 0.010 / 0.050 | 10.164 |
| 20 | Park | 3800/3800 | 4236 / 6756 | 23604 / 6756 | 0.000 / 0.100 | 10.500 |
| 50 | Park, three instances of 20, 20 and 10 | 8500/8500 | 4296 / 11368 | 23584 / 11368 | 0.010 / 0.220 | 12.450 |

Each event loop includes ten deliberate one-second pauses. Synthetic peers ran locally and their memory is excluded. The 50-player test raises Luxon's temporary MaxConnections to 96. The bundled deployment example selects 32. Peak readings are per process and can occur at different times. In the two-peer run 15 bidirectional exchanges took 15 seconds with 0.010 / 0.050 CPU seconds.

## Reproduce

Run from the release directory with a clean test environment. For the previous version run its own scripts and binary. To capture the old VmHWM, copy tools/memory_rss.py beside the old tools as measure106.py and run it there with --schema 10 against its original smoke suite. This keeps the version assertion of each suite intact.

```sh
python3 tools/memory_rss.py bin/kromarec
python3 tools/startup_probe.py bin/kromarec --compare "$V105/bin/kromarec"
for n in 10 20 50; do
  python3 tools/rooms_smoke.py bin/kromarec --secure-luxon bin/luxon-kromarec-x86_64-linux-gnu --load-players "$n"
done
```

The ten-actor measurement used the encrypted 0.5.1 probe in the verification guide. The twenty-player 0.10.6 suite also migrated a disposable schema 10 fixture. Reproduce the additional directory stress test with tools/bench.py --requests 200 against a disposable backend. It completed 132,200 requests over 1, 10, 50, 100 and 500 client threads. At 500 threads it measured 7,999 req/s and 49.97 ms p95. Accepted sockets are bounded separately by KROMAREC_MAX_CONNECTIONS.
