# Verification · KromaRec 0.10.9 · 2026-12-14

Base ZIP 0.10.8, SHA-256 e3472c00ff76fc43d8fb3d90e81753fc22dcc7379f862e040d19f074fbcf3d44.
Linux x86_64, Rust 1.100.0, Cargo --release --locked, Caddy 2.6.2 and .NET 6.0.428. Disposable local data only.

| Milestone | Result | Scope |
| --- | --- | --- |
| Rust builds | PASS | Static PIE musl and dynamically linked glibc. No new dependencies |
| Release unit tests | PASS | 4/4 glibc |
| Discovery | PASS | Five fixture cases, including exact decoded upstream 36-key HTTPS default and moderation override. 33-key default preserved |
| Startup and network | PASS | Both schemes, ports, invalid config, rejected forwarded schemes, Gamesight empty ACK, catalogue, disabled Amplitude, SQLite schema 11 |
| Service hosts | PASS | 33/33 mappings and expected local HTTPS routing. Includes negative responses in [matrix](../RECNET-COMPATIBILITY.md) |
| HTTPS proxy | PASS | Both discovery profiles behind Caddy, trusted test CA, signup, Orientation metadata, negotiation and SignalR WSS |
| Administration and auth | PASS | CLI, backup/restore, revocation, 300 reconnects, HTTP smoke |
| Patch 0.7.0 managed | PASS | Original two profiles and 13 origin cases. Additional managed consumer accepted 174 origin values across five responses and constructed 15 absolute URLs |
| Patch 0.7.1 | BLOCKED | No matching build or source located. [Shared protocol](../DISCOVERY-PROTOCOL.md) provided |
| Luxon 1.5 | PASS | Unchanged patched glibc binary, local synthetic peers, private gate and admission |
| Windows 20230414 native startup and gameplay | BLOCKED | Prior errors reviewed. No Windows Unity runtime here. Native URI construction, certificate handling and gameplay remain unverified |
| Physical LAN, Cloudflare Tunnel, booted Alpine/OpenRC | NOT TESTED | Proxy tested locally. OpenRC files preserved |

## Reproduce

From the extracted root run python3 tools/NAME.py bin/kromarec with NAME set to discovery_test, network_test, startup_test, service_hosts_test, https_proxy_smoke, admin_test or smoke. Repeat with bin/kromarec-x86_64-linux-gnu for glibc. For full directory Caddy tests prefix the command with KROMAREC_DISCOVERY_PROFILE=recflare. For wire tests run python3 tools/rooms_smoke.py bin/kromarec --secure-luxon bin/luxon-kromarec-x86_64-linux-gnu on a compatible glibc machine.

For the managed consumer pass a fresh output directory as the second argument to discovery_test.py. In a separate disposable net6.0 console project replace Program.cs with tools/DiscoveryConsumer.cs and include the patch's unchanged Origin.cs. Pass all five output JSON files to dotnet run after --. This checks System.Uri, not IL2CPP or the native game.

## Musl snapshots

HTTP smoke sampled idle 4064 KiB and 6664 KiB with 100 keep-alive connections. The 0.10.8 report recorded 4060 and 6672 KiB. Two-peer combined RSS was 7944 KiB versus 7904 KiB. Single-run differences do not demonstrate a performance change. VmHWM is process peak RSS and should not be confused with these snapshots.

```text
two wire peers | KromaRec 4224 KiB | Luxon 3720 KiB | combined 7944 KiB
PASS | Luxon discovery and Name → Master → Game, bidirectional events, leave, disconnect and rejoin
15 bidirectional exchanges in 15.00s | CPU seconds: KromaRec 0.020, Luxon 0.070
PASS | live password/logout/ban eviction, observer continuity and fresh admission
PASS | Luxon rejects invalid, expired, banned and unauthorized joins at the network boundary
PASS | Luxon discovery and Name → Master → Game, bidirectional events, leave, disconnect and rejoin
PASS | Orientation and dorm wire admission; 10 actors in room 2, 900 deliveries in 10.178s | RSS KiB 4200/5076 | CPU seconds 0.000/0.060
Instance sizes [10]
VmHWM:	   23616 kB
VmHWM:	    5076 kB
PASS | active room deletion, stalled backend and clean shutdown disconnect Game peer
PASS | rooms, migration, session allocation, privacy, SignalR, restart | idle 3896 KiB | after joins with SignalR open 4128 KiB
```
